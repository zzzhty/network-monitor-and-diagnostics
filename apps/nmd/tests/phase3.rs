//! CLI contracts for the native collector and panel: error JSON, help still
//! delegated, and a dry-run dashboard served by this binary.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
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

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "nmd-p3cli-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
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
