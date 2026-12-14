//! Select the platform command handler.
//!
//! Linux handles monitor lifecycle, channel management and the network
//! manager's local-setup invocation. All Linux commands and parse failures stay native. Root stays out of checkout binaries at the shell entry.
//! The installed macOS daemon gates its own privileged actions.
//! Windows delegation from `nmd.ps1` uses `NMD_PYTHON` when
//! `NMD_REQUIRE_SAFE_PYTHON=1` and does not search `PATH`.
//! The Python bridge uses that same choice. Socket probes run in Rust.

use crate::capabilities::{capabilities_json, host_platform};
use crate::checkout::{canonical, find_checkout};
use crate::output::{current_euid, error_line, write_stdout};
use std::ffi::{OsStr, OsString};
#[cfg(not(target_os = "linux"))]
use std::io;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "linux"))]
use std::process::Command;

/// The `python3 -c` program historically in the `nmd` shell wrapper.
/// It realpaths the wrapper and re-execs `sys.executable`, so a trusted
/// interpreter symlink is the process image `manager.py` sees.
#[cfg(any(test, all(unix, not(target_os = "linux"))))]
pub const PYTHON_TRAMPOLINE: &str = r#"import os, sys
script = os.path.join(os.path.dirname(os.path.realpath(sys.argv[1])), "scripts", "manager.py")
os.execv(sys.executable, [sys.executable, script, *sys.argv[2:]])"#;

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Capabilities,
    Version,
    Help,
    MonitorStatus,
    StatusAt(PathBuf),
    MonitorHelp,
    MonitorDryRun,
    ConfigCheck(PathBuf),
    MachineStatus,
    #[cfg(target_os = "linux")]
    Source,
    #[cfg(target_os = "linux")]
    SourceBackend,
    #[cfg(target_os = "linux")]
    Tailscale,
    #[cfg(target_os = "linux")]
    Network,
    #[cfg(target_os = "linux")]
    MonitorAction,
    Service,
    Delegate,
    #[cfg(unix)]
    Apply,
    #[cfg(unix)]
    Refresh,
    #[cfg(unix)]
    Install,
    #[cfg(unix)]
    MonitorInstall,
    #[cfg(unix)]
    Update {
        home: Option<PathBuf>,
        check: bool,
    },
    #[cfg(unix)]
    Adopt {
        home: Option<PathBuf>,
        system: bool,
    },
    #[cfg(unix)]
    Bootstrap {
        system: bool,
        home: Option<PathBuf>,
        repository: Option<String>,
        bin_dir: Option<PathBuf>,
        manager_only: bool,
        no_path: bool,
    },
}

