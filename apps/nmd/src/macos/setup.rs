//! Unprivileged preparation. Only explicit onboarding and geodata commands
//! can fetch release assets. Preflight does not call either command.
pub(super) mod download;
pub(super) mod geodata;
mod onboard;
mod preflight;
use super::{cli, prepare, settings};
use crate::jsonutil::{object_get as get, Json};
use crate::output::{write_stderr, write_stdout};
pub(super) use preflight::foreground_gate;
use std::{ffi::OsString, path::Path, time::Duration};

type Result<T> = std::result::Result<T, &'static str>;
const MIHOMO: [&str; 3] = [
    "/usr/local/bin/mihomo",
    "/opt/homebrew/bin/mihomo",
    "/usr/local/sbin/mihomo",
];
const MIN_VERSION: [u16; 3] = [1, 19, 33];

pub(super) fn handles(args: &[OsString]) -> bool {
    matches!(args,[s,..] if s=="onboard")
        || matches!(args,[a,b,..] if a=="macos" && (b=="geodata" || b=="preflight"))
}
pub(super) fn run(root: &Path, args: &[OsString]) -> i32 {
    let (cmd, tail) = if args[0] == "onboard" {
        ("onboard", &args[1..])
    } else {
        (args[1].to_str().unwrap_or(""), &args[2..])
    };
    let help = match cmd {
        "onboard" => include_str!("../text/onboard_help.txt"),
        "geodata" => include_str!("../text/macos_geodata_help.txt"),
        _ => include_str!("../text/macos_preflight_help.txt"),
    };
    if tail.iter().any(|a| a == "--help" || a == "-h")
        || (cmd != "onboard" && matches!(tail,[one] if one=="help"))
    {
        return write_stdout(help);
    }
    let Some(values) = tail.iter().map(|a| a.to_str()).collect::<Option<Vec<_>>>() else {
        write_stderr(help);
        return 2;
    };
    match cmd {
        "onboard" => onboard::run(root, &values, help),
        "geodata" => geodata::run(root, &values, help),
        _ => preflight::run(root, &values, help),
    }
}
fn emit(body: serde_json::Value, code: i32, stderr: bool) -> i32 {
    let line = format!("{body:#}\n");
    let written = if stderr {
        write_stderr(&line)
    } else {
        write_stdout(&line)
    };
    if written != 0 {
        1
    } else {
        code
    }
}
fn executable(path: &str) -> Result<bool> {
    match std::fs::metadata(path) {
        Ok(m) => Ok(m.is_file() && access(Path::new(path), libc::X_OK)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("stat_failed"),
    }
}
fn access(path: &Path, mode: i32) -> bool {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(path.as_os_str().as_bytes())
        .is_ok_and(|p| unsafe { libc::access(p.as_ptr(), mode) == 0 })
}
fn find(candidates: &[&'static str]) -> Result<Option<&'static str>> {
    let mut found = Ok(None);
    for &path in candidates {
        match executable(path) {
            Ok(true) => return Ok(Some(path)),
            Err(e) => found = Err(e),
            _ => {}
        }
    }
    found
}
fn version(path: &str) -> Result<[u16; 3]> {
    let (code, out) =
        super::bounded_output(&[path.into(), "-v".into()], Duration::from_secs(3), 4096).map_err(
            |e| match e.code.as_str() {
                "timeout" => "timeout",
                "permission_denied" => "permission_denied",
                "output_too_large" => "output_too_large",
                "tool_missing" => "tool_missing",
                "invalid_text" => "invalid_text",
                _ => "command_failed",
            },
        )?;
    if code != 0 {
        return Err("command_failed");
    }
    parse_version(&out).ok_or("unparsed")
}
fn parse_version(out: &str) -> Option<[u16; 3]> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    for (i, c) in out.char_indices() {
        if !c.is_ascii_digit() || out[..i].chars().next_back().is_some_and(word) {
            continue;
        }
        let mut rest = &out[i..];
        let mut parts = [0; 3];
        let mut valid = true;
        for (index, part) in parts.iter_mut().enumerate() {
            if index != 0 {
                let Some(s) = rest.strip_prefix('.') else {
                    valid = false;
                    break;
                };
                rest = s;
            }
            let len = rest.bytes().take_while(u8::is_ascii_digit).count();
            if !(1..=3).contains(&len) {
                valid = false;
                break;
            }
            *part = rest[..len].parse().ok()?;
            rest = &rest[len..];
        }
        if valid && !rest.chars().next().is_some_and(word) {
            return Some(parts);
        }
    }
    None
}

fn config(root: &Path) -> Result<Json> {
    use std::os::unix::fs::MetadataExt;
    let path = cli::config_path(root);
    let meta = path.symlink_metadata().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "daemon_config_missing"
        } else {
            "config_unreadable"
        }
    })?;
    if meta.is_symlink() {
        return Err("symlink");
    }
    if Some(meta.uid()) != crate::output::current_euid() {
        return Err("config_owner_mismatch");
    }
    settings::load(&path)
}

pub(super) fn mutation_gate(root: &Path, action: &str) -> Option<i32> {
    preflight::gate(root, action)
}
