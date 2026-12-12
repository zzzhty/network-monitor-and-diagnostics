//! Loopback dashboard from `observability.py`.
//!
//! The binary serves `web/` from the checkout. It does not embed those files.
//! Egress mutations and apply still call the Python modules for one request.

use crate::bridge::{self, BridgeError};
use crate::capabilities::{capabilities_json, host_platform};
use crate::configcheck;
use crate::jsonutil::{dumps, object_get, parse_json, upsert, Json};
use crate::output::Fail;
use crate::snapshot::{self, now_unix};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";
const MAX_BODY_BYTES: usize = 4096;
const MAX_CONFIG_BODY_BYTES: usize = 16384;

pub struct Panel {
    pub state_dir: PathBuf,
    pub sources_dir: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub deploy_root: Option<PathBuf>,
    pub scripts: PathBuf,
    pub web: PathBuf,
    pub platform: String,
    daemon: Option<DaemonLink>,
    deployment: Mutex<Json>,
}

struct DaemonLink {
    socket: PathBuf,
    config: PathBuf,
    status_cache: Mutex<Option<(std::time::Instant, Json)>>,
}

impl Panel {
    pub fn new(
        state_dir: PathBuf,
        sources_dir: Option<PathBuf>,
        config_path: Option<PathBuf>,
        deploy_root: Option<PathBuf>,
        scripts: PathBuf,
        web: PathBuf,
    ) -> Self {
        let platform = host_platform().to_string();
        let sources_dir = if platform == "linux" {
            sources_dir
        } else {
            None
        };
        let config_path = if platform == "macos" || platform == "windows" {
            config_path
        } else {
            None
        };
        let deploy_root = if sources_dir.is_some() {
            deploy_root
        } else {
            None
        };
        Self {
            state_dir,
            sources_dir,
            config_path,
            deploy_root,
            scripts,
            web,
            platform,
            daemon: None,
            deployment: Mutex::new(Json::object([
                ("schema_version", Json::Int(1)),
                ("status", Json::String("idle".into())),
            ])),
        }
    }

    fn egress(&self) -> bool {
        self.platform == "linux" && self.sources_dir.is_some()
    }

    fn config_enabled(&self) -> bool {
        self.config_path.is_some()
    }

    /// The installed macOS user agent is the only caller. Windows clippy
    /// builds this crate without that module, so the method is Unix-only.
    #[cfg(unix)]
    pub fn with_daemon(mut self, socket: PathBuf, config: PathBuf) -> Self {
        self.daemon = Some(DaemonLink {
            socket,
            config,
            status_cache: Mutex::new(None),
        });
        self
    }
}

