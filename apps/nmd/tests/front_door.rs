//! The built binary against a fake `python3` and the real capabilities object.
//!
//! Unix tests check process replacement. Windows has no `exec`. Phase 6
//! points `nmd.ps1` at this binary; delegation from that entry uses
//! `NMD_PYTHON` instead of searching `PATH`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "nmd-front-{name}-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_nmd")
}

#[cfg(unix)]
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn capabilities_stdout_preserves_legacy_bytes_without_python() {
    if !non_root() {
        return;
    }
    let temp = Temp::new("empty-path");
    let expected = match std::env::consts::OS {
        "linux" => include_str!("../testdata/contracts/capabilities-linux.json"),
        "macos" => include_str!("../testdata/contracts/capabilities-macos.json"),
        "windows" => include_str!("../testdata/contracts/capabilities-windows.json"),
        _ => include_str!("../testdata/contracts/capabilities-unsupported.json"),
    }
    .replace("\r\n", "\n");
    #[cfg(windows)]
    let expected = expected.replace('\n', "\r\n");

    let output = Command::new(bin())
        .args(["machine", "capabilities"])
        .env("PATH", temp.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(output.stdout, expected.as_bytes());
}

fn non_root() -> bool {
    let output = Command::new("/usr/bin/id").arg("-u").output();
    match output {
        Ok(output) if output.status.success() => output.stdout != b"0\n",
        _ => true,
    }
}

#[test]
fn desktop_status_without_python() {
    let temp = Temp::new("no-python");

    let output = Command::new(bin())
        .args(["desktop", "status"])
        .env("PATH", temp.path())
        .env_remove("NMD_PYTHON")
        .env_remove("NMD_REQUIRE_SAFE_PYTHON")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(
            if cfg!(target_os = "linux") || (cfg!(target_os = "macos") && non_root()) {
                1
            } else {
                127
            }
        ),
        "{:?}",
        output.stderr
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("ERROR: "), "{stderr}");
    assert!(output.stdout.is_empty());
}

#[cfg(unix)]
fn write_fake_python(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("python3");
    {
        use std::io::Write;
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(
            b"#!/bin/sh\n\
             if [ -n \"${NMD_TEST_CAPTURE:-}\" ]; then\n\
             printf '%s\\036' \"$@\" > \"$NMD_TEST_CAPTURE\"\n\
             fi\n\
             if [ -n \"${NMD_TEST_PARENT:-}\" ] && [ -r \"/proc/$PPID/comm\" ]; then\n\
             cat \"/proc/$PPID/comm\" > \"$NMD_TEST_PARENT\"\n\
             fi\n\
             exit 42\n",
        )
        .unwrap();
        file.sync_all().unwrap();
    }
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&path, permissions).unwrap();
    path
}

#[cfg(unix)]
fn shell_trampoline() -> String {
    let script = fs::read_to_string(repo_root().join("nmd")).unwrap();
    let marker = "python3 -c '";
    let start = script.find(marker).unwrap() + marker.len();
    let end = script[start..].find("' \"$entry\"").unwrap();
    script[start..start + end].to_string()
}

#[cfg(unix)]
fn split_args(capture: &Path) -> Vec<String> {
    let text = fs::read_to_string(capture).unwrap();
    let mut parts: Vec<String> = text.split('\u{001e}').map(str::to_string).collect();
    if parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    parts
}

/// A script written and executed immediately can return ETXTBSY on Linux.
/// That is the kernel refusing the new image, not a delegation failure.
#[cfg(unix)]
fn output_retrying_text_busy(command: &mut Command) -> std::process::Output {
    let mut attempt = 0u64;
    loop {
        let output = command.output().unwrap();
        let busy = String::from_utf8_lossy(&output.stderr).contains("Text file busy");
        if output.status.code() == Some(42) || !busy || attempt == 7 {
            return output;
        }
        attempt += 1;
        std::thread::sleep(std::time::Duration::from_millis(25 * attempt));
    }
}

#[cfg(unix)]
#[test]
fn foreign_platform_command_obeys_host_policy() {
    let temp = Temp::new("delegate");
    write_fake_python(temp.path());
    let capture = temp.path().join("argv");
    let parent = temp.path().join("parent");
    let mut command = Command::new(bin());
    command
        .args(["macos", "takeover", "--inputs", "fixture.json"])
        .env("PATH", temp.path())
        .env("NMD_TEST_CAPTURE", &capture)
        .env("NMD_TEST_PARENT", &parent);
    let output = output_retrying_text_busy(&mut command);
    if cfg!(target_os = "linux") {
        let help = command.get_args().next().unwrap() == "machine";
        assert_eq!(
            output.status.code(),
            Some(if help { 0 } else { 2 }),
            "{:?}",
            output.stderr
        );
        assert!(!capture.exists());
        return;
    }
    assert_eq!(output.status.code(), Some(42), "{:?}", output.stderr);
    let args = split_args(&capture);
    assert_eq!(args[0], "-c");
    assert_eq!(args[1], shell_trampoline());
    assert_eq!(
        PathBuf::from(&args[2]).canonicalize().unwrap(),
        repo_root().join("nmd")
    );
    assert_eq!(
        &args[3..],
        ["macos", "takeover", "--inputs", "fixture.json"]
    );
    #[cfg(target_os = "linux")]
    {
        let comm = fs::read_to_string(&parent).unwrap();
        assert_ne!(comm.trim(), "nmd", "delegation must replace the process");
    }
}

