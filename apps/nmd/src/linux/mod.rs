//! Linux-only commands, subcommand help and errors. Never re-dispatch an
//! invalid command to an interpreter or pass it through to a shell.
mod desktop;
mod onboard;
pub(super) mod recovery;

use crate::usage::{help, invalid};
use crate::{
    lifecycle,
    output::{self, Fail},
};
use std::{ffi::OsString, path::Path};

/// Top-level network commands accepted by both dispatch and argument validation.
pub(super) const NETWORK_COMMANDS: &[&str] = &[
    "status",
    "check",
    "verify",
    "logs",
    "diagnostics",
    "start",
    "stop",
    "restart",
    "enable",
    "disable",
    "setup",
    "test-stop",
    "mihomo-update",
    "geo-update",
];

pub(super) fn other(root: &Path, args: &[OsString]) -> i32 {
    let Some(words) = args
        .iter()
        .map(|arg| arg.to_str())
        .collect::<Option<Vec<_>>>()
    else {
        return output::error_line("无效的命令参数。");
    };
    let Some((&cmd, tail)) = words.split_first() else {
        return crate::helptext::help_at(root);
    };
    if current_root() && !admin_binary() && cmd != "onboard" {
        return output::error_line("请使用普通用户运行此命令。");
    }
    if matches!(cmd, "help" | "--help" | "-h") {
        return crate::helptext::help_at(root);
    }
    if matches!(
        words.as_slice(),
        [
            "monitor",
            "config-check" | "run",
            "--config",
            "--help" | "-h"
        ]
    ) {
        return invalid(
            &format!("monitor {}", tail[0]),
            "argument --config: expected one argument",
        );
    }
    if tail.iter().any(|arg| matches!(*arg, "--help" | "-h"))
        || (cmd == "desktop" && (tail.is_empty() || tail[0] == "help"))
    {
        if let Some(text) = help(root, cmd, tail) {
            return output::write_stdout(&text);
        }
    }
    const UNSUPPORTED: &str = "不支持的参数；运行 nmd help 查看命令。";
    const DAEMON: &str = concat!(
        "没有顶层 daemon 命令。macOS 的 root 管理器是 nmd macos daemon。",
        "Linux 的 mihomo 仍用顶层 start、stop、restart。本命令没有加载 launchd。"
    );
    let result = match (cmd, tail) {
        ("desktop", _) => desktop::run(root, tail),
        ("onboard", _) => return onboard::run(root, tail),
        ("install-cli", []) => lifecycle::repair_links(root),
        ("monitor" | "gui" | "machine", _) => return crate::usage::diagnostic(root, cmd, tail),
        ("bootstrap" | "adopt" | "update", _) => return invalid(cmd, "invalid arguments"),
        ("channel" | "source", _) => return crate::egress::cli::run(root, &args[1..]),
        ("demo", _) => Err(Fail::Message(
            "没有 demo 命令。合成数据用 nmd gui --dry-run，或 nmd monitor status --dry-run。"
                .into(),
        )),
        ("daemon", _) => Err(Fail::Message(DAEMON.into())),
        ("version" | "install-cli" | "install" | "uninstall" | "apply" | "refresh", _) => {
            Err(Fail::Message(UNSUPPORTED.into()))
        }
        _ if NETWORK_COMMANDS.contains(&cmd) => Err(Fail::Message(UNSUPPORTED.into())),
        _ => {
            eprintln!("未知命令: {cmd}");
            return 2;
        }
    };
    result.map_or_else(Fail::render, |()| 0)
}

fn current_root() -> bool {
    output::current_euid() == Some(0)
}

// A privileged helper is provisioned independently by the administrator.
// No PATH search, checkout build, environment override or writable parent.
pub(super) fn admin_binary() -> bool {
    use std::os::unix::fs::MetadataExt;
    if !current_root() {
        return false;
    }
    let path = Path::new("/usr/local/libexec/nmd");
    std::env::current_exe().is_ok_and(|exe| exe == path)
        && path.ancestors().all(|part| {
            part.symlink_metadata().is_ok_and(|m| {
                m.uid() == 0
                    && m.mode() & 0o022 == 0
                    && if part == path {
                        m.is_file() && m.nlink() == 1
                    } else {
                        m.is_dir()
                    }
            })
        })
}