pub fn route(args: &[OsString], euid: Option<u32>) -> Route {
    #[cfg(unix)]
    if let Some(route) = linux_lifecycle(args) {
        return route;
    }
    if euid == Some(0) {
        return Route::Delegate;
    }
    #[cfg(target_os = "macos")]
    if euid.is_some() {
        if let Some(command) = macos_lifecycle(args, crate::release::validated_build()) {
            return command;
        }
    }
    #[cfg(target_os = "linux")]
    if args.len() == 2 && args[0] == "--nmd-tailscale" {
        return Route::Tailscale;
    }
    #[cfg(target_os = "linux")]
    if args.first().is_some_and(|a| a == "--nmd-source-backend") {
        return Route::SourceBackend;
    }
    #[cfg(target_os = "linux")]
    if args.len() == 1 && matches_any(&args[0], crate::linux::NETWORK_COMMANDS) {
        return Route::Network;
    }
    #[cfg(target_os = "linux")]
    if (args.len() == 1 && args[0] == "uninstall")
        || (args.len() == 2
            && args[0] == "monitor"
            && matches_any(
                &args[1],
                &[
                    "start",
                    "stop",
                    "restart",
                    "enable",
                    "disable",
                    "logs",
                    "service-status",
                    "uninstall",
                ],
            ))
    {
        return Route::MonitorAction;
    }
    #[cfg(target_os = "linux")]
    if args
        .first()
        .is_some_and(|a| a == "source" || a == "channel")
        && !args.iter().any(|a| a == "-h" || a == "--help")
    {
        return Route::Source;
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
    if args.len() == 2 && args[0] == "monitor" && matches_any(&args[1], &["--help", "-h"]) {
        return Route::MonitorHelp;
    }
    if args.len() >= 3 && matches_any(&args[0], &["monitor", "machine"]) && args[1] == "status" {
        let path = match &args[2..] {
            [key, value] if key == "--state-dir" => bare_config_path(value),
            [arg] => arg
                .to_str()
                .and_then(|s| s.strip_prefix("--state-dir="))
                .and_then(|s| bare_config_path(OsStr::new(s))),
            _ => None,
        };
        if let Some(path) = path {
            return Route::StatusAt(path);
        }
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
    // The launchers also scan this literal without running an old artifact.
    if args.len() == 2 && args[0] == "version" && args[1] == "--build" {
        return crate::output::print_line(concat!(
            "NMD_BUILD_REVISION=",
            env!("NMD_BUILD_REVISION"),
            ";"
        ));
    }
    if let Some(code) = crate::macos::try_execute(args) {
        return code;
    }
    #[cfg(target_os = "linux")]
    let admin = crate::linux::admin_binary();
    #[cfg(target_os = "linux")]
    if admin {
        if let [op, checkout, rest @ ..] = args {
            if op == "--nmd-source-backend" && Path::new(checkout).is_absolute() {
                return crate::egress::deployment::run(Path::new(checkout), rest);
            }
        }
    }
    let uid = current_euid();
    #[cfg(target_os = "macos")]
    if uid.is_some_and(|id| id != 0) {
        if matches!(args, [cmd] if cmd == "apply" || cmd == "refresh") {
            return with_checkout(crate::macos::cli::apply);
        }
        if crate::macos::cli::handles(args) {
            return with_checkout(|root| crate::macos::cli::run(root, args));
        }
    }
    #[cfg(target_os = "linux")]
    let uid = if admin { None } else { uid };
    match route(args, uid) {
        Route::Capabilities => write_stdout(&capabilities_json(host_platform())),
        Route::Version => with_checkout(crate::managed::version_at),
        Route::Help => with_checkout(crate::helptext::help_at),
        Route::MonitorHelp => write_stdout(crate::helptext::MONITOR_HELP),
        Route::StatusAt(path) => {
            with_checkout(|root| crate::diagnostics::status_at(root, Some(path)))
        }
        Route::MonitorStatus => with_checkout(crate::diagnostics::status),
        Route::MachineStatus => with_checkout(crate::diagnostics::status),
        Route::MonitorDryRun => crate::snapshot::dry_run(),
        Route::ConfigCheck(path) => {
            with_checkout(|root| crate::diagnostics::config_check(root, &path))
        }
        Route::Service => service_or_delegate(args),
        #[cfg(target_os = "linux")]
        Route::Tailscale => crate::tailscale::run(args[1].to_str().unwrap_or("")),
        #[cfg(target_os = "linux")]
        Route::SourceBackend => {
            with_checkout(|root| crate::egress::deployment::run(root, &args[1..]))
        }
        #[cfg(target_os = "linux")]
        Route::Network => with_checkout(|root| {
            crate::lifecycle::network_cli(root, args[0].to_str().expect("known network command"))
        }),
        #[cfg(target_os = "linux")]
        Route::MonitorAction => with_checkout(|root| {
            crate::lifecycle::monitor_cli(
                root,
                args.last()
                    .and_then(|a| a.to_str())
                    .expect("known monitor action"),
                args.len() == 1,
            )
        }),
        #[cfg(target_os = "linux")]
        Route::Source => with_checkout(|root| crate::egress::cli::run(root, &args[1..])),
        Route::Delegate => delegate(args),
        #[cfg(unix)]
        Route::Apply | Route::Refresh => with_checkout(crate::lifecycle::apply_cli),
        #[cfg(unix)]
        Route::Install | Route::MonitorInstall => with_checkout(crate::lifecycle::install_cli),
        #[cfg(unix)]
        Route::Update { home, check } => match home {
            Some(home) => crate::lifecycle::update_cli(&home, check),
            None => with_checkout(|root| crate::lifecycle::update_cli(root, check)),
        },
        #[cfg(unix)]
        Route::Adopt { home, system } => match home {
            Some(home) => crate::lifecycle::adopt_cli(&home, system),
            None => with_checkout(|root| crate::lifecycle::adopt_cli(root, system)),
        },
        #[cfg(unix)]
        Route::Bootstrap {
            system,
            home,
            repository,
            bin_dir,
            manager_only,
            no_path,
        } => with_checkout(|root| {
            #[cfg(target_os = "linux")]
            let root = if crate::linux::admin_binary() {
                Path::new("/usr/local/libexec")
            } else {
                root
            };
            crate::lifecycle::bootstrap_cli(
                root,
                &crate::lifecycle::BootstrapOptions {
                    system,
                    home,
                    repository,
                    bin_dir,
                    manager_only,
                    no_path,
                },
            )
        }),
    }
}

fn service_or_delegate(args: &[OsString]) -> i32 {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return error_line("无法定位 nmd 二进制，无法执行命令。"),
    };
    let Some(checkout) = find_checkout(&executable) else {
        return error_line("找不到这份检出，无法执行命令。");
    };
    match crate::service::run(&canonical(&checkout), args) {
        crate::service::ServiceResult::Exit(code) => code,
        crate::service::ServiceResult::Defer => delegate(args),
    }
}

fn with_checkout(body: impl FnOnce(&Path) -> i32) -> i32 {
    #[cfg(target_os = "linux")]
    if crate::linux::admin_binary() {
        return body(Path::new("/opt/nmd"));
    }
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return error_line("无法定位 nmd 二进制，无法执行命令。"),
    };
    let Some(checkout) = find_checkout(&executable) else {
        return error_line("找不到这份检出，无法执行命令。");
    };
    body(&canonical(&checkout))
}

