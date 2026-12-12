//! One-shot `python3 -c` calls for the pieces phase 3 does not reimplement:
//! egress source control, dashboard apply, and an enabled macOS readonly collect.
//! The payload is stdin JSON. The long-running process stays the nmd binary.

use crate::jsonutil::{dumps, object_get, parse_json, Json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub enum BridgeError {
    Source(String),
    Unavailable,
}

const BRIDGE: &str = r#"
import json, os, sys
from pathlib import Path

def _claim_stdout():
    # Children inherit fd 1. A dashboard apply runs local-setup.sh, which
    # prints deployment and PASS lines on that fd. Point it at the null
    # device and keep the original pipe for the one JSON object below.
    sys.stdout.flush()
    saved = os.dup(sys.stdout.fileno())
    sink = os.open(os.devnull, os.O_WRONLY)
    try:
        os.dup2(sink, sys.stdout.fileno())
    finally:
        os.close(sink)
    return saved

_JSON_FD = _claim_stdout()

def _emit(obj):
    data = json.dumps(obj, ensure_ascii=False, allow_nan=False).encode("utf-8")
    view = memoryview(data)
    while view:
        written = os.write(_JSON_FD, view)
        if written <= 0:
            break
        view = view[written:]

def finish(ok, value=None, source_error=None):
    if source_error is not None:
        obj = {"ok": False, "source_error": source_error}
    elif ok:
        obj = {"ok": True, "value": value}
    else:
        obj = {"ok": False}
    _emit(obj)

sys.path.insert(0, sys.argv[1])
op = sys.argv[2]
payload = json.load(sys.stdin)

def source_error(exc):
    return type(exc).__name__ == "SourceError"

try:
    if op == "public_status":
        import egress_sources
        finish(True, egress_sources.public_status(payload["dir"], include_display=True))
    elif op == "auto_evaluate":
        try:
            import egress_sources
        except ImportError:
            finish(True, {"outcome": "off"})
        else:
            events = []
            def emit(kind, detail):
                events.append({"kind": kind, "detail": detail})
            try:
                runtime = egress_sources.auto_evaluate(payload["dir"], payload.get("runtime") or {}, emit)
            except egress_sources.SourceError:
                finish(True, {"outcome": "source", "events": events})
            except Exception:
                finish(True, {"outcome": "error", "events": events})
            else:
                finish(True, {"outcome": "ok", "runtime": runtime, "events": events})
    elif op == "macos_collect":
        import macos_readonly
        finish(True, macos_readonly.collect(payload["platform"], payload["settings"]))
    elif op == "apply":
        import manager
        finish(True, manager.apply_from_dashboard(Path(payload["root"]), payload.get("node")))
    elif op == "daemon_exits":
        import nmd_daemon
        import macos_prepare
        listing = macos_prepare.public_exit_listing(macos_prepare.read_advertised_exit_nodes())
        configured = None
        error = None
        try:
            config = nmd_daemon.load_daemon_config(payload["config"], expected_uid=os.geteuid())
            inputs = config["takeover"]["inputs"]
            configured = {
                "proxy_name": inputs["proxy_name"],
                "server": inputs["server"],
                "port": inputs["port"],
            }
        except nmd_daemon.DaemonError as exc:
            error = str(exc)
        finish(True, {
            "schema_version": 1,
            "availability": listing["availability"],
            "reason": listing["reason"],
            "nodes": listing["nodes"],
            "skipped": listing["skipped"],
            "configured": configured,
            "config_error": error,
        })
    elif op == "daemon_exit_save":
        import nmd_daemon
        try:
            loaded = nmd_daemon.update_takeover_inputs(payload["config"], payload["body"])
        except nmd_daemon.DaemonError as exc:
            finish(True, {"error": str(exc)})
        except OSError:
            finish(True, {"error": "config_unavailable"})
        else:
            inputs = loaded["takeover"]["inputs"]
            finish(True, {
                "result": "exit_saved",
                "on_boot": loaded["takeover"]["on_boot"],
                "takeover_started": False,
                "inputs": {
                    "proxy_name": inputs["proxy_name"],
                    "server": inputs["server"],
                    "port": inputs["port"],
                },
            })
    else:
        import egress_sources
        directory = payload["dir"]
        store = egress_sources.Store(directory)
        if op == "put_source":
            egress_sources.put_source(store, payload["id"], payload["definition"])
            finish(True, {"result": "saved_pending_apply"})
        elif op == "rename_source":
            egress_sources.rename_source(store, payload["id"], payload["display_name"])
            finish(True, {"result": "channel_renamed"})
        elif op == "refresh":
            egress_sources.refresh(store, payload["id"])
            finish(True, {"result": "refreshed_pending_apply"})
        elif op == "select":
            egress_sources.select(store, payload["node"])
            finish(True, {"result": "selected_and_observed", "active": payload["node"]})
        elif op == "delay":
            finish(True, egress_sources.delay_test(directory, payload["node"]))
        elif op == "diagnose":
            import egress_diagnose
            finish(True, egress_diagnose.build_report(directory))
        elif op == "auto_configure":
            finish(True, egress_sources.auto_configure(store, payload["body"]))
        else:
            finish(False)
except Exception as exc:
    if source_error(exc):
        finish(False, source_error=str(exc))
    else:
        finish(False)
"#;

pub fn call(scripts: &Path, op: &str, payload: &Json) -> Result<Json, BridgeError> {
    let body = dumps(payload, None).map_err(|()| BridgeError::Unavailable)?;
    let mut launch = launch(scripts, op);
    let mut child = match launch.spawn() {
        Ok(child) => child,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            if let Some(retry) = alternate_python() {
                let mut command = Command::new(retry);
                command
                    .arg("-c")
                    .arg(BRIDGE)
                    .arg(scripts)
                    .arg(op)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                match command.spawn() {
                    Ok(child) => child,
                    Err(_) => return Err(BridgeError::Unavailable),
                }
            } else {
                return Err(BridgeError::Unavailable);
            }
        }
        Err(_) => return Err(BridgeError::Unavailable),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|_| BridgeError::Unavailable)?;
    let text = String::from_utf8_lossy(&output.stdout);
    let value = parse_json(text.trim(), false).map_err(|_| BridgeError::Unavailable)?;
    if matches!(object_get(&value, "ok"), Some(Json::Bool(true))) {
        return Ok(object_get(&value, "value").cloned().unwrap_or(Json::Null));
    }
    if let Some(Json::String(error)) = object_get(&value, "source_error") {
        return Err(BridgeError::Source(error.clone()));
    }
    Err(BridgeError::Unavailable)
}

