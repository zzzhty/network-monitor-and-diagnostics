//! Byte alignment for the collector store, snapshot reader, and dashboard JSON.

use crate::capabilities::host_platform;
use crate::collect::Store;
use crate::jsonutil::{dumps, Json};
use crate::panel::{self, dashboard_capabilities, Panel};
use crate::snapshot::read_snapshot;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts")
        .canonicalize()
        .expect("scripts")
}

fn repo_web() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web")
        .canonicalize()
        .expect("web")
}

fn private_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "nmd-p3-{name}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir(&path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    path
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

fn failure(at: f64) -> Json {
    Json::object([
        ("id", Json::String("edge".into())),
        ("type", Json::String("http".into())),
        ("path", Json::String("system".into())),
        ("status", Json::String("failure".into())),
        ("error", Json::String("synthetic_timeout".into())),
        (
            "timings",
            Json::object([
                ("dns", Json::Float(0.5)),
                ("connect", Json::Float(0.25)),
                ("tls", Json::Float(0.0)),
                ("first_byte", Json::Float(0.5)),
                ("total", Json::Float(1.0)),
            ]),
        ),
        ("observed_at", Json::Float(at)),
        ("http_status", Json::Int(500)),
    ])
}

fn batches() -> Vec<(f64, Vec<Json>)> {
    let start = 1_700_000_000.5;
    (0..3)
        .map(|index| {
            let at = start + index as f64 * 30.0;
            (at, vec![failure(at)])
        })
        .collect()
}

fn rust_write(dir: &Path) {
    let mut store = Store::open(dir, &Json::object([("probes", Json::Array(Vec::new()))]))
        .unwrap_or_else(|err| panic!("rust store: {err:?}"));
    for (at, results) in batches() {
        store
            .record(&results, Some(at))
            .unwrap_or_else(|err| panic!("rust record: {err:?}"));
    }
    store.close().unwrap();
}

