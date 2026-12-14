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

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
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

#[test]
fn capabilities_stdout_matches_python() {
    let rust = Command::new(bin())
        .args(["machine", "capabilities"])
        .output()
        .unwrap();
    assert_eq!(rust.status.code(), Some(0), "{:?}", rust.stderr);
    assert!(rust.stderr.is_empty(), "{:?}", rust.stderr);

    let program = r#"
import json, sys
sys.path.insert(0, sys.argv[1])
import nmd_platform
print(json.dumps(nmd_platform.capabilities(), ensure_ascii=False, indent=2, allow_nan=False))
"#;
    let py = python()
        .arg("-c")
        .arg(program)
        .arg(repo_root().join("scripts"))
        .output()
        .unwrap();
    assert!(py.status.success(), "{:?}", py.stderr);
    // Unix: both sides are LF. Windows: both sides are CRLF, because this
    // binary matches Python's text-mode print there.
    assert_eq!(rust.stdout, py.stdout);
}

fn non_root() -> bool {
    let output = Command::new("/usr/bin/id").arg("-u").output();
    match output {
        Ok(output) if output.status.success() => output.stdout != b"0\n",
        _ => true,
    }
}

#[test]
fn capabilities_does_not_need_python_on_path() {
    if !non_root() {
        return;
    }
    let temp = Temp::new("empty-path");
    let output = Command::new(bin())
        .args(["machine", "capabilities"])
        .env("PATH", temp.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"component\": \"nmd-observability\""));
    assert!(stdout.contains("\"native_desktop\": false"));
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
        Some(if cfg!(target_os = "linux") { 1 } else { 127 }),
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
    assert_eq!(&args[3..], ["machine", "capabilities", "--help"]);
}
