//! Phase 2 read-only commands against the Python manager.
//!
//! Exact argv matches Python's stdout, stderr, and exit code. Commands whose
//! JSON includes `time.time()` are compared by shape. Linux handles errors natively.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "nmd-ro-{name}-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let mut dir = fs::DirBuilder::new();
        dir.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        dir.create(&path).unwrap();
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

struct Ran {
    code: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn ran(output: Output) -> Ran {
    Ran {
        code: output.status.code().unwrap_or(1),
        stdout: output.stdout,
        stderr: output.stderr,
    }
}

fn run_bin(args: &[&str], extra: &[(&str, &Path)]) -> Ran {
    let mut command = Command::new(bin());
    command.args(args).current_dir(repo_root());
    python_utf8(&mut command);
    for (key, value) in extra {
        command.env(key, value);
    }
    ran(command.output().unwrap())
}

fn run_py(args: &[&str], extra: &[(&str, &Path)]) -> Ran {
    let mut command = python();
    command
        .arg(repo_root().join("scripts/manager.py"))
        .args(args)
        .current_dir(repo_root());
    python_utf8(&mut command);
    for (key, value) in extra {
        command.env(key, value);
    }
    ran(command.output().unwrap())
}

fn python_utf8(command: &mut Command) {
    // A Windows pipe uses the ANSI code page and backslash-replaces Chinese.
    // The golden files and the native writer are UTF-8. Force that mode for
    // the comparison, and let a delegated child inherit it.
    #[cfg(windows)]
    command
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8");
    #[cfg(not(windows))]
    let _ = command;
}

fn assert_same(args: &[&str]) {
    let rust = run_bin(args, &[]);
    let py = run_py(args, &[]);
    assert_eq!(
        rust.code,
        py.code,
        "{args:?}\nrust {}\npy {}",
        lossy(&rust.stderr),
        lossy(&py.stderr)
    );
    assert_eq!(rust.stdout, py.stdout, "{args:?}");
    assert_eq!(rust.stderr, py.stderr, "{args:?}");
}

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn lf(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .copied()
        .filter(|byte| *byte != b'\r')
        .collect()
}

fn platform() -> &'static str {
    match std::env::consts::OS {
        "linux" => "linux",
        "macos" => "macos",
        "windows" => "windows",
        _ => "unsupported",
    }
}

fn golden(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/golden")
        .join(platform())
        .join(name);
    lf(&fs::read(path).unwrap())
}

