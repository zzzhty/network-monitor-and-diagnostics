//! CLI contracts for the native collector and panel: error JSON, help still
//! delegated, and a dry-run dashboard served by this binary.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_nmd")
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn python() -> Command {
    for name in ["python3", "python"] {
        if let Ok(output) = Command::new(name).arg("--version").output() {
            if output.status.success() {
                return Command::new(name);
            }
        }
    }
    panic!("python is required");
}

// The macOS clock ticks in microseconds, so parallel tests can read the same time.
static SEQ: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "nmd-p3cli-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn parallel_cli_homes_are_isolated_until_each_owner_drops() {
    let barrier = std::sync::Barrier::new(8);
    let homes = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|id| {
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    let home = Temp::new();
                    std::fs::write(home.0.join("owner"), id.to_string()).unwrap();
                    (id, home)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    let paths: std::collections::HashSet<_> = homes.iter().map(|(_, h)| &h.0).collect();
    assert_eq!(paths.len(), homes.len());
    for (id, home) in &homes {
        assert_eq!(
            std::fs::read_to_string(home.0.join("owner")).unwrap(),
            id.to_string()
        );
    }
    let mut homes = homes;
    let (_, first) = homes.pop().unwrap();
    let removed = first.0.clone();
    drop(first);
    assert!(!removed.exists());
    assert!(homes.iter().all(|(_, home)| home.0.join("owner").is_file()));
}

fn run(args: &[&str], home: &std::path::Path) -> (i32, String, String) {
    let output = Command::new(bin())
        .args(args)
        .current_dir(repo())
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn python_manager(args: &[&str], home: &std::path::Path) -> (i32, String, String) {
    let output = python()
        .arg(repo().join("scripts/manager.py"))
        .args(args)
        .current_dir(repo())
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn missing_config_error_json_matches_python() {
    let home = Temp::new();
    let missing = home.0.join("no-such-monitor.json");
    let state = home.0.join("state-dir");
    let args = [
        "monitor",
        "run",
        "--config",
        missing.to_str().unwrap(),
        "--state-dir",
        state.to_str().unwrap(),
        "--once",
    ];
    let rust = run(&args, &home.0);
    let python = python_manager(&args, &home.0);
    assert_eq!(rust.0, python.0);
    assert_eq!(
        rust.1, python.1,
        "stdout\nrust stderr {}\npy stderr {}",
        rust.2, python.2
    );
    assert!(rust.1.contains("\"error\": \"FileNotFoundError\""));
    assert_eq!(rust.0, 1);
}

#[test]
fn help_and_invalid_gui_still_match_python() {
    let home = Temp::new();
    for args in [
        &["monitor", "run", "--help"][..],
        &["gui", "--bogus"],
        &["gui", "--port", "nope"],
        &["monitor", "run", "--sources-dir", "/tmp/x"],
    ] {
        let rust = run(args, &home.0);
        let python = python_manager(args, &home.0);
        assert_eq!(rust.0, python.0, "{args:?}\n{}", rust.2);
        assert_eq!(rust.1, python.1, "{args:?} stdout");
        assert_eq!(rust.2, python.2, "{args:?} stderr");
    }
}

#[test]
fn monitor_run_once_writes_a_private_history() {
    let home = Temp::new();
    let config = home.0.join("monitor.json");
    std::fs::write(
        &config,
        "{\"schema_version\": 1, \"probes\": [], \"macos_readonly\": {\"enabled\": false, \"vps\": null}}\n",
    )
    .unwrap();
    let state = home.0.join("history");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&home.0, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[cfg(target_os = "linux")]
    let sources = {
        let sources = home.0.join("egress");
        std::fs::create_dir(&sources).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&sources, std::fs::Permissions::from_mode(0o700)).unwrap();
        sources
    };
    let mut args = vec![
        "monitor",
        "run",
        "--config",
        config.to_str().unwrap(),
        "--state-dir",
        state.to_str().unwrap(),
    ];
    // An explicit sources directory is native only on Linux. Other platforms
    // defer that flag to Python, which rejects it.
    #[cfg(target_os = "linux")]
    {
        args.push("--sources-dir");
        args.push(sources.to_str().unwrap());
    }
    args.push("--once");
    let (code, stdout, stderr) = run(&args, &home.0);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        state.join("monitor.sqlite3").is_file(),
        "collector did not write history"
    );
}