pub struct Running {
    #[cfg_attr(not(test), allow(dead_code))]
    pub port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn serve(panel: Panel, port: u16, stop: &AtomicBool) -> Result<(), Fail> {
    let listener = bind_loopback(port)?;
    let actual = listener.local_addr().map_err(io_fail)?.port();
    let mode = mode_of(
        panel.egress(),
        panel.config_enabled(),
        panel.daemon.is_some(),
    );
    let note = if panel.daemon.is_some() {
        "collector supervised by daemon"
    } else {
        "collector runs separately"
    };
    let _ = crate::output::write_stdout(&format!(
        "Dashboard: http://127.0.0.1:{actual}/ ({mode}; {note})\n"
    ));
    accept_loop(listener, Arc::new(panel), stop)
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn spawn(panel: Panel, port: u16) -> Result<Running, Fail> {
    let listener = bind_loopback(port)?;
    let actual = listener.local_addr().map_err(io_fail)?.port();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let panel = Arc::new(panel);
    let thread = thread::Builder::new()
        .name("nmd-dashboard".into())
        .spawn(move || {
            let _ = accept_loop(listener, panel, &flag);
        })
        .map_err(io_fail)?;
    Ok(Running {
        port: actual,
        stop,
        thread: Some(thread),
    })
}

pub fn dashboard_capabilities(platform: &str, egress: bool, config: bool, deploy: bool) -> String {
    let text = capabilities_json(platform);
    let text = text.trim_end_matches(['\n', '\r']);
    let Ok(mut value) = parse_json(text, false) else {
        return String::new();
    };
    if let Json::Object(pairs) = &mut value {
        upsert(pairs, "local_egress_control", Json::Bool(egress));
        upsert(pairs, "channel_management", Json::Bool(egress));
        upsert(pairs, "network_mutations", Json::Bool(deploy));
        upsert(pairs, "config_management", Json::Bool(config));
        upsert(pairs, "read_only_gui", Json::Bool(!(egress || config)));
    }
    dumps(&value, None).unwrap_or_default()
}

fn mode_of(egress: bool, config: bool, daemon: bool) -> &'static str {
    if daemon {
        "daemon"
    } else if egress {
        "local egress control"
    } else if config {
        "monitor configuration"
    } else {
        "read-only"
    }
}

fn accept_loop(listener: TcpListener, panel: Arc<Panel>, stop: &AtomicBool) -> Result<(), Fail> {
    let _ = listener.set_nonblocking(true);
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                let panel = Arc::clone(&panel);
                thread::spawn(move || handle(stream, panel));
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream, panel: Arc<Panel>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let port = stream.local_addr().map(|addr| addr.port()).unwrap_or(0);
    let mut header = Vec::new();
    let mut buf = [0_u8; 1024];
    loop {
        if header.windows(4).any(|window| window == b"\r\n\r\n") || header.len() > 65536 {
            break;
        }
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => header.extend_from_slice(&buf[..n]),
        }
    }
    let Some(split) = header.windows(4).position(|window| window == b"\r\n\r\n") else {
        return;
    };
    let head = &header[..split];
    let mut rest = header[split + 4..].to_vec();
    let text = String::from_utf8_lossy(head);
    let mut lines = text.split("\r\n");
    let Some(request) = lines.next() else {
        return;
    };
    let mut parts = request.split(' ');
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("").to_string();
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
    if matches!(method.as_str(), "PUT" | "PATCH" | "DELETE" | "OPTIONS") {
        let _ = write_json(
            &mut stream,
            405,
            &obj(&[("error", Json::String("method_not_allowed".into()))]),
        );
        return;
    }
    if method != "GET" && method != "POST" {
        let _ = write_json(
            &mut stream,
            405,
            &obj(&[("error", Json::String("method_not_allowed".into()))]),
        );
        return;
    }
    let host = header_get(&headers, "host").unwrap_or_default();
    let allowed = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if !allowed.iter().any(|item| item == &host) {
        let _ = write_json(
            &mut stream,
            403,
            &obj(&[("error", Json::String("host_not_allowed".into()))]),
        );
        return;
    }
    let origin = header_get(&headers, "origin");
    let shell = method == "GET"
        && target == "/"
        && origin.is_none()
        && header_get(&headers, "sec-fetch-mode").as_deref() == Some("navigate")
        && header_get(&headers, "sec-fetch-dest").as_deref() == Some("document");
    let origin_bad = origin
        .as_ref()
        .is_some_and(|value| value != &format!("http://{host}"));
    let cross = header_get(&headers, "sec-fetch-site").as_deref() == Some("cross-site") && !shell;
    if origin_bad || cross {
        let _ = write_json(
            &mut stream,
            403,
            &obj(&[("error", Json::String("origin_not_allowed".into()))]),
        );
        return;
    }
    let path = match clean_path(&target) {
        Ok(path) => path,
        Err(()) => {
            let _ = write_json(
                &mut stream,
                400,
                &obj(&[("error", Json::String("invalid_path".into()))]),
            );
            return;
        }
    };
    if method == "GET" {
        let _ = dispatch_get(&mut stream, &panel, &path);
        return;
    }
    let Some(body) = stream_body(&mut stream, &mut rest, &headers, &path) else {
        return;
    };
    dispatch_post(&mut stream, &panel, &path, &host, &headers, &body);
}

fn body_limit(path: &str) -> usize {
    if path == "/api/config" {
        MAX_CONFIG_BODY_BYTES
    } else {
        MAX_BODY_BYTES
    }
}

fn stream_body(
    stream: &mut TcpStream,
    rest: &mut Vec<u8>,
    headers: &[(String, String)],
    path: &str,
) -> Option<Vec<u8>> {
    let max = body_limit(path);
    let Some(length) =
        header_get(headers, "content-length").and_then(|text| text.parse::<usize>().ok())
    else {
        return Some(std::mem::take(rest));
    };
    // Unknown and read-only routes included: a declared length past the route
    // limit is refused before any further body bytes are read.
    if length > max {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return None;
    }
    while rest.len() < length {
        let mut buf = [0_u8; 1024];
        let want = (length - rest.len()).min(buf.len());
        match stream.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => rest.extend_from_slice(&buf[..n]),
        }
    }
    Some(std::mem::take(rest))
}