#[cfg(target_os = "linux")]
fn delegate(args: &[OsString]) -> i32 {
    with_checkout(|root| crate::linux::other(root, args))
}

#[cfg(not(target_os = "linux"))]
fn delegate(args: &[OsString]) -> i32 {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => {
            eprintln!("ERROR: 无法定位 nmd 二进制，无法执行命令。");
            return 1;
        }
    };
    let Some(checkout) = find_checkout(&executable) else {
        eprintln!("ERROR: 找不到这份检出，无法执行命令。");
        return 1;
    };
    exec_python(&checkout.join("nmd"), args)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn python_command(entry: &Path, args: &[OsString]) -> Command {
    let mut command = Command::new("python3");
    command.arg("-c").arg(PYTHON_TRAMPOLINE).arg(entry);
    command.args(args);
    command
}

#[cfg(not(target_os = "linux"))]
fn python_launch_error(label: &str, error: &io::Error) -> i32 {
    eprintln!("ERROR: 无法执行 {label} ({error})。");
    if error.kind() == io::ErrorKind::NotFound {
        127
    } else {
        1
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
fn exec_python(entry: &Path, args: &[OsString]) -> i32 {
    use std::os::unix::process::CommandExt;
    let error = python_command(entry, args).exec();
    python_launch_error("python3", &error)
}

#[cfg(windows)]
fn exec_python(entry: &Path, args: &[OsString]) -> i32 {
    // os.execv in the shared trampoline starts manager.py and then exits 0
    // on Windows, so waiting on that python3 drops the manager's status.
    // Run the script directly and return its code. Unix still execs the
    // trampoline, and the trampoline text stays identical to the shell.
    // `nmd.ps1` sets NMD_REQUIRE_SAFE_PYTHON so this path does not search
    // PATH for an interpreter Smart App Control would block.
    let Some(root) = entry.parent() else {
        eprintln!("ERROR: 找不到这份检出，无法执行命令。");
        return 1;
    };
    let require_safe =
        std::env::var_os("NMD_REQUIRE_SAFE_PYTHON").is_some_and(|value| value == OsStr::new("1"));
    let configured = std::env::var_os("NMD_PYTHON");
    let program = match choose_windows_python(configured.as_deref(), require_safe) {
        WindowsPython::Program(program) => program,
        WindowsPython::Missing => {
            eprintln!("ERROR: 没有可用的 Python 3.9+，无法执行命令。");
            return 127;
        }
        WindowsPython::Blocked => {
            eprintln!("ERROR: 不能使用 NMD_PYTHON 指向的解释器。");
            return 1;
        }
        WindowsPython::Relative => {
            eprintln!("ERROR: NMD_PYTHON 必须是绝对路径。");
            return 1;
        }
    };
    let label = if configured.as_ref().is_some_and(|value| !value.is_empty()) {
        "NMD_PYTHON"
    } else {
        "python3"
    };
    let mut command = Command::new(&program);
    command.arg(root.join("scripts").join("manager.py"));
    command.args(args);
    match command.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => python_launch_error(label, &error),
    }
}

/// Which interpreter a Windows delegation may start.
///
/// The decision is pure so Linux tests can lock the same path rules Windows
/// uses. `Path::is_absolute` is not used: on Unix a `C:\...` string is relative.
#[cfg(any(windows, test))]
enum WindowsPython {
    Program(OsString),
    Missing,
    Blocked,
    Relative,
}

#[cfg(any(windows, test))]
fn choose_windows_python(nmd_python: Option<&OsStr>, require_safe: bool) -> WindowsPython {
    let configured = nmd_python.filter(|value| !value.is_empty());
    let Some(value) = configured else {
        return if require_safe {
            WindowsPython::Missing
        } else {
            WindowsPython::Program(OsString::from("python3"))
        };
    };
    if blocked_python_reason(value).is_some() {
        return WindowsPython::Blocked;
    }
    if !windows_absolute(value) {
        return WindowsPython::Relative;
    }
    WindowsPython::Program(value.to_os_string())
}

/// Interpreter selection shared by Windows delegation, socket probes, and the
/// Python bridge.
///
/// `Selected` is an absolute `NMD_PYTHON` that passed the block list.
/// `Default` means the variable is unset and safe mode is off, so callers
/// keep their historical PATH lookup. `Refuse` means safe mode is on without
/// an acceptable interpreter, or `NMD_PYTHON` was set but blocked or relative:
/// do not search PATH. A PATH search can start at a uv launcher Smart App
/// Control blocks, or miss an interpreter `Find-NmdPython` found outside PATH.
#[cfg(any(windows, test))]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WindowsPythonChoice {
    Selected(OsString),
    Default,
    Refuse,
}

