use super::{
    actions::execute,
    controller::Controller,
    policy,
    registry::{Registry, BUSY},
};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::time::Duration;

fn fixture() -> (tempfile::TempDir, Registry, Vec<String>) {
    let root = tempfile::tempdir().unwrap();
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let store = Registry::open(root.path(), Path::new("/app/scripts"), true).unwrap();
    let mut names = Vec::new();
    for id in ["east", "west"] {
        execute(&store,"/api/channels",&json!({"id":id,"definition":{
            "kind":"tailnet","server":"100.64.1.2","port":1080,"password":"sensitive","display_name":"测试"
        }})).unwrap();
        let data = store.load().unwrap();
        names.push(
            data["cache"][id]["nodes"][0]["name"]
                .as_str()
                .unwrap()
                .to_owned(),
        );
    }
    execute(
        &store,
        "/api/auto",
        &json!({"action":"enable","nodes":names,"cooldown":2,"fail_after":2}),
    )
    .unwrap();
    (root, store, names)
}

#[test]
fn private_registry_redacts_credentials_and_rejects_unsafe_operations() {
    let (dir, store, names) = fixture();
    let path = dir.path().join("sources.json");
    assert_eq!(path.metadata().unwrap().mode() & 0o077, 0);
    let before = store.load().unwrap();
    let secret = before["controller"]["secret"].as_str().unwrap();
    for bad in [
        "http://localhost:9090",
        "https://127.0.0.1",
        "http://127.0.0.1@host",
        "http://127.0.0.1:9090/extra",
        "http://[::1].invalid",
    ] {
        assert!(Controller::new(&json!({"controller":{"url":bad,"secret":secret}})).is_err());
    }
    store
        .edit(true, |data| {
            data["controller"]["url"] = json!("http://invalid");
            Ok(())
        })
        .unwrap();
    let status = execute(&store, "/api/sources", &Value::Null).unwrap();
    let text = status.to_string();
    for private in [secret, "sensitive", "100.64.1.2", "password"] {
        assert!(!text.contains(private));
    }
    assert_eq!(status["selection_mode"], "auto");
    assert_eq!(status["nodes"][0]["id"], names[0]);
    assert_eq!(
        execute(
            &store,
            "/api/auto",
            &json!({"action":"enable","nodes":[names[0],names[0]]})
        ),
        Err("auto_candidates_must_differ")
    );
    let rename = || {
        execute(
            &store,
            "/api/channels/rename",
            &json!({"id":"east","display_name":"renamed"}),
        )
    };
    store
        .edit(true, |_| {
            assert_eq!(rename(), Err(BUSY));
            Ok(())
        })
        .unwrap();
    rename().unwrap();
    let after = store.load().unwrap();
    assert_eq!(after["auto"], before["auto"]);
    assert_eq!(after["cache"], before["cache"]);
    std::fs::hard_link(&path, dir.path().join("copy")).unwrap();
    assert_eq!(store.load(), Err("unsafe_private_file"));
}