#[test]
fn version_help_and_config_check_match_python_and_the_golden_files() {
    let root = repo_root();
    let before = fs::read(root.join(".git/config")).unwrap();
    assert_same(&["version"]);
    assert_same(&["help"]);
    assert_same(&[]);
    assert_same(&["--help"]);
    assert_same(&["-h"]);
    let config = root.join("examples/monitor-local.json");
    assert_same(&[
        "monitor",
        "config-check",
        "--config",
        config.to_str().unwrap(),
    ]);
    let home = root.join("examples/monitor-home.json");
    let flag = format!("--config={}", home.display());
    assert_same(&["monitor", "config-check", &flag]);
    assert_same(&[
        "monitor",
        "config-check",
        "--config",
        "/tmp/nmd-no-such-config.json",
    ]);
    let dir = Temp::new("cfgdir");
    assert_same(&[
        "monitor",
        "config-check",
        "--config",
        dir.path().to_str().unwrap(),
    ]);
    let bad = dir.path().join("bad.json");
    fs::write(&bad, b"{").unwrap();
    assert_same(&["monitor", "config-check", "--config", bad.to_str().unwrap()]);
    let dup = dir.path().join("dup.json");
    fs::write(&dup, br#"{"a":1,"a":2}"#).unwrap();
    assert_same(&["monitor", "config-check", "--config", dup.to_str().unwrap()]);
    assert_eq!(fs::read(root.join(".git/config")).unwrap(), before);
    assert!(!lossy(&before).contains("pendingApply"));

    let version = run_bin(&["version"], &[]);
    let help = run_bin(&["help"], &[]);
    if platform() == "macos" || platform() == "unsupported" {
        assert_eq!(version.code, 0);
        assert!(version.stderr.is_empty(), "{}", lossy(&version.stderr));
        let head = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        assert!(head.status.success());
        assert_eq!(lf(&version.stdout), lf(&head.stdout));
    } else {
        assert_eq!(version.code, 1);
        assert!(version.stdout.is_empty());
        assert_eq!(lf(&version.stderr), golden("version.stderr"));
        assert!(!lossy(&version.stderr).contains("fatal:"));
    }
    assert_eq!(help.code, 0);
    assert!(help.stderr.is_empty(), "{}", lossy(&help.stderr));
    assert_eq!(lf(&help.stdout), golden("help.stdout"));
    let local = run_bin(
        &[
            "monitor",
            "config-check",
            "--config",
            config.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(lf(&local.stdout), golden("monitor-config-check.json"));
    let home_out = run_bin(
        &[
            "monitor",
            "config-check",
            "--config",
            home.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(
        lf(&home_out.stdout),
        golden("monitor-config-check-home.json")
    );
}

#[test]
fn status_and_dry_run_match_python_shape() {
    let state = Temp::new("xdg");
    let xdg = state.path();
    let rust_status = run_bin(&["monitor", "status"], &[("XDG_STATE_HOME", xdg)]);
    let py_status = run_py(&["monitor", "status"], &[("XDG_STATE_HOME", xdg)]);
    assert_eq!(rust_status.code, 0, "{}", lossy(&rust_status.stderr));
    assert_eq!(py_status.code, 0, "{}", lossy(&py_status.stderr));
    assert!(rust_status.stderr.is_empty());
    assert!(py_status.stderr.is_empty());
    assert_nodata(&rust_status.stdout);
    assert_nodata(&py_status.stdout);
    let machine = run_bin(&["machine", "status"], &[("XDG_STATE_HOME", xdg)]);
    assert_eq!(machine.code, 0, "{}", lossy(&machine.stderr));
    assert_nodata(&machine.stdout);

    let rust_dry = run_bin(&["monitor", "status", "--dry-run"], &[]);
    let py_dry = run_py(&["monitor", "status", "--dry-run"], &[]);
    assert_eq!(rust_dry.code, 0, "{}", lossy(&rust_dry.stderr));
    assert_eq!(py_dry.code, 0, "{}", lossy(&py_dry.stderr));
    assert!(rust_dry.stderr.is_empty());
    assert!(py_dry.stderr.is_empty());
    assert_demo(&rust_dry.stdout);
    assert_demo(&py_dry.stdout);
}

fn assert_nodata(stdout: &[u8]) {
    let text = String::from_utf8(lf(stdout)).unwrap();
    assert!(
        text.starts_with("{\n  \"schema_version\": 1,\n  \"generated_at\": "),
        "{text}"
    );
    assert!(text.contains("\"state\": \"no_data\""));
    assert!(text.contains("\"last_sample_at\": null"));
    assert!(text.contains("\"samples\": []"));
    assert!(text.contains("\"incidents\": []"));
    assert!(text.contains("\"gaps\": []"));
    assert!(text.contains("\"auto_events\": []"));
    assert!(text.ends_with("}\n"));
}

fn assert_demo(stdout: &[u8]) {
    let text = String::from_utf8(lf(stdout)).unwrap();
    assert!(text.contains("\"data_origin\": \"demo\""), "{text}");
    assert!(text.contains("\"state\": \"fresh\""));
    assert_eq!(text.matches("\"sample_id\":").count(), 4);
    assert!(text.contains("\"probe\": \"demo-http\""));
    assert!(text.contains("synthetic_timeout"));
    assert!(text.contains("\"gaps\": []"));
    assert!(text.contains("\"auto_events\": []"));
    let script = r#"
import json, sys
obj = json.loads(sys.stdin.read())
last = obj["collector"]["last_sample_at"]
observed = [sample["observed_at"] for sample in obj["samples"]]
assert abs(observed[0] - last) < 1e-6
assert abs(observed[1] - last) < 1e-6
assert abs(observed[2] - (last - 30)) < 1e-4
assert abs(observed[3] - (last - 60)) < 1e-4
assert obj["incidents"][0]["first_failure"] == observed[3]
assert obj["incidents"][0]["confirmed_at"] == last
assert obj["generated_at"] + 5 >= last
"#;
    let mut child = python()
        .arg("-c")
        .arg(script)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child.stdin.take().unwrap().write_all(stdout).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn retired_exit_node_commands_are_unknown_before_manager_access() {
    let empty = Temp::new("empty-path");
    for command in ["cutover", "rollback", "adopt"] {
        for args in [vec![command], vec![command, "--help"]] {
            let output = run_bin(&args, &[("PATH", empty.path())]);
            assert_eq!(output.code, 2, "{args:?} {}", lossy(&output.stderr));
            assert!(output.stdout.is_empty());
            assert!(lossy(&output.stderr).contains("未知命令"));
        }
    }
}

#[test]
fn extra_arguments_keep_pythons_exit_code() {
    assert_same(&["version", "extra"]);
    assert_same(&["version", "--help"]);
    assert_same(&["help", "extra"]);
    assert_same(&["--help", "version"]);
    assert_same(&["monitor", "status", "--bogus"]);
    assert_same(&["monitor", "status", "--help"]);
    assert_same(&["monitor", "status", "--dry-run", "--help"]);
    assert_same(&["monitor", "config-check"]);
    assert_same(&["monitor", "config-check", "--config", "--help"]);
    assert_same(&["machine", "status", "--help"]);
    assert_same(&["machine", "capabilities", "--help"]);
    assert_same(&["apply"]);
    let state = Temp::new("delegated-state");
    let missing = state.path().join("missing");
    let rust = run_bin(
        &[
            "monitor",
            "status",
            "--state-dir",
            missing.to_str().unwrap(),
        ],
        &[],
    );
    let py = run_py(
        &[
            "monitor",
            "status",
            "--state-dir",
            missing.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(rust.code, py.code);
    assert_eq!(
        rust.code,
        0,
        "{}\n{}",
        lossy(&rust.stderr),
        lossy(&py.stderr)
    );
    assert_nodata(&rust.stdout);
    assert_nodata(&py.stdout);
}

#[cfg(unix)]
#[test]
fn native_commands_do_not_invoke_python() {
    use std::os::unix::fs::PermissionsExt;
    let temp = Temp::new("fake-python");
    let python = temp.path().join("python3");
    let capture = temp.path().join("called");
    fs::write(
        &python,
        "#!/bin/sh\necho called > \"$NMD_TEST_CAPTURE\"\nexit 42\n",
    )
    .unwrap();
    let mut mode = fs::metadata(&python).unwrap().permissions();
    mode.set_mode(0o755);
    fs::set_permissions(&python, mode).unwrap();
    let path = format!("{}:/usr/bin:/bin", temp.path().display());
    let config = repo_root().join("examples/monitor-local.json");
    let version_code = if cfg!(target_os = "linux") { 1 } else { 0 };
    let native: &[(&[&str], i32)] = &[
        (&["version"], version_code),
        (&["help"], 0),
        (&["monitor", "status", "--dry-run"], 0),
        (
            &[
                "monitor",
                "config-check",
                "--config",
                config.to_str().unwrap(),
            ],
            0,
        ),
        (&["machine", "capabilities"], 0),
    ];
    for (args, code) in native {
        let _ = fs::remove_file(&capture);
        let output = Command::new(bin())
            .args(*args)
            .current_dir(repo_root())
            .env("PATH", &path)
            .env("NMD_TEST_CAPTURE", &capture)
            .env("XDG_STATE_HOME", temp.path())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(*code),
            "{args:?} {}",
            lossy(&output.stderr)
        );
        assert!(!capture.exists(), "{args:?} invoked python");
    }
    let output = Command::new(bin())
        .args(["version", "extra"])
        .current_dir(repo_root())
        .env("PATH", &path)
        .env("NMD_TEST_CAPTURE", &capture)
        .output()
        .unwrap();
    if cfg!(any(target_os = "linux", target_os = "macos")) {
        assert_eq!(output.status.code(), Some(1));
        assert!(!capture.exists());
        return;
    }
    assert_eq!(output.status.code(), Some(42), "{}", lossy(&output.stderr));
    assert_eq!(fs::read_to_string(&capture).unwrap().trim(), "called");
}

#[test]
fn unmanaged_git_repo_does_not_print_a_revision_on_linux_or_windows() {
    if platform() == "macos" || platform() == "unsupported" {
        return;
    }
    let temp = Temp::new("unmanaged");
    git(temp.path(), &["init", "-q"]);
    let binary = install_binary(temp.path());
    let before = fs::read(temp.path().join(".git/config")).unwrap();
    let output = run_installed_version(&binary);
    assert_eq!(output.status.code(), Some(1), "{}", lossy(&output.stderr));
    assert!(output.stdout.is_empty());
    let stderr = lossy(&output.stderr);
    assert!(
        stderr.contains("install.sh") || stderr.contains("install.ps1"),
        "{stderr}"
    );
    assert!(!stderr.contains("fatal:"), "{stderr}");
    assert_eq!(fs::read(temp.path().join(".git/config")).unwrap(), before);
}

#[test]
fn managed_user_checkout_prints_head_without_writing_config() {
    let temp = Temp::new("managed");
    git(temp.path(), &["init", "-q"]);
    git(
        temp.path(),
        &["config", "user.email", "nmd-test@example.com"],
    );
    git(temp.path(), &["config", "user.name", "nmd-test"]);
    git(
        temp.path(),
        &["commit", "--allow-empty", "-m", "init", "-q"],
    );
    let home = display_checkout(temp.path());
    git(temp.path(), &["config", "nmd.home", &home]);
    git(temp.path(), &["config", "nmd.scope", "user"]);
    let (config_dir, state_dir) = if cfg!(windows) {
        (r"C:\nmd\config", r"C:\nmd\state")
    } else {
        ("/tmp/nmd-phase2-config", "/tmp/nmd-phase2-state")
    };
    git(temp.path(), &["config", "nmd.configDir", config_dir]);
    git(temp.path(), &["config", "nmd.stateDir", state_dir]);
    let binary = install_binary(temp.path());
    let before = fs::read(temp.path().join(".git/config")).unwrap();
    let output = run_installed_version(&binary);
    assert_eq!(output.status.code(), Some(0), "{}", lossy(&output.stderr));
    assert!(output.stderr.is_empty(), "{}", lossy(&output.stderr));
    let head = Command::new("git")
        .arg("-C")
        .arg(temp.path())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert_eq!(lf(&output.stdout), lf(&head.stdout));
    assert_eq!(fs::read(temp.path().join(".git/config")).unwrap(), before);
    assert!(!lossy(&before).contains("pendingApply"));
}

fn run_installed_version(binary: &Path) -> Output {
    let mut command = Command::new(binary);
    command.arg("version");
    // A parallel fork can briefly inherit the write fd for the copied ELF.
    // Retry only a Linux spawn error, never a completed command's result.
    for _ in 0..5 {
        match command.output() {
            Err(error) if cfg!(target_os = "linux") && error.raw_os_error() == Some(26) => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            result => return result.unwrap(),
        }
    }
    command.output().unwrap()
}

#[test]
fn packed_branch_commit_rebuilds_embedded_revision_in_place() {
    let temp = Temp::new("packed-ref");
    let root = temp.path();
    git(root, &["init", "-q"]);
    git(root, &["symbolic-ref", "HEAD", "refs/heads/fixture/packed"]);
    git(
        root,
        &[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-qm",
            "base",
        ],
    );
    git(root, &["pack-refs", "--all", "--prune"]);
    assert!(!root.join(".git/refs/heads/fixture/packed").exists());

    fs::create_dir_all(root.join("src/macos")).unwrap();
    fs::write(
        root.join("src/macos/events.c"),
        include_str!("../src/macos/events.c"),
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"revision_probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[build-dependencies]\ncc = \"1\"\n",
    )
    .unwrap();
    fs::write(root.join("build.rs"), include_str!("../build.rs")).unwrap();
    fs::write(
        root.join("src/main.rs"),
        "fn main() { print!(\"{}\", env!(\"NMD_BUILD_REVISION\")); }",
    )
    .unwrap();
    let build = || {
        let run = Command::new(env!("CARGO"))
            .current_dir(root)
            .args(["build", "--offline", "--quiet", "--target-dir", "target"])
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", lossy(&run.stderr));
        let binary = root
            .join("target/debug")
            .join(format!("revision_probe{}", std::env::consts::EXE_SUFFIX));
        let run = Command::new(binary).output().unwrap();
        assert!(run.status.success(), "{}", lossy(&run.stderr));
        lossy(&run.stdout)
    };
    let before = build();
    git(
        root,
        &[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--allow-empty",
            "-qm",
            "advance",
        ],
    );
    let head = Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(head.status.success());
    assert_ne!(before, lossy(&head.stdout).trim());
    assert_eq!(build(), lossy(&head.stdout).trim());
}

fn install_binary(root: &Path) -> PathBuf {
    fs::create_dir_all(root.join("apps/nmd")).unwrap();
    fs::write(
        root.join("apps/nmd/Cargo.toml"),
        b"# native checkout marker\n",
    )
    .unwrap();
    fs::write(root.join("nmd"), b"#!/bin/sh\nexit 0\n").unwrap();
    fs::write(root.join("local-setup.sh"), b"#!/bin/sh\nexit 0\n").unwrap();
    let src = PathBuf::from(bin());
    let dest = root
        .join("apps/nmd/target/debug")
        .join(src.file_name().unwrap());
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::copy(&src, &dest).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut mode = fs::metadata(&dest).unwrap().permissions();
        mode.set_mode(0o755);
        fs::set_permissions(&dest, mode).unwrap();
    }
    dest
}

fn display_checkout(path: &Path) -> String {
    let path = path.canonicalize().unwrap();
    let text = path.to_string_lossy();
    #[cfg(windows)]
    {
        text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
    }
    #[cfg(not(windows))]
    {
        text.into_owned()
    }
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_AUTHOR_NAME", "nmd-test")
        .env("GIT_AUTHOR_EMAIL", "nmd-test@example.com")
        .env("GIT_COMMITTER_NAME", "nmd-test")
        .env("GIT_COMMITTER_EMAIL", "nmd-test@example.com")
        .status()
        .unwrap();
    assert!(status.success(), "{args:?}");
}