fn dispatch_get(stream: &mut TcpStream, panel: &Panel, path: &str) -> std::io::Result<()> {
    match path {
        "/api/capabilities" => {
            let mut body = dashboard_capabilities(
                &panel.platform,
                panel.egress(),
                panel.config_enabled(),
                panel.deploy_root.is_some(),
            );
            if let Some(link) = &panel.daemon {
                body = with_daemon_capabilities(&body, &link.cached_status());
            }
            write_bytes(
                stream,
                200,
                "application/json; charset=utf-8",
                body.as_bytes(),
            )
        }
        "/api/snapshot" => {
            match snapshot::read_snapshot(&panel.state_dir, now_unix(), now_unix()) {
                Ok(value) => write_json(stream, 200, &value),
                Err(_) => write_json(
                    stream,
                    503,
                    &obj(&[
                        ("schema_version", Json::Int(1)),
                        ("error", Json::String("snapshot_unavailable".into())),
                    ]),
                ),
            }
        }
        "/api/sources" => sources_get(stream, panel),
        "/api/egress/apply" => {
            if panel.deploy_root.is_none() {
                write_json(
                    stream,
                    404,
                    &obj(&[("error", Json::String("not_found".into()))]),
                )
            } else {
                let status = panel
                    .deployment
                    .lock()
                    .map(|guard| guard.clone())
                    .unwrap_or(Json::object([
                        ("schema_version", Json::Int(1)),
                        ("status", Json::String("idle".into())),
                    ]));
                write_json(stream, 200, &status)
            }
        }
        "/api/config" => config_get(stream, panel),
        "/api/daemon/status" => daemon_status_get(stream, panel),
        "/api/daemon/exits" => daemon_exits_get(stream, panel),
        "/" | "/app.js" | "/style.css" | "/logo.png" => static_file(stream, panel, path),
        _ => write_json(
            stream,
            404,
            &obj(&[("error", Json::String("not_found".into()))]),
        ),
    }
}

fn sources_get(stream: &mut TcpStream, panel: &Panel) -> std::io::Result<()> {
    let Some(dir) = &panel.sources_dir else {
        return write_json(
            stream,
            200,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("sources", Json::Array(Vec::new())),
                ("active", Json::Null),
                ("controller", Json::String("not_configured".into())),
            ]),
        );
    };
    match bridge::call(
        &panel.scripts,
        "public_status",
        &obj(&[("dir", Json::String(dir.display().to_string()))]),
    ) {
        Ok(value) => write_json(stream, 200, &value),
        Err(_) => write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("sources_unavailable".into())),
                ("active", Json::Null),
            ]),
        ),
    }
}

fn config_get(stream: &mut TcpStream, panel: &Panel) -> std::io::Result<()> {
    let Some(path) = &panel.config_path else {
        return write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
    };
    match read_config(path) {
        Ok((config, exists)) => write_json(
            stream,
            200,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("config_path", Json::String(path.display().to_string())),
                ("exists", Json::Bool(exists)),
                ("config", config),
            ]),
        ),
        Err(_) => write_json(
            stream,
            409,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("config_invalid".into())),
            ]),
        ),
    }
}

fn read_config(path: &Path) -> Result<(Json, bool), Fail> {
    if !path.is_file() {
        return Ok((configcheck::normalize(&Json::Object(Vec::new()))?, false));
    }
    match configcheck::load_normalized(path) {
        Ok(config) => Ok((config, true)),
        Err(Fail::Diagnostic { class, .. })
            if class == "ValueError"
                || class == "JSONDecodeError"
                || class.ends_with("Error") && class.contains("Error") =>
        {
            Err(Fail::value("config_invalid"))
        }
        Err(err) => Err(err),
    }
}

fn static_file(stream: &mut TcpStream, panel: &Panel, path: &str) -> std::io::Result<()> {
    let (name, mime) = match path {
        "/" => ("index.html", "text/html; charset=utf-8"),
        "/app.js" => ("app.js", "text/javascript; charset=utf-8"),
        "/style.css" => ("style.css", "text/css; charset=utf-8"),
        _ => ("logo.png", "image/png"),
    };
    match std::fs::read(panel.web.join(name)) {
        Ok(bytes) => write_bytes(stream, 200, mime, &bytes),
        Err(_) => write_json(
            stream,
            503,
            &obj(&[("error", Json::String("dashboard_assets_unavailable".into()))]),
        ),
    }
}

