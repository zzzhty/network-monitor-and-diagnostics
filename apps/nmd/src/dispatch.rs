//! Decide which commands this binary answers, and exec Python for the rest.
//!
//! Native commands are exact argv only: `machine capabilities`, `version`,
//! `help` / `--help` / `-h` / no args, `monitor status`, `monitor status --dry-run`,
//! `monitor config-check --config FILE`, `machine status`, and well-formed
//! `monitor run` / `gui`. Root, writes, install, apply, and macos daemon stay
//! on Python. `monitor run` and `gui` defer back here when argparse would.

use crate::capabilities::{capabilities_json, host_platform};
use crate::checkout::{canonical, find_checkout};
use crate::output::{current_euid, error_line, write_stdout};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The `python3 -c` program historically in the `nmd` shell wrapper.
/// It realpaths the wrapper and re-execs `sys.executable`, so a trusted
/// interpreter symlink is the process image `manager.py` sees.
#[cfg_attr(all(not(unix), not(test)), allow(dead_code))]
pub const PYTHON_TRAMPOLINE: &str = r#"import os, sys
script = os.path.join(os.path.dirname(os.path.realpath(sys.argv[1])), "scripts", "manager.py")
os.execv(sys.executable, [sys.executable, script, *sys.argv[2:]])"#;

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Capabilities,
    Version,
    Help,
    MonitorStatus,
    MonitorDryRun,
    ConfigCheck(PathBuf),
    MachineStatus,
    Service,
    Delegate,
}

pub fn route(args: &[OsString], euid: Option<u32>) -> Route {
    if euid == Some(0) {
        return Route::Delegate;
    }
    if args.len() == 2 && args[0] == "machine" && args[1] == "capabilities" {
        return Route::Capabilities;
    }
    if args.len() == 1 && args[0] == "version" {
        return Route::Version;
    }
    if args.is_empty() || (args.len() == 1 && matches_any(&args[0], &["help", "--help", "-h"])) {
        return Route::Help;
    }
    if args.len() == 2 && args[0] == "monitor" && args[1] == "status" {
        return Route::MonitorStatus;
    }
    if args.len() == 3 && args[0] == "monitor" && args[1] == "status" && args[2] == "--dry-run" {
        return Route::MonitorDryRun;
    }
    if args.len() == 2 && args[0] == "machine" && args[1] == "status" {
        return Route::MachineStatus;
    }
    if let Some(path) = config_path(args) {
        return Route::ConfigCheck(path);
    }
    if args.first().is_some_and(|arg| arg == "gui")
        || (args.len() >= 2 && args[0] == "monitor" && args[1] == "run")
    {
        return Route::Service;
    }
    Route::Delegate
}

fn matches_any(value: &OsStr, expected: &[&str]) -> bool {
    expected.iter().any(|item| value == *item)
}

fn config_path(args: &[OsString]) -> Option<PathBuf> {
    if args.len() != 4 && args.len() != 3 {
        return None;
    }
    if args.first()? != "monitor" || args.get(1)? != "config-check" {
        return None;
    }
    if args.len() == 4 && args.get(2)? == "--config" {
        return bare_config_path(args.get(3)?);
    }
    let flag = args.get(2)?;
    let text = flag.to_str()?;
    let path = text.strip_prefix("--config=")?;
    bare_config_path(OsStr::new(path))
}

fn bare_config_path(path: &OsStr) -> Option<PathBuf> {
    let bytes = path.as_encoded_bytes();
    if bytes.is_empty() || bytes[0] == b'-' {
        return None;
    }
    Some(PathBuf::from(path))
}

pub fn execute(args: &[OsString]) -> i32 {
    match route(args, current_euid()) {
        Route::Capabilities => write_stdout(&capabilities_json(host_platform())),
        Route::Version => with_checkout(crate::managed::version_at),
        Route::Help => with_checkout(crate::helptext::help_at),
        Route::MonitorStatus => with_checkout(crate::diagnostics::status),
        Route::MachineStatus => with_checkout(crate::diagnostics::status),
        Route::MonitorDryRun => crate::snapshot::dry_run(),
        Route::ConfigCheck(path) => {
            with_checkout(|root| crate::diagnostics::config_check(root, &path))
        }
        Route::Service => service_or_delegate(args),
        Route::Delegate => delegate(args),
    }
}