#[cfg(any(windows, test))]
pub(crate) fn windows_python_choice(
    nmd_python: Option<&OsStr>,
    require_safe: bool,
) -> WindowsPythonChoice {
    match choose_windows_python(nmd_python, require_safe) {
        WindowsPython::Program(program) if windows_absolute(&program) => {
            WindowsPythonChoice::Selected(program)
        }
        WindowsPython::Program(_) => WindowsPythonChoice::Default,
        WindowsPython::Missing | WindowsPython::Blocked | WindowsPython::Relative => {
            WindowsPythonChoice::Refuse
        }
    }
}

#[cfg(windows)]
pub(crate) fn current_windows_python_choice() -> WindowsPythonChoice {
    let require_safe =
        std::env::var_os("NMD_REQUIRE_SAFE_PYTHON").is_some_and(|value| value == OsStr::new("1"));
    let configured = std::env::var_os("NMD_PYTHON");
    windows_python_choice(configured.as_deref(), require_safe)
}

#[cfg(any(windows, test))]
fn windows_absolute(path: &OsStr) -> bool {
    let text = path.to_string_lossy();
    let bytes = text.as_bytes();
    if bytes
        .first()
        .is_some_and(|byte| *byte == b'/' || *byte == b'\\')
    {
        return true;
    }
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Lexical block list shared with `scripts/nmd_windows.py` `blocked_reason`.
/// Separators are both `\` and `/` so a Windows path is judged the same on
/// the Linux and macOS test hosts.
#[cfg(any(windows, test))]
pub(crate) fn blocked_python_reason(path: &OsStr) -> Option<&'static str> {
    let text = path.to_string_lossy();
    if text.contains('\0') {
        return Some("unsafe_path");
    }
    let parts = path_parts(&text);
    for window in parts.windows(2) {
        if window[0].eq_ignore_ascii_case(".local") && window[1].eq_ignore_ascii_case("bin") {
            return Some("smart_app_control_local_bin");
        }
        if window[0].eq_ignore_ascii_case("microsoft")
            && window[1].eq_ignore_ascii_case("windowsapps")
        {
            return Some("windowsapps_stub");
        }
    }
    if uv_venv_script(&text) {
        return Some("smart_app_control_uv_venv");
    }
    None
}

#[cfg(any(windows, test))]
fn path_parts(text: &str) -> Vec<&str> {
    text.split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .collect()
}

#[cfg(any(windows, test))]
fn uv_venv_script(text: &str) -> bool {
    let Some(parent) = parent_str(text) else {
        return false;
    };
    let name = parent.rsplit(['/', '\\']).next().unwrap_or("");
    if !name.eq_ignore_ascii_case("scripts") {
        return false;
    }
    let Some(grand) = parent_str(parent) else {
        return false;
    };
    let sep = if parent.as_bytes().get(grand.len()) == Some(&b'\\') {
        '\\'
    } else {
        '/'
    };
    let cfg = format!("{grand}{sep}pyvenv.cfg");
    let Ok(body) = std::fs::read_to_string(cfg) else {
        return false;
    };
    body.lines().any(line_is_uv_marker)
}

#[cfg(any(windows, test))]
fn parent_str(text: &str) -> Option<&str> {
    let trimmed = text.trim_end_matches(['/', '\\']);
    let index = trimmed.rfind(['/', '\\'])?;
    Some(&trimmed[..index])
}

#[cfg(any(windows, test))]
fn line_is_uv_marker(line: &str) -> bool {
    let line = line.trim();
    let Some(head) = line.get(..2) else {
        return false;
    };
    if !head.eq_ignore_ascii_case("uv") {
        return false;
    }
    line[2..].trim_start().starts_with('=')
}