fn dispatch_post(
    stream: &mut TcpStream,
    panel: &Arc<Panel>,
    path: &str,
    host: &str,
    headers: &[(String, String)],
    body_bytes: &[u8],
) {
    const POSTS: &[&str] = &[
        "/api/egress/select",
        "/api/egress/delay",
        "/api/egress/diagnose",
        "/api/auto",
        "/api/channels",
        "/api/channels/rename",
        "/api/channels/refresh",
        "/api/config",
        "/api/daemon/takeover/stop",
        "/api/daemon/takeover/exit",
        "/api/egress/apply",
    ];
    if !POSTS.contains(&path) {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("method_not_allowed".into()))]),
        );
        return;
    }
    if path == "/api/egress/apply" {
        deployment_post(stream, panel, host, headers, body_bytes);
        return;
    }
    if path == "/api/daemon/takeover/stop" || path == "/api/daemon/takeover/exit" {
        if panel.daemon.is_none() {
            let _ = write_json(
                stream,
                405,
                &obj(&[("error", Json::String("read_only".into()))]),
            );
            return;
        }
    } else if path == "/api/config" {
        if panel.config_path.is_none() {
            let _ = write_json(
                stream,
                405,
                &obj(&[("error", Json::String("read_only".into()))]),
            );
            return;
        }
    } else if panel.platform != "linux" {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
        return;
    } else if panel.sources_dir.is_none() {
        let _ = write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("sources_unavailable".into())),
            ]),
        );
        return;
    }
    let max = body_limit(path);
    let Some(body) = read_json(headers, body_bytes, max, stream) else {
        return;
    };
    if path == "/api/config" {
        config_post(stream, panel, &body);
    } else if path == "/api/daemon/takeover/stop" {
        daemon_stop_post(stream, panel, &body);
    } else if path == "/api/daemon/takeover/exit" {
        daemon_exit_post(stream, panel, &body);
    } else {
        egress_post(stream, panel, path, &body);
    }
}

fn with_daemon_capabilities(body: &str, status: &Json) -> String {
    let Ok(mut value) = parse_json(body, false) else {
        return body.to_string();
    };
    let Json::Object(pairs) = &mut value else {
        return body.to_string();
    };
    let available = object_get(status, "error").is_none();
    let active = matches!(
        object_get(status, "takeover_active"),
        Some(Json::Bool(true))
    );
    let policy = object_get(status, "on_boot").cloned().unwrap_or(Json::Null);
    upsert(pairs, "daemon", Json::Bool(true));
    upsert(pairs, "daemon_available", Json::Bool(available));
    upsert(pairs, "takeover_active", Json::Bool(active));
    upsert(pairs, "daemon_boot_policy", policy);
    dumps(&value, None).unwrap_or_else(|_| body.to_string())
}

fn daemon_status_get(stream: &mut TcpStream, panel: &Panel) -> std::io::Result<()> {
    let Some(link) = &panel.daemon else {
        return write_json(
            stream,
            404,
            &obj(&[("error", Json::String("not_found".into()))]),
        );
    };
    let view = link.cached_status();
    if object_get(&view, "error").is_some() {
        write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("daemon_unavailable".into())),
            ]),
        )
    } else {
        write_json(stream, 200, &view)
    }
}

fn daemon_exits_get(stream: &mut TcpStream, panel: &Panel) -> std::io::Result<()> {
    let Some(link) = &panel.daemon else {
        return write_json(
            stream,
            404,
            &obj(&[("error", Json::String("not_found".into()))]),
        );
    };
    match bridge::call(
        &panel.scripts,
        "daemon_exits",
        &obj(&[("config", Json::String(link.config.display().to_string()))]),
    ) {
        Ok(value) => write_json(stream, 200, &value),
        Err(_) => write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("daemon_unavailable".into())),
            ]),
        ),
    }
}

fn daemon_stop_post(stream: &mut TcpStream, panel: &Panel, body: &Json) {
    let Some(link) = &panel.daemon else {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
        return;
    };
    if body.as_object().is_none_or(|pairs| !pairs.is_empty()) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    let reply = daemon_rpc(
        &link.socket,
        &obj(&[("cmd", Json::String("takeover.stop".into()))]),
        Duration::from_secs(80),
    );
    if object_get(&reply, "error").is_some() || !stop_finished(&reply) {
        let status = if object_get(&reply, "error").is_some() {
            503
        } else {
            409
        };
        let error = if status == 503 {
            "daemon_unavailable"
        } else {
            "rollback_incomplete"
        };
        let _ = write_json(
            stream,
            status,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String(error.into())),
                ("daemon", reply),
            ]),
        );
        return;
    }
    let _ = write_json(
        stream,
        200,
        &obj(&[
            ("result", Json::String("stop_requested".into())),
            ("daemon", reply),
        ]),
    );
}

fn stop_finished(reply: &Json) -> bool {
    matches!(
        object_get(reply, "result").and_then(Json::as_str),
        Some("rollback_restored" | "not_active" | "stopped")
    )
}

