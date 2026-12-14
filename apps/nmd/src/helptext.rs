//! `nmd help` for the three platforms the manager already answers.
//!
//! Linux prints the lifecycle preface, then runs `bash local-setup.sh help`
//! with both streams inherited. macOS and Windows print fixed text. An empty
//! argv is help. Linux and macOS share diagnostic usage in usage.rs.

use crate::capabilities::host_platform;
use crate::output::{command_failed, display_path, spawn_error, write_stdout, Channel};
use std::path::Path;
use std::process::{Command, Stdio};

const LINUX_PREFIX: &str = include_str!("text/linux_help_prefix.txt");
const MACOS_HELP: &str = include_str!("text/macos_help.txt");
const WINDOWS_HELP: &str = include_str!("text/windows_help.txt");

pub fn help_at(root: &Path) -> i32 {
    match host_platform() {
        "linux" => linux_help(root),
        "windows" => write_stdout(&without_cr(WINDOWS_HELP)),
        _ => write_stdout(&without_cr(MACOS_HELP)),
    }
}

fn without_cr(text: &str) -> String {
    text.replace('\r', "")
}

fn linux_help(root: &Path) -> i32 {
    // A Windows checkout may turn the embedded file into CRLF. write_stdout
    // then adds the platform newline, so a leftover CR would become CR CR LF.
    if write_stdout(&without_cr(LINUX_PREFIX)) != 0 {
        return 1;
    }
    let script = root.join("local-setup.sh");
    match Command::new("bash")
        .arg(&script)
        .arg("help")
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) if status.success() => 0,
        Ok(status) => command_failed(
            status.code().unwrap_or(1),
            &[
                "bash".to_string(),
                display_path(&script),
                "help".to_string(),
            ],
        ),
        Err(err) => spawn_error("bash", &err, Channel::Version).render(),
    }
}

pub const MONITOR_HELP: &str = "usage: nmd monitor [-h] {run,status,config-check} ...

positional arguments:
  {run,status,config-check}
    run                 foreground collector; stop with Ctrl-C
    status              read recorded state without starting probes
    config-check        validate configuration without sending probes

options:
  -h, --help            show this help message and exit
";

#[cfg(test)]
mod tests {
    use super::{help_at, LINUX_PREFIX, MACOS_HELP, WINDOWS_HELP};

    #[test]
    fn embedded_help_keeps_the_python_newlines() {
        let linux = super::without_cr(LINUX_PREFIX);
        let macos = super::without_cr(MACOS_HELP);
        let windows = super::without_cr(WINDOWS_HELP);
        assert!(linux.ends_with("install-cli  修复已安装的命令链接\n\n"));
        assert!(macos.ends_with('\n'));
        assert!(windows.contains("详见 docs/windows.md。"));
        assert!(windows.ends_with('\n'));
        let _ = help_at;
    }
}