// Only a validated release can carry the CLI into another checkout.
// A newer remote revision must be published from its matching release.
#[cfg(target_os = "macos")]
fn macos_lifecycle(args: &[OsString], validated: bool) -> Option<Route> {
    let (cmd, rest) = args.split_first()?;
    if cmd == "update" {
        return parse_update(rest).filter(|route| match route {
            Route::Update { check, .. } => *check || validated,
            _ => false,
        });
    }
    if cmd == "bootstrap" {
        return parse_bootstrap(rest).filter(|route| match route {
            Route::Bootstrap {
                system,
                manager_only,
                ..
            } => validated || *system || !manager_only,
            _ => false,
        });
    }
    None
}

#[cfg(unix)]
fn linux_lifecycle(args: &[OsString]) -> Option<Route> {
    if host_platform() != "linux" || args.is_empty() {
        return None;
    }
    let head = args[0].as_os_str();
    if head == "apply" && args.len() == 1 {
        return Some(Route::Apply);
    }
    if head == "refresh" && args.len() == 1 {
        return Some(Route::Refresh);
    }
    if head == "install" && args.len() == 1 {
        return Some(Route::Install);
    }
    if head == "monitor" && args.len() == 2 && args[1] == "install" {
        return Some(Route::MonitorInstall);
    }
    if head == "update" {
        return parse_update(&args[1..]);
    }
    if head == "adopt" {
        return parse_adopt(&args[1..]);
    }
    if head == "bootstrap" {
        return parse_bootstrap(&args[1..]);
    }
    None
}

#[cfg(unix)]
fn parse_update(args: &[OsString]) -> Option<Route> {
    let mut check = false;
    let mut home = None;
    let mut index = 0;
    while index < args.len() {
        if eat_bool(args, &mut index, "--check").ok()? {
            if check {
                return None;
            }
            check = true;
            continue;
        }
        match eat_path(args, &mut index, "--home") {
            Ok(Some(path)) => {
                if home.is_some() {
                    return None;
                }
                home = Some(path);
            }
            Ok(None) => return None,
            Err(()) => return None,
        }
    }
    Some(Route::Update { home, check })
}

#[cfg(unix)]
fn parse_adopt(args: &[OsString]) -> Option<Route> {
    let mut user = false;
    let mut system = false;
    let mut home = None;
    let mut index = 0;
    while index < args.len() {
        if eat_bool(args, &mut index, "--user").ok()? {
            if user || system {
                return None;
            }
            user = true;
            continue;
        }
        if eat_bool(args, &mut index, "--system").ok()? {
            if user || system {
                return None;
            }
            system = true;
            continue;
        }
        match eat_path(args, &mut index, "--home") {
            Ok(Some(path)) => {
                if home.is_some() {
                    return None;
                }
                home = Some(path);
            }
            Ok(None) => return None,
            Err(()) => return None,
        }
    }
    if user == system {
        return None;
    }
    Some(Route::Adopt { home, system })
}

#[cfg(unix)]
fn parse_bootstrap(args: &[OsString]) -> Option<Route> {
    let mut system = false;
    let mut manager_only = false;
    let mut no_path = false;
    let mut home = None;
    let mut repository = None;
    let mut bin_dir = None;
    let mut index = 0;
    while index < args.len() {
        if eat_bool(args, &mut index, "--system").ok()? {
            if system {
                return None;
            }
            system = true;
            continue;
        }
        if eat_bool(args, &mut index, "--manager-only").ok()? {
            if manager_only {
                return None;
            }
            manager_only = true;
            continue;
        }
        if eat_bool(args, &mut index, "--no-path").ok()? {
            if no_path {
                return None;
            }
            no_path = true;
            continue;
        }
        match eat_path(args, &mut index, "--home") {
            Ok(Some(path)) => {
                if home.is_some() {
                    return None;
                }
                home = Some(path);
                continue;
            }
            Ok(None) => {}
            Err(()) => return None,
        }
        match eat_path(args, &mut index, "--bin-dir") {
            Ok(Some(path)) => {
                if bin_dir.is_some() {
                    return None;
                }
                bin_dir = Some(path);
                continue;
            }
            Ok(None) => {}
            Err(()) => return None,
        }
        match eat_text(args, &mut index, "--repository") {
            Ok(Some(text)) => {
                if repository.is_some() {
                    return None;
                }
                repository = Some(text);
            }
            Ok(None) => return None,
            Err(()) => return None,
        }
    }
    Some(Route::Bootstrap {
        system,
        home,
        repository,
        bin_dir,
        manager_only,
        no_path,
    })
}