fn python_write(dir: &Path) {
    let payload = dumps(
        &Json::Array(
            batches()
                .into_iter()
                .map(|(at, results)| {
                    Json::object([("now", Json::Float(at)), ("results", Json::Array(results))])
                })
                .collect(),
        ),
        None,
    )
    .unwrap();
    let mut child = python()
        .arg("-c")
        .arg(WRITE_PY)
        .arg(scripts())
        .arg(dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "python write failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn python_read(dir: &Path, now: f64) -> String {
    let output = python()
        .arg("-c")
        .arg(READ_PY)
        .arg(scripts())
        .arg(dir)
        .arg(now.to_string())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "python read failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Windows text-mode stdout turns the indent newlines into CRLF. The JSON
    // bytes are compared after that translation is folded back to LF.
    String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

fn rust_read(dir: &Path, now: f64) -> String {
    let value = read_snapshot(dir, now, now).unwrap_or_else(|err| panic!("rust read: {err:?}"));
    dumps(&value, Some(2)).unwrap()
}

const WRITE_PY: &str = r#"
import json, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import nmd_monitor
state = Path(sys.argv[2])
batches = json.load(sys.stdin)
store = nmd_monitor.Store(state, {"probes": []})
try:
    for batch in batches:
        store.record(batch["results"], now=batch["now"])
finally:
    store.close()
"#;

const READ_PY: &str = r#"
import json, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import nmd_monitor
state = Path(sys.argv[2])
frozen = float(sys.argv[3])
time.time = lambda: frozen
sys.stdout.write(json.dumps(nmd_monitor.read_snapshot(state, limit=100), ensure_ascii=False, indent=2, allow_nan=False))
"#;

#[test]
fn scripted_snapshots_match_python_both_ways() {
    let rust_dir = private_dir("rust");
    let python_dir = private_dir("py");
    rust_write(&rust_dir);
    python_write(&python_dir);
    let now = 1_700_000_090.5;
    let rust_of_rust = rust_read(&rust_dir, now);
    let python_of_rust = python_read(&rust_dir, now);
    let rust_of_python = rust_read(&python_dir, now);
    let python_of_python = python_read(&python_dir, now);
    assert_eq!(rust_of_rust, python_of_python, "rust writer/reader drifted");
    assert_eq!(
        python_of_rust, python_of_python,
        "rust writer payload drifted"
    );
    assert_eq!(rust_of_python, python_of_python, "rust reader drifted");
    let _ = std::fs::remove_dir_all(rust_dir);
    let _ = std::fs::remove_dir_all(python_dir);
}

#[test]
fn dashboard_capabilities_match_python_update_order() {
    let cases = [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (false, true, false),
    ];
    for (egress, config, deploy) in cases {
        let output = python()
            .arg("-c")
            .arg(CAPABILITIES_PY)
            .arg(scripts())
            .arg(if egress { "1" } else { "0" })
            .arg(if config { "1" } else { "0" })
            .arg(if deploy { "1" } else { "0" })
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected = String::from_utf8(output.stdout).unwrap();
        assert_eq!(
            dashboard_capabilities(host_platform(), egress, config, deploy),
            expected,
            "egress={egress} config={config} deploy={deploy}"
        );
    }
}

const CAPABILITIES_PY: &str = r#"
import json, sys
sys.path.insert(0, sys.argv[1])
import nmd_platform
enabled = sys.argv[2] == "1"
config_enabled = sys.argv[3] == "1"
deploy = sys.argv[4] == "1"
value = nmd_platform.capabilities()
value.update(local_egress_control=enabled, channel_management=enabled,
             network_mutations=deploy, config_management=config_enabled,
             read_only_gui=not (enabled or config_enabled))
sys.stdout.write(json.dumps(value, ensure_ascii=False, allow_nan=False))
"#;

#[test]
fn loopback_panel_matches_capabilities_and_refuses_bad_requests() {
    let state = private_dir("panel").join("missing");
    let panel = Panel::new(state.clone(), None, None, None, scripts(), repo_web());
    let expected = dashboard_capabilities(host_platform(), false, false, false);
    let running = panel::spawn(panel, 0).unwrap();
    let port = running.port;
    let caps = http(port, "GET", "/api/capabilities", "127.0.0.1", &[]);
    assert_eq!(caps.status, 200, "{}", caps.body);
    assert_eq!(caps.body, expected);
    assert!(caps.head.contains("Server: NMDLocalDashboard \r\n"));
    assert!(caps.head.contains("HTTP/1.0 200 OK\r\n"));
    assert!(!caps.body.ends_with('\n'));
    assert!(!state.exists(), "snapshot read must not create state");
    let snap = http(port, "GET", "/api/snapshot", "127.0.0.1", &[]);
    assert_eq!(snap.status, 200);
    assert!(
        snap.body.contains("\"state\": \"no_data\"") || snap.body.contains("\"state\":\"no_data\"")
    );
    assert!(!state.exists());
    let denied = http(port, "GET", "/api/snapshot", "evil.invalid", &[]);
    assert_eq!(denied.status, 403);
    assert_eq!(denied.body, "{\"error\": \"host_not_allowed\"}");
    let missing = http(port, "GET", "/%2e%2e", "127.0.0.1", &[]);
    assert_eq!(missing.status, 404);
    assert_eq!(missing.body, "{\"error\": \"not_found\"}");
    let query = http(port, "GET", "/api/snapshot?x=1", "127.0.0.1", &[]);
    assert_eq!(query.status, 400);
    assert_eq!(query.body, "{\"error\": \"invalid_path\"}");
    let put = http(port, "PUT", "/api/snapshot", "127.0.0.1", &[]);
    assert_eq!(put.status, 405);
    assert_eq!(put.body, "{\"error\": \"method_not_allowed\"}");
    let page = http(port, "GET", "/", "127.0.0.1", &[]);
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.head.contains("text/html"));
    // Linux with no sources directory reports sources unavailable before the
    // body is read. macOS and Windows close egress posts as read-only.
    let sources = http(port, "POST", "/api/egress/select", "127.0.0.1", &[]);
    if host_platform() == "linux" {
        assert_eq!(sources.status, 503);
        assert_eq!(
            sources.body,
            "{\"schema_version\": 1, \"error\": \"sources_unavailable\"}"
        );
    } else {
        assert_eq!(sources.status, 405);
        assert_eq!(sources.body, "{\"error\": \"read_only\"}");
    }
    let config = http(port, "POST", "/api/config", "127.0.0.1", &[]);
    assert_eq!(config.status, 405);
    assert_eq!(config.body, "{\"error\": \"read_only\"}");
    let exits = http(port, "GET", "/api/daemon/exits", "127.0.0.1", &[]);
    assert_eq!(exits.status, 404);
    assert_eq!(exits.body, r#"{"error": "not_found"}"#);
    for path in ["/api/daemon/takeover/exit", "/api/daemon/takeover/stop"] {
        let daemon = http(port, "POST", path, "127.0.0.1", &[]);
        assert_eq!(daemon.status, 405);
        assert_eq!(daemon.body, "{\"error\": \"read_only\"}");
    }
    drop(running);
    let _ = std::fs::remove_dir_all(state.parent().unwrap());
}

#[test]
fn post_rejects_oversized_content_length_before_reading() {
    let state = private_dir("body").join("missing");
    let panel = Panel::new(state.clone(), None, None, None, scripts(), repo_web());
    let running = panel::spawn(panel, 0).unwrap();
    let port = running.port;
    let timeout = std::time::Duration::from_secs(1);
    for (path, length) in [
        ("/api/not-a-route", "4097"),
        ("/api/daemon/takeover/stop", "4097"),
        ("/api/egress/select", "4097"),
        ("/api/egress/apply", "4097"),
        ("/api/config", "16385"),
    ] {
        let response = exchange(port, path, length, &[], timeout);
        assert_eq!(response.status, 400, "{path} {}", response.body);
        assert_eq!(response.body, "{\"error\": \"invalid_body\"}");
    }
    let unknown = exchange(port, "/api/not-a-route", "2", b"{}", timeout);
    assert_eq!(unknown.status, 405, "{}", unknown.body);
    assert_eq!(unknown.body, "{\"error\": \"method_not_allowed\"}");
    let config = exchange(port, "/api/config", "4097", &vec![b'x'; 4097], timeout);
    assert_eq!(config.status, 405, "{}", config.body);
    assert_eq!(config.body, "{\"error\": \"read_only\"}");
    let egress = exchange(
        port,
        "/api/egress/select",
        "4096",
        &vec![b'x'; 4096],
        timeout,
    );
    if host_platform() == "linux" {
        assert_eq!(egress.status, 503, "{}", egress.body);
    } else {
        assert_eq!(egress.status, 405, "{}", egress.body);
    }
    drop(running);
    let _ = std::fs::remove_dir_all(state.parent().unwrap());
}

struct Http {
    status: u16,
    head: String,
    body: String,
}

fn exchange(
    port: u16,
    path: &str,
    length: &str,
    body: &[u8],
    timeout: std::time::Duration,
) -> Http {
    let extra = [
        format!("Content-Length: {length}"),
        "Content-Type: application/json".to_string(),
    ];
    let lines: Vec<&str> = extra.iter().map(String::as_str).collect();
    let mut response = http_with(port, "POST", path, "127.0.0.1", &lines, body, timeout);
    if response.body.is_empty() && response.status == 0 {
        response.body = format!("no response within {timeout:?}");
    }
    response
}

fn http(port: u16, method: &str, path: &str, host: &str, extra: &[&str]) -> Http {
    http_with(
        port,
        method,
        path,
        host,
        extra,
        &[],
        std::time::Duration::from_secs(3),
    )
}

fn http_with(
    port: u16,
    method: &str,
    path: &str,
    host: &str,
    extra: &[&str],
    body: &[u8],
    timeout: std::time::Duration,
) -> Http {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(timeout)).unwrap();
    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    for line in extra {
        request.push_str(line);
        request.push_str("\r\n");
    }
    request.push_str("Connection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    if !body.is_empty() {
        stream.write_all(body).unwrap();
    }
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    let text = String::from_utf8_lossy(&bytes);
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_ref(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    Http {
        status,
        head: head.to_string(),
        body: body.to_string(),
    }
}