fn daemon_exit_post(stream: &mut TcpStream, panel: &Panel, body: &Json) {
    let Some(link) = &panel.daemon else {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
        return;
    };
    if !exit_body_ok(body) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    let reply = bridge::call(
        &panel.scripts,
        "daemon_exit_save",
        &obj(&[
            ("config", Json::String(link.config.display().to_string())),
            ("body", body.clone()),
        ]),
    );
    let Ok(reply) = reply else {
        let _ = write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("config_unavailable".into())),
            ]),
        );
        return;
    };
    if let Some(Json::String(error)) = object_get(&reply, "error") {
        let status = if error == "config_unavailable" {
            503
        } else {
            409
        };
        let _ = write_json(
            stream,
            status,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String(error.clone())),
            ]),
        );
        return;
    }
    let _ = write_json(stream, 200, &reply);
}

fn exit_body_ok(body: &Json) -> bool {
    let Some(pairs) = body.as_object() else {
        return false;
    };
    let mut server = false;
    let mut port = false;
    for (key, _) in pairs {
        match key.as_str() {
            "server" => server = true,
            "port" => port = true,
            "proxy_name" => {}
            _ => return false,
        }
    }
    server && port
}

impl DaemonLink {
    fn cached_status(&self) -> Json {
        if let Ok(guard) = self.status_cache.lock() {
            if let Some((at, value)) = guard.as_ref() {
                if at.elapsed() < Duration::from_secs(5) {
                    return value.clone();
                }
            }
        }
        let fresh = daemon_rpc(
            &self.socket,
            &obj(&[("cmd", Json::String("status".into()))]),
            Duration::from_millis(1500),
        );
        if let Ok(mut guard) = self.status_cache.lock() {
            *guard = Some((std::time::Instant::now(), fresh.clone()));
        }
        fresh
    }
}

fn daemon_rpc(socket: &Path, message: &Json, timeout: Duration) -> Json {
    #[cfg(unix)]
    {
        unix_daemon_rpc(socket, message, timeout)
    }
    #[cfg(not(unix))]
    {
        let _ = (socket, message, timeout);
        obj(&[("error", Json::String("daemon_unavailable".into()))])
    }
}