#[cfg(unix)]
fn eat_bool(args: &[OsString], index: &mut usize, name: &str) -> Result<bool, ()> {
    let Some(arg) = args.get(*index) else {
        return Ok(false);
    };
    if arg == name {
        *index += 1;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(unix)]
fn eat_path(args: &[OsString], index: &mut usize, name: &str) -> Result<Option<PathBuf>, ()> {
    let Some(value) = eat_value(args, index, name)? else {
        return Ok(None);
    };
    Ok(Some(PathBuf::from(value)))
}

#[cfg(unix)]
fn eat_text(args: &[OsString], index: &mut usize, name: &str) -> Result<Option<String>, ()> {
    let Some(value) = eat_value(args, index, name)? else {
        return Ok(None);
    };
    value.to_str().map(|text| Some(text.to_string())).ok_or(())
}

#[cfg(unix)]
fn eat_value(args: &[OsString], index: &mut usize, name: &str) -> Result<Option<OsString>, ()> {
    let Some(arg) = args.get(*index) else {
        return Ok(None);
    };
    if let Some(value) = equals_value(arg, name) {
        *index += 1;
        return Ok(Some(value));
    }
    if arg == name {
        let next = args.get(*index + 1).ok_or(())?;
        if next.as_encoded_bytes().first() == Some(&b'-') {
            return Err(());
        }
        *index += 2;
        return Ok(Some(next.clone()));
    }
    Ok(None)
}

#[cfg(unix)]
fn equals_value(arg: &OsStr, name: &str) -> Option<OsString> {
    use std::os::unix::ffi::OsStrExt;
    let prefix = format!("{name}=");
    let rest = arg.as_bytes().strip_prefix(prefix.as_bytes())?;
    Some(OsStr::from_bytes(rest).to_os_string())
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
    use std::ffi::{OsStr, OsString};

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
    fn explicit_history_is_native_but_does_not_skip_the_root_gate() {
        for command in ["monitor", "machine"] {
            for args in [
                owned(&[command, "status", "--state-dir", "/tmp/nmd-state"]),
                owned(&[command, "status", "--state-dir=/tmp/nmd-state"]),
            ] {
                assert_eq!(
                    route(&args, Some(1000)),
                    Route::StatusAt("/tmp/nmd-state".into())
                );
                assert_eq!(route(&args, Some(0)), Route::Delegate);
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn service_actions_keep_the_unit_and_top_level_commands_separate() {
        for command in ["start", "stop", "restart", "enable", "disable", "logs"] {
            assert_eq!(route(&owned(&[command]), Some(1000)), Route::Network);
            assert_eq!(
                route(&owned(&["monitor", command]), Some(1000)),
                Route::MonitorAction
            );
            assert_eq!(
                route(&owned(&["monitor", command]), Some(0)),
                Route::Delegate
            );
        }
        assert_eq!(
            route(&owned(&["uninstall"]), Some(1000)),
            Route::MonitorAction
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
            #[cfg(not(target_os = "linux"))]
            &["start"],
            &["machine", "status", "--help"],
            &["machine", "status", "--dry-run"],
            &["machine", "capabilities", "--state-dir", "/tmp"],
            &["machine", "capabilities", "--help"],
            &["version", "--help"],
            &["version", "extra"],
            &["help", "extra"],
            &["--help", "version"],
            &["monitor", "status", "--help"],
            &["monitor", "status", "--dry-run", "--help"],
            &["monitor", "status", "--bogus"],
            &["monitor", "config-check"],
            &["monitor", "config-check", "--config"],
            &["monitor", "config-check", "--config", "--help"],
            &["monitor", "config-check", "--config="],
            &["apply", "now"],
            &["refresh", "--check"],
            &["install", "extra"],
            #[cfg(not(target_os = "linux"))]
            &["uninstall"],
            #[cfg(not(target_os = "linux"))]
            &["monitor", "start"],
            &["update", "--help"],
            &["update", "--bogus"],
            &["adopt"],
            &["adopt", "--user", "--system"],
            &["bootstrap", "--help"],
            &["monitor", "install", "--help"],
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

    #[cfg(target_os = "macos")]
    #[test]
    fn only_a_validated_macos_release_can_install_or_update_another_checkout() {
        for args in [
            &["bootstrap", "--manager-only"][..],
            &["update", "--home", "/tmp/install"],
        ] {
            let args = owned(args);
            assert!(super::macos_lifecycle(&args, true).is_some());
            assert!(super::macos_lifecycle(&args, false).is_none());
            assert_eq!(route(&args, Some(0)), Route::Delegate);
            assert_eq!(route(&args, None), Route::Delegate);
        }
        assert!(super::macos_lifecycle(&owned(&["update"]), true).is_some());
        assert!(super::macos_lifecycle(&owned(&["update"]), false).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn linux_lifecycle_is_native_including_root() {
        use crate::capabilities::host_platform;
        let commands = [
            &["apply"][..],
            &["refresh"],
            &["install"],
            &["bootstrap"],
            &["update"],
            &["update", "--check"],
            &["monitor", "install"],
            &["adopt", "--user"],
            &["adopt", "--system"],
        ];
        if host_platform() != "linux" {
            for argv in commands {
                let expected = if host_platform() == "macos"
                    && (argv == ["update", "--check"]
                        || (argv == ["update"]
                            && option_env!("NMD_VALIDATED_REVISION")
                                == Some(env!("NMD_BUILD_REVISION"))))
                {
                    Route::Update {
                        home: None,
                        check: argv.len() == 2,
                    }
                } else if host_platform() == "macos" && argv == ["bootstrap"] {
                    Route::Bootstrap {
                        system: false,
                        home: None,
                        repository: None,
                        bin_dir: None,
                        manager_only: false,
                        no_path: false,
                    }
                } else {
                    Route::Delegate
                };
                assert_eq!(route(&owned(argv), Some(1000)), expected, "{argv:?}");
                assert_eq!(route(&owned(argv), Some(0)), Route::Delegate, "{argv:?}");
            }
            return;
        }
        assert_eq!(route(&owned(&["apply"]), Some(0)), Route::Apply);
        assert_eq!(route(&owned(&["apply"]), Some(1000)), Route::Apply);
        assert_eq!(route(&owned(&["refresh"]), Some(0)), Route::Refresh);
        assert_eq!(route(&owned(&["install"]), Some(1000)), Route::Install);
        assert_eq!(
            route(&owned(&["monitor", "install"]), Some(0)),
            Route::MonitorInstall
        );
        assert_eq!(
            route(&owned(&["update"]), Some(0)),
            Route::Update {
                home: None,
                check: false
            }
        );
        assert_eq!(
            route(&owned(&["update", "--check"]), Some(1000)),
            Route::Update {
                home: None,
                check: true
            }
        );
        assert_eq!(
            route(
                &owned(&["update", "--home", "/opt/nmd", "--check"]),
                Some(0)
            ),
            Route::Update {
                home: Some(std::path::PathBuf::from("/opt/nmd")),
                check: true
            }
        );
        assert_eq!(
            route(
                &owned(&["update", "--check", "--home=/opt/nmd"]),
                Some(1000)
            ),
            Route::Update {
                home: Some(std::path::PathBuf::from("/opt/nmd")),
                check: true
            }
        );
        assert_eq!(
            route(&owned(&["adopt", "--user"]), Some(0)),
            Route::Adopt {
                home: None,
                system: false
            }
        );
        assert_eq!(
            route(
                &owned(&["adopt", "--home=/tmp/nmd", "--system"]),
                Some(1000)
            ),
            Route::Adopt {
                home: Some(std::path::PathBuf::from("/tmp/nmd")),
                system: true
            }
        );
        assert_eq!(
            route(&owned(&["bootstrap"]), Some(1000)),
            Route::Bootstrap {
                system: false,
                home: None,
                repository: None,
                bin_dir: None,
                manager_only: false,
                no_path: false,
            }
        );
        assert_eq!(
            route(
                &owned(&[
                    "bootstrap",
                    "--no-path",
                    "--repository=file:///tmp/nmd.git",
                    "--manager-only",
                    "--bin-dir",
                    "/tmp/bin",
                    "--home=/tmp/nmd",
                    "--system",
                ]),
                Some(0)
            ),
            Route::Bootstrap {
                system: true,
                home: Some(std::path::PathBuf::from("/tmp/nmd")),
                repository: Some("file:///tmp/nmd.git".into()),
                bin_dir: Some(std::path::PathBuf::from("/tmp/bin")),
                manager_only: true,
                no_path: true,
            }
        );
        assert_eq!(route(&owned(&["version"]), Some(0)), Route::Delegate);
        assert_eq!(
            route(&owned(&["macos", "takeover"]), Some(0)),
            Route::Delegate
        );
        assert_eq!(route(&owned(&["uninstall"]), Some(0)), Route::Delegate);
        assert_eq!(
            route(&owned(&["update", "--home"]), Some(1000)),
            Route::Delegate
        );
    }

    #[cfg(not(unix))]
    #[test]
    fn lifecycle_commands_delegate_off_unix() {
        for argv in [
            &["apply"][..],
            &["refresh"],
            &["install"],
            &["bootstrap"],
            &["update"],
            &["monitor", "install"],
            &["adopt", "--user"],
        ] {
            assert_eq!(route(&owned(argv), Some(1000)), Route::Delegate, "{argv:?}");
            assert_eq!(route(&owned(argv), Some(0)), Route::Delegate, "{argv:?}");
        }
    }

    #[test]
    fn windows_delegation_refuses_blocked_and_relative_interpreters() {
        use super::{blocked_python_reason, choose_windows_python, WindowsPython};
        assert!(matches!(
            choose_windows_python(None, false),
            WindowsPython::Program(program) if program == "python3"
        ));
        assert!(matches!(
            choose_windows_python(Some(OsStr::new("")), true),
            WindowsPython::Missing
        ));
        assert!(matches!(
            choose_windows_python(None, true),
            WindowsPython::Missing
        ));
        let blocked = [
            r"C:\Users\a\.local\bin\python.exe",
            "C:/Users/a/.local/bin/python.exe",
            r"C:\Users\a\AppData\Local\Microsoft\WindowsApps\python.exe",
            r"C:\Users\a\AppData\Local\microsoft\windowsapps\python.exe",
        ];
        for path in blocked {
            assert!(blocked_python_reason(OsStr::new(path)).is_some(), "{path}");
            assert!(matches!(
                choose_windows_python(Some(OsStr::new(path)), false),
                WindowsPython::Blocked
            ));
        }
        assert!(matches!(
            choose_windows_python(Some(OsStr::new(r"python.exe")), false),
            WindowsPython::Relative
        ));
        assert!(matches!(
            choose_windows_python(Some(OsStr::new(r"C:python.exe")), true),
            WindowsPython::Relative
        ));
        for path in [
            r"C:\Python\python.exe",
            "C:/Python/python.exe",
            r"\\server\share\python.exe",
        ] {
            assert!(blocked_python_reason(OsStr::new(path)).is_none(), "{path}");
            assert!(matches!(
                choose_windows_python(Some(OsStr::new(path)), true),
                WindowsPython::Program(_)
            ));
        }
        assert!(
            blocked_python_reason(OsStr::new(r"D:\repo\apps\nmd\target\release\nmd.exe")).is_none()
        );
    }

    #[test]
    fn windows_python_choice_matches_delegation_rules() {
        use super::{windows_python_choice, WindowsPythonChoice};
        assert_eq!(
            windows_python_choice(None, false),
            WindowsPythonChoice::Default
        );
        assert_eq!(
            windows_python_choice(None, true),
            WindowsPythonChoice::Refuse
        );
        assert_eq!(
            windows_python_choice(Some(OsStr::new("")), true),
            WindowsPythonChoice::Refuse
        );
        assert_eq!(
            windows_python_choice(Some(OsStr::new(r"C:\Users\a\.local\bin\python.exe")), true),
            WindowsPythonChoice::Refuse
        );
        assert_eq!(
            windows_python_choice(
                Some(OsStr::new(
                    r"C:\Users\a\AppData\Local\Microsoft\WindowsApps\python.exe"
                )),
                false
            ),
            WindowsPythonChoice::Refuse
        );
        assert_eq!(
            windows_python_choice(Some(OsStr::new(r"python.exe")), false),
            WindowsPythonChoice::Refuse
        );
        assert_eq!(
            windows_python_choice(Some(OsStr::new(r"C:\Python\python.exe")), true),
            WindowsPythonChoice::Selected(OsString::from(r"C:\Python\python.exe"))
        );
        assert_eq!(
            windows_python_choice(Some(OsStr::new(r"\\server\share\python.exe")), false),
            WindowsPythonChoice::Selected(OsString::from(r"\\server\share\python.exe"))
        );
    }

    #[test]
    fn windows_delegation_blocks_a_uv_venv_scripts_interpreter() {
        use super::{blocked_python_reason, line_is_uv_marker};
        assert!(line_is_uv_marker("uv = 1"));
        assert!(line_is_uv_marker("UV=1"));
        assert!(!line_is_uv_marker("# uv = 1"));
        assert!(!line_is_uv_marker("uvenv = 1"));
        let root = std::env::temp_dir().join(format!(
            "nmd-uv-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        let scripts = root.join("Scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(root.join("pyvenv.cfg"), "home = /usr\nuv = 1\n").unwrap();
        let python = scripts.join("python.exe");
        std::fs::write(&python, b"").unwrap();
        assert_eq!(
            blocked_python_reason(python.as_os_str()),
            Some("smart_app_control_uv_venv")
        );
        std::fs::write(root.join("pyvenv.cfg"), "home = /usr\n").unwrap();
        assert_eq!(blocked_python_reason(python.as_os_str()), None);
        let plain = root.join("python.exe");
        std::fs::write(&plain, b"").unwrap();
        assert_eq!(blocked_python_reason(plain.as_os_str()), None);
        let _ = std::fs::remove_dir_all(root);
    }
}