fn service_or_delegate(args: &[OsString]) -> i32 {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return error_line("无法定位 nmd 二进制，不能把命令交给 Python。"),
    };
    let Some(checkout) = find_checkout(&executable) else {
        return error_line("找不到这份检出，不能把命令交给 Python。");
    };
    match crate::service::run(&canonical(&checkout), args) {
        crate::service::ServiceResult::Exit(code) => code,
        crate::service::ServiceResult::Defer => delegate(args),
    }
}

fn with_checkout(body: impl FnOnce(&Path) -> i32) -> i32 {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return error_line("无法定位 nmd 二进制，不能把命令交给 Python。"),
    };
    let Some(checkout) = find_checkout(&executable) else {
        return error_line("找不到这份检出，不能把命令交给 Python。");
    };
    body(&canonical(&checkout))
}

fn delegate(args: &[OsString]) -> i32 {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => {
            eprintln!("ERROR: 无法定位 nmd 二进制，不能把命令交给 Python。");
            return 1;
        }
    };
    let Some(checkout) = find_checkout(&executable) else {
        eprintln!("ERROR: 找不到这份检出，不能把命令交给 Python。");
        return 1;
    };
    exec_python(&checkout.join("nmd"), args)
}

#[cfg(unix)]
fn python_command(entry: &Path, args: &[OsString]) -> Command {
    let mut command = Command::new("python3");
    command.arg("-c").arg(PYTHON_TRAMPOLINE).arg(entry);
    command.args(args);
    command
}

fn python_launch_error(error: &io::Error) -> i32 {
    eprintln!("ERROR: 无法执行 python3 ({error})。");
    if error.kind() == io::ErrorKind::NotFound {
        127
    } else {
        1
    }
}

#[cfg(unix)]
fn exec_python(entry: &Path, args: &[OsString]) -> i32 {
    use std::os::unix::process::CommandExt;
    let error = python_command(entry, args).exec();
    python_launch_error(&error)
}

#[cfg(windows)]
fn exec_python(entry: &Path, args: &[OsString]) -> i32 {
    // os.execv in the shared trampoline starts manager.py and then exits 0
    // on Windows, so waiting on that python3 drops the manager's status.
    // Run the script directly and return its code. Unix still execs the
    // trampoline, and the trampoline text stays identical to the shell.
    let Some(root) = entry.parent() else {
        eprintln!("ERROR: 找不到这份检出，不能把命令交给 Python。");
        return 1;
    };
    let mut command = Command::new("python3");
    command.arg(root.join("scripts").join("manager.py"));
    command.args(args);
    match command.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => python_launch_error(&error),
    }
}

#[cfg(test)]
fn shell_trampoline(script: &str) -> Option<&str> {
    let marker = "python3 -c '";
    let start = script.find(marker)? + marker.len();
    let rest = script.get(start..)?;
    let end = rest.find("' \"$entry\"")?;
    rest.get(..end)
}

#[cfg(test)]
mod tests {
    use super::{route, shell_trampoline, Route, PYTHON_TRAMPOLINE};
    use std::ffi::OsString;

    fn owned(values: &[&str]) -> Vec<OsString> {
        values.iter().copied().map(OsString::from).collect()
    }