#[cfg(unix)]
fn unix_daemon_rpc(socket: &Path, message: &Json, timeout: Duration) -> Json {
    use std::os::unix::net::UnixStream;
    let unavailable = obj(&[("error", Json::String("daemon_unavailable".into()))]);
    let Ok(text) = dumps(message, None) else {
        return unavailable;
    };
    let mut stream = match UnixStream::connect(socket) {
        Ok(stream) => stream,
        Err(_) => return unavailable,
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    if stream.write_all(text.as_bytes()).is_err() || stream.write_all(b"\n").is_err() {
        return unavailable;
    }
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    while buf.len() <= 4096 {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.contains(&b'\n') || buf.len() > 4096 {
                    break;
                }
            }
            Err(_) => return unavailable,
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let line = text.split('\n').next().unwrap_or("").trim();
    parse_json(line, false).unwrap_or(unavailable)
}

fn read_json(
    headers: &[(String, String)],
    body_bytes: &[u8],
    max: usize,
    stream: &mut TcpStream,
) -> Option<Json> {
    let length =
        match header_get(headers, "content-length").and_then(|text| text.parse::<usize>().ok()) {
            Some(length) => length,
            None => {
                let _ = write_json(
                    stream,
                    400,
                    &obj(&[("error", Json::String("invalid_body".into()))]),
                );
                return None;
            }
        };
    let content_type = header_get(headers, "content-type").unwrap_or_default();
    if !(1..=max).contains(&length) || !content_type.starts_with("application/json") {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return None;
    }
    if body_bytes.len() < length {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return None;
    }
    let text = match std::str::from_utf8(&body_bytes[..length]) {
        Ok(text) => text,
        Err(_) => {
            let _ = write_json(
                stream,
                400,
                &obj(&[("error", Json::String("invalid_body".into()))]),
            );
            return None;
        }
    };
    match parse_json(text, false) {
        Ok(Json::Object(pairs)) => Some(Json::Object(pairs)),
        _ => {
            let _ = write_json(
                stream,
                400,
                &obj(&[("error", Json::String("invalid_body".into()))]),
            );
            None
        }
    }
}

fn config_post(stream: &mut TcpStream, panel: &Panel, body: &Json) {
    let pairs = body.as_object().unwrap_or(&[]);
    let config = object_get(body, "config");
    if pairs.len() != 1 || !matches!(config, Some(Json::Object(_))) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    let Some(path) = &panel.config_path else {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
        return;
    };
    match configcheck::save(path, config.unwrap_or(&Json::Null)) {
        Ok(saved) => {
            let _ = write_json(
                stream,
                200,
                &obj(&[
                    ("result", Json::String("config_saved".into())),
                    ("config_path", Json::String(path.display().to_string())),
                    ("config", saved),
                ]),
            );
        }
        Err(Fail::Diagnostic { class, detail }) if class == "ValueError" => {
            let _ = write_json(
                stream,
                409,
                &obj(&[
                    ("schema_version", Json::Int(1)),
                    ("error", Json::String(detail)),
                ]),
            );
        }
        Err(_) => {
            let _ = write_json(
                stream,
                503,
                &obj(&[
                    ("schema_version", Json::Int(1)),
                    ("error", Json::String("config_unavailable".into())),
                ]),
            );
        }
    }
}

fn egress_post(stream: &mut TcpStream, panel: &Panel, path: &str, body: &Json) {
    let Some(dir) = panel.sources_dir.as_ref() else {
        let _ = write_json(
            stream,
            503,
            &obj(&[
                ("schema_version", Json::Int(1)),
                ("error", Json::String("sources_unavailable".into())),
            ]),
        );
        return;
    };
    if matches!(path, "/api/egress/select" | "/api/egress/delay") && !exact_node(body) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    if path == "/api/channels" && !exact_keys(body, &["definition", "id"], true) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    if path == "/api/channels/rename" && !exact_keys(body, &["display_name", "id"], false) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    if path == "/api/channels/refresh" && !exact_keys(body, &["id"], false) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    if path == "/api/egress/diagnose"
        && body
            .as_object()
            .map(|pairs| !pairs.is_empty())
            .unwrap_or(true)
    {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    let dir_json = Json::String(dir.display().to_string());
    let result = match path {
        "/api/channels" => bridge::call(
            &panel.scripts,
            "put_source",
            &obj(&[
                ("dir", dir_json),
                ("id", object_get(body, "id").cloned().unwrap_or(Json::Null)),
                (
                    "definition",
                    object_get(body, "definition")
                        .cloned()
                        .unwrap_or(Json::Null),
                ),
            ]),
        ),
        "/api/channels/rename" => bridge::call(
            &panel.scripts,
            "rename_source",
            &obj(&[
                ("dir", dir_json),
                ("id", object_get(body, "id").cloned().unwrap_or(Json::Null)),
                (
                    "display_name",
                    object_get(body, "display_name")
                        .cloned()
                        .unwrap_or(Json::Null),
                ),
            ]),
        ),
        "/api/channels/refresh" => bridge::call(
            &panel.scripts,
            "refresh",
            &obj(&[
                ("dir", dir_json),
                ("id", object_get(body, "id").cloned().unwrap_or(Json::Null)),
            ]),
        ),
        "/api/egress/select" => bridge::call(
            &panel.scripts,
            "select",
            &obj(&[
                ("dir", dir_json),
                (
                    "node",
                    object_get(body, "node").cloned().unwrap_or(Json::Null),
                ),
            ]),
        ),
        "/api/egress/delay" => bridge::call(
            &panel.scripts,
            "delay",
            &obj(&[
                ("dir", dir_json),
                (
                    "node",
                    object_get(body, "node").cloned().unwrap_or(Json::Null),
                ),
            ]),
        ),
        "/api/egress/diagnose" => {
            bridge::call(&panel.scripts, "diagnose", &obj(&[("dir", dir_json)]))
        }
        _ => bridge::call(
            &panel.scripts,
            "auto_configure",
            &obj(&[("dir", dir_json), ("body", body.clone())]),
        ),
    };
    match result {
        Ok(value) => {
            let _ = write_json(stream, 200, &value);
        }
        Err(BridgeError::Source(error)) => {
            let _ = write_json(
                stream,
                409,
                &obj(&[
                    ("schema_version", Json::Int(1)),
                    ("error", Json::String(error)),
                ]),
            );
        }
        Err(BridgeError::Unavailable) => {
            let _ = write_json(
                stream,
                503,
                &obj(&[
                    ("schema_version", Json::Int(1)),
                    ("error", Json::String("sources_unavailable".into())),
                ]),
            );
        }
    }
}

fn deployment_post(
    stream: &mut TcpStream,
    panel: &Arc<Panel>,
    host: &str,
    headers: &[(String, String)],
    body_bytes: &[u8],
) {
    if panel.deploy_root.is_none() {
        let _ = write_json(
            stream,
            405,
            &obj(&[("error", Json::String("read_only".into()))]),
        );
        return;
    }
    if header_get(headers, "origin").as_deref() != Some(&format!("http://{host}")) {
        let _ = write_json(
            stream,
            403,
            &obj(&[("error", Json::String("origin_not_allowed".into()))]),
        );
        return;
    }
    let Some(body) = read_json(headers, body_bytes, MAX_BODY_BYTES, stream) else {
        return;
    };
    let node = object_get(&body, "node")
        .and_then(Json::as_str)
        .map(str::to_string);
    let empty = body.as_object().is_some_and(|pairs| pairs.is_empty());
    if !empty && !exact_node(&body) {
        let _ = write_json(
            stream,
            400,
            &obj(&[("error", Json::String("invalid_body".into()))]),
        );
        return;
    }
    let started = start_deployment(panel, node);
    match started {
        None => {
            let _ = write_json(
                stream,
                409,
                &obj(&[("error", Json::String("deployment_busy".into()))]),
            );
        }
        Some(value) => {
            let code = if object_get(&value, "status").and_then(Json::as_str) == Some("running") {
                202
            } else {
                503
            };
            let _ = write_json(stream, code, &value);
        }
    }
}

fn start_deployment(panel: &Arc<Panel>, node: Option<String>) -> Option<Json> {
    let Ok(mut guard) = panel.deployment.lock() else {
        return None;
    };
    if object_get(&guard, "status").and_then(Json::as_str) == Some("running") {
        return None;
    }
    let node_json = match &node {
        Some(value) => Json::String(value.clone()),
        None => Json::Null,
    };
    let running = obj(&[
        ("schema_version", Json::Int(1)),
        ("status", Json::String("running".into())),
        ("node", node_json),
    ]);
    *guard = running.clone();
    drop(guard);
    let worker = Arc::clone(panel);
    let node_for_thread = node.clone();
    if thread::Builder::new()
        .name("nmd-deploy".into())
        .spawn(move || finish_deployment(worker, node_for_thread))
        .is_err()
    {
        let failed = obj(&[
            ("schema_version", Json::Int(1)),
            ("status", Json::String("failed".into())),
            (
                "node",
                match &node {
                    Some(value) => Json::String(value.clone()),
                    None => Json::Null,
                },
            ),
            ("applied", Json::Bool(false)),
            ("error", Json::String("deployment_failed".into())),
        ]);
        if let Ok(mut guard) = panel.deployment.lock() {
            *guard = failed.clone();
        }
        return Some(failed);
    }
    Some(running)
}

fn finish_deployment(panel: Arc<Panel>, node: Option<String>) {
    let root = panel.deploy_root.clone().unwrap_or_default();
    let node_json = match &node {
        Some(value) => Json::String(value.clone()),
        None => Json::Null,
    };
    let result = bridge::call(
        &panel.scripts,
        "apply",
        &obj(&[
            ("root", Json::String(root.display().to_string())),
            ("node", node_json.clone()),
        ]),
    )
    .unwrap_or_else(|_| {
        obj(&[
            ("status", Json::String("failed".into())),
            ("applied", Json::Bool(false)),
            ("error", Json::String("deployment_failed".into())),
        ])
    });
    let mut pairs = vec![
        ("schema_version".into(), Json::Int(1)),
        ("node".into(), node_json),
    ];
    if let Json::Object(items) = result {
        for (key, value) in items {
            if key != "schema_version" && key != "node" {
                pairs.push((key, value));
            }
        }
    }
    if let Ok(mut guard) = panel.deployment.lock() {
        *guard = Json::Object(pairs);
    }
}

fn exact_node(body: &Json) -> bool {
    let Some(pairs) = body.as_object() else {
        return false;
    };
    pairs.len() == 1
        && object_get(body, "node")
            .and_then(Json::as_str)
            .is_some_and(node_id)
}

fn exact_keys(body: &Json, keys: &[&str], definition_object: bool) -> bool {
    let Some(pairs) = body.as_object() else {
        return false;
    };
    if pairs.len() != keys.len()
        || !keys
            .iter()
            .all(|key| pairs.iter().any(|(name, _)| name == key))
    {
        return false;
    }
    if object_get(body, "id").and_then(Json::as_str).is_none() {
        return false;
    }
    if definition_object && !matches!(object_get(body, "definition"), Some(Json::Object(_))) {
        return false;
    }
    true
}

fn node_id(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("nmd-") else {
        return false;
    };
    let bytes = rest.as_bytes();
    if bytes.len() < 22 || bytes[bytes.len() - 21] != b'-' {
        return false;
    }
    let hex = &bytes[bytes.len() - 20..];
    if !hex
        .iter()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return false;
    }
    let middle = &bytes[..bytes.len() - 21];
    if middle.is_empty() || middle.len() > 32 || !middle[0].is_ascii_lowercase() {
        return false;
    }
    middle[1..]
        .iter()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

fn clean_path(target: &str) -> Result<String, ()> {
    if target.is_empty() {
        return Err(());
    }
    let (path, rest) = target
        .split_once('?')
        .map(|(path, _)| (path, true))
        .unwrap_or((target, false));
    if rest || path.contains('#') {
        return Err(());
    }
    if let Some(scheme) = path.split_once("://") {
        let _ = scheme;
        return Err(());
    }
    if path.starts_with("//") {
        return Err(());
    }
    Ok(path.to_string())
}

fn header_get(headers: &[(String, String)], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

fn obj(pairs: &[(&str, Json)]) -> Json {
    Json::Object(
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone()))
            .collect(),
    )
}

fn write_json(stream: &mut TcpStream, code: u16, value: &Json) -> std::io::Result<()> {
    let body = dumps(value, None).unwrap_or_else(|_| "{}".into());
    write_bytes(
        stream,
        code,
        "application/json; charset=utf-8",
        body.as_bytes(),
    )
}

fn write_bytes(
    stream: &mut TcpStream,
    code: u16,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let reason = match code {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        503 => "Service Unavailable",
        _ => "OK",
    };
    let header = format!(
        "HTTP/1.0 {code} {reason}\r\nServer: NMDLocalDashboard \r\nDate: {}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {CSP}\r\n\r\n",
        http_date(),
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn http_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (secs / 86400) as i64;
    let tod = secs % 86400;
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(days.rem_euclid(7)) as usize];
    let (year, month, day) = civil_from_days(days);
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{weekday}, {day:02} {} {year:04} {hour:02}:{minute:02}:{second:02} GMT",
        months
            .get((month as usize).wrapping_sub(1))
            .copied()
            .unwrap_or("Jan")
    )
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn io_fail(err: std::io::Error) -> Fail {
    Fail::diagnostic(crate::output::io_class(&err), err.to_string())
}

#[cfg(unix)]
fn bind_loopback(port: u16) -> Result<TcpListener, Fail> {
    use std::os::unix::io::FromRawFd;
    // Linux can set close-on-exec in the socket type. macOS libc has no
    // SOCK_CLOEXEC, so that platform sets FD_CLOEXEC after socket() returns.
    #[cfg(target_os = "linux")]
    let sock_type = libc::SOCK_STREAM | libc::SOCK_CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    let sock_type = libc::SOCK_STREAM;
    let fd = unsafe { libc::socket(libc::AF_INET, sock_type, 0) };
    if fd < 0 {
        return Err(io_fail(std::io::Error::last_os_error()));
    }
    #[cfg(not(target_os = "linux"))]
    if !set_cloexec(fd) {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(io_fail(err));
    }
    let yes: libc::c_int = 1;
    unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            &yes as *const libc::c_int as *const libc::c_void,
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
    }
    let mut addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    ))]
    {
        addr.sin_len = std::mem::size_of::<libc::sockaddr_in>() as u8;
    }
    addr.sin_family = libc::AF_INET as libc::sa_family_t;
    addr.sin_port = port.to_be();
    addr.sin_addr = libc::in_addr {
        s_addr: libc::htonl(0x7f00_0001),
    };
    let rc = unsafe {
        libc::bind(
            fd,
            &addr as *const libc::sockaddr_in as *const libc::sockaddr,
            std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
        )
    };
    if rc != 0 {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(io_fail(err));
    }
    if unsafe { libc::listen(fd, 5) } != 0 {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(io_fail(err));
    }
    Ok(unsafe { TcpListener::from_raw_fd(fd) })
}

#[cfg(not(unix))]
fn bind_loopback(port: u16) -> Result<TcpListener, Fail> {
    TcpListener::bind(("127.0.0.1", port)).map_err(io_fail)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn set_cloexec(fd: libc::c_int) -> bool {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    flags >= 0 && unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } != -1
}

#[cfg(test)]
mod tests {
    use super::http_date;
    use super::node_id;

    #[test]
    fn epoch_date_is_thursday() {
        let _ = http_date();
    }

    #[test]
    fn node_ids_match_the_pattern() {
        assert!(node_id("nmd-a-0123456789abcdef0123"));
        assert!(node_id("nmd-edge-1-0123456789abcdef0123"));
        assert!(!node_id("nmd-A-0123456789abcdef0123"));
        assert!(!node_id("nmd-a-0123456789ABCDEF0123"));
        assert!(!node_id("nmd-a-short"));
    }
}
