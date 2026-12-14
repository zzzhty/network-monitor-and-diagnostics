//! Reject misplaced or unsupported commands before service or privilege checks.
use crate::{
    output::{error_line, write_stdout},
    usage,
};
use std::{ffi::OsString, path::Path};

const SUBCOMMANDS: &str = include_str!("../text/macos_subcommands.txt");
fn subcommand(name: &str) -> i32 {
    let message = match name {
        "" | "help" | "-h" | "--help" => return write_stdout(SUBCOMMANDS),
        "apply" => "没有 nmd macos apply。用 nmd apply。",
        "refresh" => "没有 nmd macos refresh。用 nmd refresh。",
        "update" => "没有 nmd macos update。用 nmd update。",
        "onboard" => "没有 nmd macos onboard。用 nmd onboard。",
        "monitor" => "没有 nmd macos monitor。用 nmd monitor status、nmd monitor run 或 nmd monitor config-check。",
        "gui" => "没有 nmd macos gui。用 nmd gui。",
        "machine" => "没有 nmd macos machine。用 nmd machine status 或 nmd machine capabilities。",
        "desktop" => "没有 nmd macos desktop。用 nmd desktop。",
        "bootstrap" => "没有 nmd macos bootstrap。用 nmd bootstrap --manager-only。",
        "version" => "没有 nmd macos version。用 nmd version。",
        "status" => "没有 nmd macos status。目录用 nmd status。root 管理器 JSON 用 nmd macos daemon status。开机布尔用 nmd macos daemon on-boot status。",
        _ => SUBCOMMANDS.trim_end(),
    };
    eprintln!("{message}");
    2
}

pub(crate) fn other(root: &Path, args: &[OsString]) -> i32 {
    let Some(words) = args.iter().map(|a| a.to_str()).collect::<Option<Vec<_>>>() else {
        return error_line("无效的命令参数。");
    };
    let Some((&cmd, tail)) = words.split_first() else {
        return crate::helptext::help_at(root);
    };
    if cmd == "macos" {
        return subcommand(tail.first().copied().unwrap_or(""));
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
        return usage::invalid(
            &format!("monitor {}", tail[0]),
            "argument --config: expected one argument",
        );
    }
    if matches!(cmd, "monitor" | "machine" | "gui" | "bootstrap" | "update")
        && tail.iter().any(|s| matches!(*s, "-h" | "--help"))
    {
        if let Some(help) = usage::help(root, cmd, tail) {
            return write_stdout(&help);
        }
    }
    let message = match cmd {
        "start" => "顶层 nmd start 是 Linux 的 mihomo 命令，macOS 不运行它。对应的实验命令是 nmd macos daemon start。警告：那个 start 会 bootstrap 未加载的 root job。本命令没有执行 sudo，也没有加载 launchd。",
        "stop" => "顶层 nmd stop 是 Linux 的 mihomo 命令，macOS 不运行它。对应的实验命令是 nmd macos daemon stop。警告：那个 stop 会回退正在进行的接管；回退未完成则不会 bootout 仍在恢复的管理器。本命令没有执行 sudo，也没有加载 launchd。",
        "restart" => "顶层 nmd restart 是 Linux 的 mihomo 命令，macOS 不运行它。对应的实验命令是 nmd macos daemon restart。警告：那是先 stop 再 start；stop 失败不 start；start 会 bootstrap 未加载的 root job；用户 LaunchAgent 不在内。本命令没有执行 sudo，也没有加载 launchd。",
        "demo" => "没有 demo 命令。合成数据用 nmd gui --dry-run，或 nmd monitor status --dry-run。",
        "daemon" => "没有顶层 daemon 命令。macOS 的 root 管理器是 nmd macos daemon。Linux 的 mihomo 仍用顶层 start、stop、restart。本命令没有加载 launchd。",
        "help" | "--help" | "-h" => return crate::helptext::help_at(root),
        "status" => "status 不接受额外参数。",
        "version" => "version 不接受额外参数。",
        "apply" | "refresh" => "不支持的参数；运行 nmd help 查看命令。",
        "monitor" if !matches!(
            tail.first().copied(),
            Some("install" | "uninstall" | "start" | "stop" | "restart" | "enable"
                | "disable" | "logs" | "service-status")
        ) => return usage::diagnostic(root, cmd, tail),
        "gui" | "machine" => return usage::diagnostic(root, cmd, tail),
        "bootstrap" | "update" => return usage::invalid(cmd, "invalid arguments"),
        _ => "此命令仅支持 Linux；macOS 仅支持源码诊断 CLI、只读诊断 GUI（「设置与帮助」页可编辑监控配置）、管理安装（bootstrap --manager-only）、代码更新、nmd apply / refresh（预检通过后才重载已安装的常驻守护）、用户级桌面壳与常驻守护（nmd macos daemon）；不管理 Linux 网络部署或 systemd。",
    };
    error_line(message)
}