    #[test]
    fn exact_readonly_commands_are_native() {
        assert_eq!(
            route(&owned(&["machine", "capabilities"]), Some(1000)),
            Route::Capabilities
        );
        assert_eq!(
            route(&owned(&["machine", "capabilities"]), None),
            Route::Capabilities
        );
        assert_eq!(route(&owned(&["version"]), Some(1000)), Route::Version);
        assert_eq!(route(&owned(&[]), Some(1000)), Route::Help);
        assert_eq!(route(&owned(&["help"]), Some(1000)), Route::Help);
        assert_eq!(route(&owned(&["--help"]), Some(1000)), Route::Help);
        assert_eq!(route(&owned(&["-h"]), Some(1000)), Route::Help);
        assert_eq!(
            route(&owned(&["monitor", "status"]), Some(1000)),
            Route::MonitorStatus
        );
        assert_eq!(
            route(&owned(&["monitor", "status", "--dry-run"]), Some(1000)),
            Route::MonitorDryRun
        );
        assert_eq!(
            route(&owned(&["machine", "status"]), Some(1000)),
            Route::MachineStatus
        );
        assert_eq!(
            route(
                &owned(&[
                    "monitor",
                    "config-check",
                    "--config",
                    "examples/monitor-local.json"
                ]),
                Some(1000)
            ),
            Route::ConfigCheck(std::path::PathBuf::from("examples/monitor-local.json"))
        );
        assert_eq!(
            route(
                &owned(&[
                    "monitor",
                    "config-check",
                    "--config=examples/monitor-local.json"
                ]),
                Some(1000)
            ),
            Route::ConfigCheck(std::path::PathBuf::from("examples/monitor-local.json"))
        );
        assert_eq!(
            route(&owned(&["monitor", "run"]), Some(1000)),
            Route::Service
        );
        assert_eq!(
            route(&owned(&["gui", "--port", "8765"]), Some(1000)),
            Route::Service
        );
        assert_eq!(
            route(&owned(&["gui", "--dry-run"]), Some(1000)),
            Route::Service
        );
    }

    #[test]
    fn root_and_every_other_command_delegate() {
        let delegated: &[&[&str]] = &[
            &["macos", "takeover"],
            &["macos", "rollback"],
            &["macos", "accept"],
            &["macos", "daemon", "start"],
            &["macos", "daemon", "install"],
            &["apply"],
            &["refresh"],
            &["start"],
            &["machine", "status", "--state-dir", "/tmp/nmd-state"],
            &["machine", "status", "--help"],
            &["machine", "status", "--dry-run"],
            &["machine", "capabilities", "--state-dir", "/tmp"],
            &["machine", "capabilities", "--help"],
            &["version", "--help"],
            &["version", "extra"],
            &["help", "extra"],
            &["--help", "version"],
            &["monitor", "status", "--state-dir", "/tmp/nmd-state"],
            &["monitor", "status", "--help"],
            &["monitor", "status", "--dry-run", "--help"],
            &["monitor", "status", "--bogus"],
            &["monitor", "config-check"],
            &["monitor", "config-check", "--config"],
            &["monitor", "config-check", "--config", "--help"],
            &["monitor", "config-check", "--config="],
            &["install"],
            &["bootstrap"],
        ];
        for argv in delegated {
            assert_eq!(route(&owned(argv), Some(1000)), Route::Delegate, "{argv:?}");
        }
        for argv in [
            &["version"][..],
            &["help"],
            &["monitor", "status"],
            &["monitor", "run"],
            &["gui", "--port", "8765"],
            &["gui", "--dry-run"],
            &["machine", "capabilities"],
            &[],
        ] {
            assert_eq!(route(&owned(argv), Some(0)), Route::Delegate, "{argv:?}");
        }
    }

    #[test]
    fn trampoline_matches_the_shell_wrapper() {
        let script = include_str!("../../../nmd");
        let extracted = shell_trampoline(script).expect("wrapper contains the trampoline");
        #[cfg(windows)]
        let extracted = extracted.replace("\r\n", "\n");
        assert_eq!(extracted, PYTHON_TRAMPOLINE);
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_argument_is_not_capabilities() {
        use std::os::unix::ffi::OsStringExt;
        let args = vec![OsString::from("machine"), OsString::from_vec(vec![0xff])];
        assert_eq!(route(&args, Some(1000)), Route::Delegate);
    }

    #[test]
    fn shell_trampoline_rejects_a_wrapper_without_the_marker() {
        assert_eq!(shell_trampoline("echo hi\n"), None);
    }
}