#[test]
fn dry_run_panel_is_served_by_this_binary() {
    let home = Temp::new();
    let mut child = Command::new(bin())
        .args(["gui", "--dry-run", "--port", "0"])
        .current_dir(repo())
        .env("HOME", &home.0)
        .env("XDG_CONFIG_HOME", home.0.join("config"))
        .env("XDG_STATE_HOME", home.0.join("state"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut seen = String::new();
    let mut buf = [0_u8; 256];
    let port = loop {
        let n = stdout.read(&mut buf).unwrap_or(0);
        if n == 0 {
            let status = child.wait().unwrap();
            panic!(
                "gui exited {} before the banner: {seen}",
                status.code().unwrap_or(1)
            );
        }
        seen.push_str(&String::from_utf8_lossy(&buf[..n]));
        if let Some(line) = seen.lines().find(|line| line.starts_with("Dashboard: ")) {
            let port = line
                .split(':')
                .nth(3)
                .and_then(|rest| rest.split('/').next())
                .and_then(|text| text.trim().parse::<u16>().ok())
                .unwrap_or_else(|| panic!("banner has no port: {line}"));
            break port;
        }
    };
    assert!(seen.contains("模拟演示"));
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(3)))
        .unwrap();
    let request = format!("GET /api/capabilities HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut body = Vec::new();
    let _ = stream.read_to_end(&mut body);
    let text = String::from_utf8_lossy(&body);
    assert!(
        text.contains("\"native_desktop\": false") || text.contains("\"native_desktop\":false"),
        "{text}"
    );
    assert!(
        text.contains("\"read_only_gui\": true") || text.contains("\"read_only_gui\":true"),
        "{text}"
    );
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(target_os = "linux")]
#[test]
fn empty_source_cycle_clears_old_policy_without_an_interpreter() {
    use std::fs;
    use std::os::unix::fs::{symlink, PermissionsExt};
    let home = Temp::new();
    let root = &home.0;
    fs::set_permissions(root, fs::Permissions::from_mode(0o700)).unwrap();
    let dir = root.join("egress");
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let config = root.join("monitor.json");
    fs::write(&config, "{}").unwrap();
    let trap = root.join("python3");
    fs::write(
        &trap,
        "#!/bin/sh\necho invoked >> \"$HOME/called\"\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&trap, fs::Permissions::from_mode(0o700)).unwrap();
    let cycle = || {
        let result = Command::new(bin())
            .args(["monitor", "run", "--once", "--config"])
            .arg(&config)
            .arg("--sources-dir")
            .arg(&dir)
            .env("HOME", root)
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .env(
                "PATH",
                std::env::join_paths([root.as_path(), std::path::Path::new("/usr/bin")]).unwrap(),
            )
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    };
    cycle();
    let db = rusqlite::Connection::open(root.join("state/nmd-monitor/monitor.sqlite3")).unwrap();
    db.execute_batch(r#"INSERT OR REPLACE INTO metadata(key,value) VALUES ('auto_fault','{"kind":"old"}'),('auto_runtime','{"legacy":true}')"#).unwrap();
    cycle();
    assert!(!root.join("called").exists());
    let meta = |key: &str| {
        db.query_row("SELECT value FROM metadata WHERE key=?1", [key], |r| {
            r.get::<_, String>(0)
        })
        .unwrap()
    };
    assert_eq!(meta("auto_fault"), "null");
    assert_eq!(meta("auto_runtime"), "{}");
    let registry = dir.join("sources.json");
    let save = |text: &str| {
        fs::write(&registry, text).unwrap();
        fs::set_permissions(&registry, fs::Permissions::from_mode(0o600)).unwrap();
    };
    save(
        r#"{
        "schema_version":1, "cache":{}, "selected":null,
        "sources":{"a":{"kind":"tailnet","server":"100.64.0.1","port":1080}},
        "auto":{"version":3,"enabled":true,"paused":false,
            "fail_after":2,"recover_after":2,"cooldown":2,
            "candidates":[{"source":"a","node":"nmd-a-00000000000000000000"},
                          {"source":"a","node":"nmd-a-11111111111111111111"}]}
    }"#,
    );
    cycle();
    let suspended = meta("auto_runtime");
    assert!(suspended.contains("suspended"), "{suspended}");
    let remains_suspended = || {
        cycle();
        assert_eq!(meta("auto_runtime"), suspended);
    };
    save(r#"{"schema_version":1,"sources":false,"cache":{}}"#);
    remains_suspended();
    save("{");
    remains_suspended();
    assert!(meta("auto_fault").contains("auto_cycle_failed"));
    fs::remove_file(&registry).unwrap();
    symlink("missing", &registry).unwrap();
    remains_suspended();
    fs::remove_file(&registry).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    remains_suspended();
    assert!(!root.join("called").exists());
}

#[test]
fn native_probes_record_loopback_results_without_a_python_interpreter() {
    use std::net::TcpListener;
    let home = Temp::new();
    let root = &home.0;
    let cfg = root.join("monitor.json");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let refused = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed = refused.local_addr().unwrap().port();
    drop(refused);
    let responder = std::thread::spawn(move || {
        for mut stream in listener.incoming().take(2).flatten() {
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
        }
    });
    // Use the collector's default deadline. On Windows a loopback refusal
    // can take longer than two seconds to reach the socket.
    std::fs::write(
        &cfg,
        format!(
            r#"{{"probes":[
        {{"id":"resolve","type":"dns","target":"127.0.0.1"}},
        {{"id":"open","type":"tcp","target":"127.0.0.1:{port}"}},
        {{"id":"closed","type":"tcp","target":"127.0.0.1:{closed}"}},
        {{"id":"invalid","type":"tls","target":"127.0.0.1:{port}"}},
        {{"id":"disabled","type":"tcp","target":"127.0.0.1:{closed}","enabled":false}}
    ]}}"#
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700)).unwrap();
        let trap = root.join("python3");
        std::fs::write(
            &trap,
            format!("#!/bin/sh\ntouch '{}/called'\nexit 1\n", root.display()),
        )
        .unwrap();
        std::fs::set_permissions(trap, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let state = root.join("history");
    let mut cmd = Command::new(bin());
    cmd.args(["monitor", "run", "--once", "--config"])
        .arg(cfg)
        .arg("--state-dir")
        .arg(&state)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("NMD_REQUIRE_SAFE_PYTHON", "1")
        .env_remove("NMD_PYTHON");
    #[cfg(unix)]
    cmd.env(
        "PATH",
        std::env::join_paths([root.as_path(), std::path::Path::new("/usr/bin")]).unwrap(),
    );
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!root.join("called").exists());
    let db = rusqlite::Connection::open(state.join("monitor.sqlite3")).unwrap();
    for (id, status, error, keys) in [
        ("resolve", "success", None, "dns"),
        ("open", "success", None, "dns,connect,total"),
        ("closed", "failure", Some("connect_error"), ""),
        ("invalid", "failure", Some("tls_error"), ""),
        ("disabled", "skipped", Some("disabled"), ""),
    ] {
        let row: (String, Option<String>, String, String) = db
            .query_row(
                "SELECT json_extract(payload,'$.status'), json_extract(payload,'$.error'),
                    coalesce((SELECT group_concat(key) FROM json_each(payload,'$.timings')),''),
                    payload FROM samples WHERE json_extract(payload,'$.id')=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!(
            (row.0.as_str(), row.1.as_deref(), row.2.as_str()),
            (status, error, keys),
            "{id}"
        );
        assert!(!row.3.contains("127.0.0.1"));
    }
    responder.join().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn channels_share_private_cache_and_stage_only_the_selected_provider_first() {
    use serde_json::{json, Value};
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let home = Temp::new();
    let root = &home.0;
    fs::set_permissions(root, fs::Permissions::from_mode(0o700)).unwrap();
    let sources = root.join("egress");
    let definition = root.join("source.json");
    fs::write(
        &definition,
        r#"{"kind":"subscription","url":"https://example.invalid/private-token"}"#,
    )
    .unwrap();
    fs::set_permissions(&definition, fs::Permissions::from_mode(0o600)).unwrap();
    let invoke = |alias: &str, words: &[&str]| {
        Command::new(bin())
            .arg(alias)
            .arg("--sources-dir")
            .arg(&sources)
            .args(words)
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap()
    };
    let add = invoke(
        "source",
        &["add", "sub", "--file", definition.to_str().unwrap()],
    );
    assert!(add.status.success(), "{add:?}");
    let provider = repo().join("tests/fixtures/provider.yaml");
    let refresh = invoke(
        "channel",
        &["refresh", "sub", "--fixture", provider.to_str().unwrap()],
    );
    assert!(refresh.status.success(), "{refresh:?}");
    let nodes = invoke("source", &["nodes", "--json"]);
    assert!(nodes.status.success());
    let view: Value = serde_json::from_slice(&nodes.stdout).unwrap();
    let selected = view["nodes"][1]["id"].as_str().unwrap();
    assert!(invoke("channel", &["select", selected, "--defer"])
        .status
        .success());
    let share = invoke("source", &["export"]);
    let text = String::from_utf8(share.stdout).unwrap();
    assert!(!text.contains("SYNTHETIC") && !text.contains("private-token"));
    let denied = invoke("channel", &["remove", "sub"]);
    assert!(!denied.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&denied.stderr).unwrap()["error"],
        "selected_source_choose_another_first"
    );

    let output = root.join("config.yaml");
    let rendered = Command::new(bin())
        .args(["--nmd-source-backend", "render", "--template"])
        .arg(repo().canonicalize().unwrap().join("config.yaml"))
        .arg("--output")
        .arg(&output)
        .arg("--sources-dir")
        .arg(&sources)
        .env("HOME", root)
        .output()
        .unwrap();
    assert!(rendered.status.success(), "{rendered:?}");
    assert!(rendered.stdout.is_empty() && rendered.stderr.is_empty());
    let config: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    assert_eq!(config["allow-lan"], false);
    assert_eq!(config["proxy-groups"][0]["use"], json!(["nmd-sub"]));
    assert_eq!(
        config["rules"].as_array().unwrap().last().unwrap(),
        "MATCH,NMD-EXIT"
    );
    let file = root.join(
        config["proxy-providers"]["nmd-sub"]["path"]
            .as_str()
            .unwrap(),
    );
    let contents: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(contents["proxies"][0]["name"], selected);
    for item in contents["proxies"].as_array().unwrap() {
        assert!(item.get("display").is_none());
        assert!(item.get("interface-name").is_none());
    }
    for path in [file, output, sources.join("sources.json")] {
        assert_eq!(fs::metadata(path).unwrap().mode() & 0o777, 0o600);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_status_follows_the_private_user_collector_but_never_redirects_explicit_history() {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let home = Temp::new();
    let primary = home.0.join("state/nmd-monitor");
    let sibling = home.0.join("state/nmd-monitor-user");
    std::fs::set_permissions(&home.0, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&primary)
        .unwrap();
    std::fs::set_permissions(&primary, std::fs::Permissions::from_mode(0o770)).unwrap();
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&sibling)
        .unwrap();
    let config = repo().join("examples/monitor-local.json");
    let collected = run(
        &[
            "monitor",
            "run",
            "--once",
            "--config",
            config.to_str().unwrap(),
            "--state-dir",
            sibling.to_str().unwrap(),
        ],
        &home.0,
    );
    assert_eq!(collected.0, 0, "{collected:?}");
    for command in ["monitor", "machine"] {
        let default = run(&[command, "status"], &home.0);
        assert_eq!(default.0, 0, "{default:?}");
        assert!(default.1.contains("\"passive\""));
        let explicit = run(
            &[command, "status", "--state-dir", primary.to_str().unwrap()],
            &home.0,
        );
        assert_ne!(explicit.0, 0);
    }
    std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(run(&["monitor", "status"], &home.0).0, 0);
}
