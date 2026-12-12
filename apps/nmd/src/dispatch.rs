//! Decide which commands this binary answers, and exec Python for the rest.
//!
//! Only exact `machine capabilities` is native. `macos takeover`, `rollback`,
//! `accept`, `daemon`, `apply`, `gui`, and `monitor run` stay on Python.
//! Root never takes the native branch.

use crate::capabilities::{capabilities_json, host_platform};
use crate::checkout::find_checkout;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

/// The `python3 -c` program historically in the `nmd` shell wrapper.
/// It realpaths the wrapper and re-execs `sys.executable`, so a trusted
/// interpreter symlink is the process image `manager.py` sees.
pub const PYTHON_TRAMPOLINE: &str = r#"import os, sys
script = os.path.join(os.path.dirname(os.path.realpath(sys.argv[1])), "scripts", "manager.py")
os.execv(sys.executable, [sys.executable, script, *sys.argv[2:]])"#;

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Capabilities,
    Delegate,
}

pub fn current_euid() -> Option<u32> {
    #[cfg(unix)]
    {
        extern "C" {
            fn geteuid() -> u32;
        }
        // SAFETY: geteuid(2) only reads the calling process's effective uid.
        Some(unsafe { geteuid() })
    }
    #[cfg(not(unix))]
    {
        None
    }
}

pub fn route(args: &[OsString], euid: Option<u32>) -> Route {
    if euid == Some(0) {
        return Route::Delegate;
    }
    if args.len() == 2 && args[0] == "machine" && args[1] == "capabilities" {
        return Route::Capabilities;
    }
    Route::Delegate
}

pub fn execute(args: &[OsString]) -> i32 {
    match route(args, current_euid()) {
        Route::Capabilities => write_capabilities(),
        Route::Delegate => delegate(args),
    }
}

fn write_capabilities() -> i32 {
    // Unix `print` leaves `\n` as LF. Windows text-mode `print`, which is what
    // `nmd.ps1` runs today, translates each `\n` to CRLF. Match that.
    let text = capabilities_json(host_platform());
    #[cfg(windows)]
    let text = text.replace('\n', "\r\n");
    match io::stdout().write_all(text.as_bytes()) {
        Ok(()) => 0,
        Err(_) => 1,
    }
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

#[cfg(not(unix))]
fn exec_python(entry: &Path, args: &[OsString]) -> i32 {
    match python_command(entry, args).status() {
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
    fn only_exact_capabilities_is_native() {
        assert_eq!(
            route(&owned(&["machine", "capabilities"]), Some(1000)),
            Route::Capabilities
        );
        assert_eq!(
            route(&owned(&["machine", "capabilities"]), None),
            Route::Capabilities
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
            &["monitor", "run"],
            &["gui", "--port", "8765"],
            &["machine", "status"],
            &["machine", "capabilities", "--state-dir", "/tmp"],
            &["machine", "capabilities", "--help"],
            &["version"],
            &["help"],
            &[],
        ];
        for argv in delegated {
            assert_eq!(route(&owned(argv), Some(1000)), Route::Delegate, "{argv:?}");
        }
        assert_eq!(
            route(&owned(&["machine", "capabilities"]), Some(0)),
            Route::Delegate
        );
    }

    #[test]
    fn trampoline_matches_the_shell_wrapper() {
        let script = include_str!("../../../nmd");
        let extracted = shell_trampoline(script).expect("wrapper contains the trampoline");
        // Git on Windows may check the LF file out as CRLF. The embedded
        // trampoline stays LF, which is the Unix file and what Python execs.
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