#[cfg(unix)]
#[test]
fn capabilities_help_obeys_host_policy() {
    let temp = Temp::new("extra");
    write_fake_python(temp.path());
    let capture = temp.path().join("argv");
    let mut command = Command::new(bin());
    command
        .args(["machine", "capabilities", "--help"])
        .env("PATH", temp.path())
        .env("NMD_TEST_CAPTURE", &capture);
    let output = output_retrying_text_busy(&mut command);
    if cfg!(any(target_os = "linux", target_os = "macos")) {
        let help = command.get_args().next().unwrap() == "machine";
        assert_eq!(
            output.status.code(),
            Some(if help { 0 } else { 2 }),
            "{:?}",
            output.stderr
        );
        assert!(!capture.exists());
        return;
    }
    assert_eq!(output.status.code(), Some(42), "{:?}", output.stderr);
    let args = split_args(&capture);
    assert_eq!(&args[3..], ["machine", "capabilities", "--help"]);
}

#[cfg(target_os = "macos")]
#[test]
fn daemon_config_edits_without_python_are_private_and_do_not_start_services() {
    use std::os::unix::fs::PermissionsExt;
    let temp = Temp::new("daemon-init");
    let root = temp.path().canonicalize().unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let input = root.join("inputs.json");
    std::fs::write(&input, r#"{"server":"100.64.1.5","port":1080}"#).unwrap();
    std::fs::set_permissions(&input, std::fs::Permissions::from_mode(0o600)).unwrap();
    let run = |args: &[&str], code| {
        let output = Command::new(bin())
            .args(["macos", "daemon"])
            .args(args)
            .env("HOME", &root)
            .env("XDG_CONFIG_HOME", &root)
            .env("PATH", &root)
            .output()
            .unwrap();
        let text = String::from_utf8(if code == 0 {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap();
        assert_eq!(output.status.code(), Some(code), "{text}");
        assert!(!text.contains("100.64.1.5"));
        if code == 0 {
            assert!(
                text.contains("\"takeover_started\": false")
                    && text.contains("\"loaded_daemon\": false")
            );
        }
        text
    };
    let init = ["init", "--inputs", input.to_str().unwrap()];
    assert!(run(&init, 0).contains("\"on_boot\": false"));
    let config = root.join("nmd/daemon.json");
    assert_eq!(
        std::fs::metadata(&config).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(run(&["on-boot", "on"], 0).contains("\"changed\": true"));
    assert!(run(&init, 1).contains("daemon_config_exists"));
    assert!(run(&["on-boot", "status"], 0).contains("\"on_boot\": true"));
    assert!(run(&["on-boot", "on"], 0).contains("\"changed\": false"));
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(run(&["on-boot", "off"], 1).contains("config_group_or_world_writable"));
    assert!(std::fs::read_to_string(config)
        .unwrap()
        .contains("\"on_boot\": true"));
}

#[cfg(target_os = "macos")]
#[test]
fn macos_preparation_rejects_invalid_inputs_without_an_interpreter_or_side_effects() {
    use std::os::unix::fs::PermissionsExt;
    let home = Temp::new("prepare");
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o700)).unwrap();
    for (args, expected, reason) in [
        (&["onboard"][..], 1, "not_a_terminal"),
        (
            &["onboard", "--server", "100.64.1.1", "--port", "22"],
            1,
            "ssh_port_not_allowed",
        ),
        (
            &["onboard", "--server", "203.0.113.20", "--port", "1080"],
            1,
            "placeholder_inputs",
        ),
        (&["macos", "geodata", "ensure"], 1, "daemon_config_missing"),
        (
            &[
                "macos",
                "daemon",
                "takeover-start",
                "--rollback-after",
                "59s",
            ],
            1,
            "invalid_rollback_after",
        ),
        (&["macos", "daemon", "restart", "extra"], 2, "usage:"),
        (
            &["macos", "daemon", "rearm-on-boot", "--force"],
            2,
            "usage:",
        ),
        (
            &["macos", "daemon", "rearm-on-boot"],
            1,
            "daemon_invalid_receipt",
        ),
        (
            &["macos", "daemon", "rearm-on-boot", "--cancel"],
            1,
            "daemon_invalid_receipt",
        ),
        (
            &["macos", "daemon", "rearm-on-boot", "--after-manual-stop"],
            1,
            "daemon_invalid_receipt",
        ),
        (
            &[
                "macos",
                "daemon",
                "rearm-on-boot",
                "--after-manual-stop",
                "--cancel",
            ],
            2,
            "usage:",
        ),
        (&["macos", "daemon", "stop", "--force"], 2, "usage:"),
        (&["macos", "daemon", "install", "--force"], 2, "usage:"),
        (&["macos", "daemon", "uninstall", "--force"], 2, "usage:"),
        (&["macos", "preflight", "--json", "--summary"], 2, "usage:"),
    ] {
        let output = Command::new(bin())
            .args(args)
            .env("HOME", home.path())
            .env("PATH", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(expected), "{args:?}");
        let response = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
        assert!(response.contains(reason), "{response}");
        assert_eq!(home.path().read_dir().unwrap().count(), 0);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_preparation_without_python_reuses_aliases_and_preserves_disabled_dns() {
    use std::os::unix::fs::PermissionsExt;
    let home = Temp::new("disabled");
    let home = home.path();
    fs::set_permissions(home, fs::Permissions::from_mode(0o700)).unwrap();
    let cfg = home.join("nmd/daemon.json");
    let geo = home.join(".config/mihomo");
    fs::create_dir_all(&geo).unwrap();
    let input = home.join("inputs.json");
    fs::write(&input, r#"{"server":"100.64.4.7","port":1080}"#).unwrap();
    let call = |args: &[&str]| {
        let output = Command::new(bin())
            .args(args)
            .env("HOME", home)
            .env("PATH", home)
            .env("XDG_CONFIG_HOME", home)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    call(&[
        "macos",
        "daemon",
        "init",
        "--inputs",
        input.to_str().unwrap(),
    ]);
    let mut config: serde_json::Value = serde_json::from_slice(&fs::read(&cfg).unwrap()).unwrap();
    let mut custom: serde_json::Value = serde_json::from_str(include_str!(
        "../../../examples/macos-mihomo-coexist.experiment.json"
    ))
    .unwrap();
    custom["dns_mode"]["selected"] = "disabled".into();
    custom["dns_mode"]["system_dns"] = serde_json::Value::Null;
    config["takeover"]["profile"] = custom;
    fs::write(&cfg, serde_json::to_vec(&config).unwrap()).unwrap();
    fs::write(geo.join("GeoSite.dat"), [10; 64]).unwrap();
    let mut mmdb = vec![0; 128];
    mmdb.extend_from_slice(b"\xab\xcd\xefMaxMind.com");
    fs::write(geo.join("Country.mmdb"), mmdb).unwrap();
    let result = call(&["macos", "geodata", "ensure"]);
    assert_eq!(
        result["present"],
        serde_json::json!(["geosite.dat", "geoip.metadb"])
    );
    assert_eq!(result["downloaded"], serde_json::json!([]));
    assert_eq!(result["preflight_geodata"], "pass");
    let loaded: serde_json::Value = serde_json::from_slice(&fs::read(cfg).unwrap()).unwrap();
    assert_eq!(loaded, config);
}
#[cfg(target_os = "macos")]
#[test]
fn macos_rejects_unsafe_or_invalid_operations_without_delegating() {
    let temp = Temp::new("native-gate");
    write_fake_python(temp.path());
    let capture = temp.path().join("argv");
    for (args, expected, reason) in [
        (&["macos"][..], 0, "nmd macos 子命令"),
        (&["macos", "daemon", "--help"], 0, "takeover-start"),
        (
            &["macos", "daemon", "--help"],
            0,
            "rearm-on-boot [--cancel]",
        ),
        (&["macos", "status"], 2, "nmd macos daemon status"),
        (&["macos", "takeover-typo"], 2, "nmd macos 子命令"),
        (&["macos", "takeover", "--help"], 0, "two-minute acceptance"),
        (
            &["macos", "accept", "--inputs", "unused"],
            2,
            "state_dir_required",
        ),
        (&["macos", "takeover", "--inputs"], 2, "invalid_arguments"),
        (
            &[
                "macos",
                "takeover",
                "--inputs",
                "unused",
                "--minutes",
                "481",
            ],
            2,
            "invalid_minutes",
        ),
        (
            &["macos", "rollback-watch", "--pin", "unused"],
            2,
            "invalid_arguments",
        ),
        (
            &["macos", "rollback-sentinel", "--pin", "unused"],
            2,
            "invalid_arguments",
        ),
        (&["daemon"], 1, "没有顶层 daemon"),
        (&["restart"], 1, "stop 失败不 start"),
        (&["monitor", "install"], 1, "仅支持 Linux"),
        (&["gui", "--port", "oops"], 2, "invalid int value"),
        (&["update", "--bad"], 2, "usage: nmd update"),
        (&["bootstrap", "--manager-only"], 1, "build-nmd.sh"),
        (&["update", "--home", "/unavailable"], 1, "build-nmd.sh"),
    ] {
        let out = Command::new(bin())
            .args(args)
            .env("HOME", temp.path())
            .env("PATH", temp.path())
            .env("NMD_TEST_CAPTURE", &capture)
            .output()
            .unwrap();
        assert!(!capture.exists(), "{args:?} invoked an interpreter");
        let text = String::from_utf8_lossy(if expected == 0 {
            &out.stdout
        } else {
            &out.stderr
        });
        assert_eq!(out.status.code(), Some(expected), "{args:?} {text}");
        assert!(text.contains(reason), "{args:?} {text}");
    }
}