fn launch(scripts: &Path, op: &str) -> Command {
    let mut command = Command::new(primary_python());
    command
        .arg("-c")
        .arg(BRIDGE)
        .arg(scripts)
        .arg(op)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let _ = scripts;
    command
}

fn primary_python() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

fn alternate_python() -> Option<&'static str> {
    if cfg!(windows) {
        Some("python3")
    } else {
        Some("python")
    }
}

#[cfg(test)]
mod tests {
    use super::call;
    use crate::jsonutil::{object_get, Json};

    const NOISY_MANAGER: &str = r#"
import os, subprocess, sys

def apply_from_dashboard(root, node):
    os.write(1, b"PASS from-parent\n")
    subprocess.run(
        [sys.executable, "-c", "import os; os.write(1, b'PASS from-child\\n')"],
        check=False,
    )
    return {"status": "succeeded", "applied": True}
"#;

    #[test]
    fn apply_stdout_noise_stays_out_of_the_json() {
        let dir = std::env::temp_dir().join(format!(
            "nmd-bridge-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("manager.py"), NOISY_MANAGER).unwrap();
        let payload = Json::object([("root", Json::String(dir.display().to_string()))]);
        let value = match call(&dir, "apply", &payload) {
            Ok(value) => value,
            Err(crate::bridge::BridgeError::Source(error)) => {
                panic!("bridge source error: {error}")
            }
            Err(crate::bridge::BridgeError::Unavailable) => {
                panic!("bridge response was not JSON")
            }
        };
        assert_eq!(
            object_get(&value, "status").and_then(Json::as_str),
            Some("succeeded")
        );
        assert_eq!(object_get(&value, "applied"), Some(&Json::Bool(true)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