#[test]
fn controller_switch_is_confirmed_and_manual_pause_wins_during_probes() {
    let (dir, store, names) = fixture();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    store
        .edit(true, |data| {
            data["controller"]["url"] = json!(format!("http://127.0.0.1:{port}"));
            Ok(())
        })
        .unwrap();
    let current = store.load().unwrap();
    let auth = format!(
        "bearer {}",
        current["controller"]["secret"].as_str().unwrap()
    );
    let nodes = names.clone();
    let worker = std::thread::spawn(move || {
        let mut now = nodes[0].clone();
        let mut puts = Vec::new();
        let mut delays = 0;
        for conn in listener.incoming() {
            let mut conn = conn.unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut input = BufReader::new(&mut conn);
            let mut line = String::new();
            input.read_line(&mut line).unwrap();
            if line.is_empty() {
                break;
            }
            let mut size = 0;
            let mut authenticated = false;
            loop {
                let mut header = String::new();
                input.read_line(&mut header).unwrap();
                if header.trim().is_empty() {
                    break;
                }
                let (key, value) = header.split_once(':').unwrap();
                if key.eq_ignore_ascii_case("content-length") {
                    size = value.trim().parse().unwrap();
                }
                if key.eq_ignore_ascii_case("authorization") {
                    authenticated = value.trim().eq_ignore_ascii_case(&auth);
                }
            }
            assert!(authenticated);
            let (code, body) = if line.starts_with("GET /proxies/NMD-EXIT ") {
                (
                    200,
                    json!({"type":"Selector","all":nodes,"now":now}).to_string(),
                )
            } else if line.starts_with("PUT /proxies/NMD-EXIT ") {
                let mut raw = vec![0; size];
                input.read_exact(&mut raw).unwrap();
                now = serde_json::from_slice::<Value>(&raw).unwrap()["name"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                puts.push(now.clone());
                (204, String::new())
            } else {
                assert!(line.contains(
                    "/healthcheck?url=https%3A%2F%2Fwww.gstatic.com%2Fgenerate_204&timeout=5000 "
                ));
                delays += 1;
                if delays == 4 {
                    let other =
                        Registry::open(dir.path(), Path::new("/app/scripts"), false).unwrap();
                    other
                        .edit(true, |data| {
                            data["auto"]["paused"] = json!(true);
                            Ok(())
                        })
                        .unwrap();
                }
                if line.contains(&nodes[0]) {
                    (503, String::new())
                } else {
                    (200, json!({"delay":9}).to_string())
                }
            };
            write!(
                conn,
                "HTTP/1.1 {code} response\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
        puts
    });
    let mut events = vec![];
    let runtime = policy::evaluate(&store, json!({}), &mut events).unwrap();
    assert_eq!(runtime["target"], 1);
    assert_eq!(events[0].0, "auto_switch");
    assert_eq!(store.load().unwrap()["selected"], names[1]);
    store
        .edit(true, |data| {
            data["selected"] = Value::Null;
            Ok(())
        })
        .unwrap();
    events.clear();
    let stale = policy::evaluate(&store, json!({}), &mut events).unwrap();
    assert_eq!(stale, json!({}));
    assert!(events.is_empty());
    assert_eq!(store.load().unwrap()["auto"]["paused"], true);
    drop(std::net::TcpStream::connect(("127.0.0.1", port)).unwrap());
    assert_eq!(worker.join().unwrap(), [names[1].clone()]);
}

#[test]
fn import_retains_protocol_data_and_rolls_back_invalid_refreshes() {
    use super::provider::refresh;
    let (_dir, store, _) = fixture();
    execute(
        &store,
        "/api/channels",
        &json!({"id":"sub-a","definition":{
            "kind":"subscription","url":"https://example.invalid/sub?token=private"
        }}),
    )
    .unwrap();
    let fixture = include_bytes!("../../../../tests/fixtures/provider.yaml");
    refresh(&store, "sub-a", Some(fixture)).unwrap();
    let data = store.load().unwrap();
    let nodes = data["cache"]["sub-a"]["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 2);
    assert_eq!(
        nodes[1]["ws-opts"]["headers"]["Host"],
        "tls.example.invalid"
    );
    for key in ["interface-name", "routing-mark", "dialer-proxy"] {
        assert!(nodes[0].get(key).is_none());
    }
    assert!(!data.to_string().contains("SYNTHETIC_UNTRUSTED_CONTROLLER"));
    store
        .edit(true, |v| {
            v["selected"] = nodes[0]["name"].clone();
            Ok(())
        })
        .unwrap();
    let before = store.load().unwrap();
    for (document, err) in [
        ("proxies: []", "provider_requires_1_to_256_nodes"),
        ("proxies: [wrong]", "invalid_or_unsupported_proxy_node"),
        ("proxies: [", "invalid_provider_yaml"),
        ("proxies: []\nproxies: []", "invalid_yaml_keys"),
        (
            "proxies: &nodes [a]\nother: *nodes",
            "unsupported_yaml_alias_or_tag",
        ),
        ("!!custom/tag ['bad']", "unsupported_yaml_alias_or_tag"),
        (
            "proxies: [{name: new, type: socks5, server: 192.0.2.22, port: 1080}]",
            "selected_node_would_disappear_choose_another_first",
        ),
    ] {
        assert_eq!(
            refresh(&store, "sub-a", Some(document.as_bytes())),
            Err(err)
        );
        assert_eq!(store.load().unwrap(), before);
    }
}
