//! `nmd gui` and `nmd monitor run`.
//!
//! Well-formed invocations run in this process. Help, unknown flags, argparse
//! errors, and root stay on the Python manager so its usage text and exec
//! behavior do not change. Install resolution follows `_dispatch_diagnostics`:
//! a GUI is parsed before that resolution, and `monitor run` resolves first.

use crate::capabilities::host_platform;
use crate::configcheck;
use crate::managed;
use crate::output::{current_euid, write_stdout, Fail};
use crate::panel::{self, Panel};
use crate::snapshot::{self, now_unix};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub enum ServiceResult {
    Exit(i32),
    Defer,
}

static STOP: AtomicBool = AtomicBool::new(false);

pub fn run(root: &Path, args: &[OsString]) -> ServiceResult {
    if args.first().is_some_and(|arg| arg == "gui") {
        return gui(root, args);
    }
    if args.len() >= 2 && args[0] == "monitor" && args[1] == "run" {
        return monitor_run(root, args);
    }
    ServiceResult::Defer
}

fn gui(root: &Path, args: &[OsString]) -> ServiceResult {
    let Some(parsed) = parse(args, 1, GUI) else {
        return ServiceResult::Defer;
    };
    let port = match parsed.value("port") {
        None => 8765,
        Some(text) => match text.to_str().and_then(parse_port_number) {
            Some(port) => port,
            None => return ServiceResult::Defer,
        },
    };
    if parsed.flag("dry-run") {
        if !(0..=65535).contains(&port) {
            return ServiceResult::Defer;
        }
        return ServiceResult::Exit(dry_gui(root, port as u16));
    }
    let resolved = match resolve(root, true, false) {
        Ok(resolved) => resolved,
        Err(err) => return ServiceResult::Exit(err.render()),
    };
    if !(0..=65535).contains(&port) {
        return ServiceResult::Defer;
    }
    let state = parsed.path("state-dir").unwrap_or(resolved.state_dir);
    let config = dashboard_config(&parsed, resolved.config_file);
    let sources = if host_platform() == "linux" {
        resolved.sources_dir
    } else {
        None
    };
    let deploy = if resolved.deploy {
        Some(root.to_path_buf())
    } else {
        None
    };
    ServiceResult::Exit(run_gui(
        root,
        state,
        sources,
        config,
        deploy,
        port as u16,
        false,
    ))
}

fn monitor_run(root: &Path, args: &[OsString]) -> ServiceResult {
    let help = args.iter().any(|arg| arg == "--help" || arg == "-h");
    let resolved = match resolve(root, false, help) {
        Ok(resolved) => resolved,
        Err(err) => return ServiceResult::Exit(err.render()),
    };
    if help {
        return ServiceResult::Defer;
    }
    let Some(parsed) = parse(args, 2, RUN) else {
        return ServiceResult::Defer;
    };
    if parsed.seen("sources-dir") && host_platform() != "linux" {
        return ServiceResult::Defer;
    }
    let Some(config_path) = parsed.path("config").or(resolved.config_file) else {
        return ServiceResult::Defer;
    };
    let state = parsed.path("state-dir").unwrap_or(resolved.state_dir);
    let sources = if host_platform() == "linux" {
        Some(parsed.path("sources-dir").unwrap_or_else(|| {
            resolved
                .sources_dir
                .unwrap_or_else(|| user_config_dir().join("egress"))
        }))
    } else {
        None
    };
    let config = match configcheck::load_normalized(&config_path) {
        Ok(config) => config,
        Err(err) => return ServiceResult::Exit(err.render()),
    };
    let _signals = Signals::install();
    let code = match crate::collect::collect(
        &config,
        &state,
        parsed.flag("once"),
        sources.as_deref(),
        &root.join("scripts"),
        &STOP,
    ) {
        Ok(()) => 0,
        Err(err) => err.render(),
    };
    ServiceResult::Exit(code)
}

fn dry_gui(root: &Path, port: u16) -> i32 {
    let dir = match snapshot::demo_directory(now_unix(), host_platform()) {
        Ok(dir) => dir,
        Err(err) => return err.render(),
    };
    let _ = write_stdout("模拟演示：所有样本均为合成数据，不代表本机网络状态。\n");
    let code = run_gui(root, dir.clone(), None, None, None, port, true);
    let _ = std::fs::remove_dir_all(dir);
    code
}

fn run_gui(
    root: &Path,
    state: PathBuf,
    sources: Option<PathBuf>,
    config: Option<PathBuf>,
    deploy: Option<PathBuf>,
    port: u16,
    demo: bool,
) -> i32 {
    let _ = demo;
    let panel = Panel::new(
        state,
        sources,
        config,
        deploy,
        root.join("scripts"),
        root.join("web"),
    );
    let _signals = Signals::install();
    match panel::serve(panel, port, &STOP) {
        Ok(()) => 0,
        Err(err) => err.render(),
    }
}

fn dashboard_config(parsed: &Parsed, injected: Option<PathBuf>) -> Option<PathBuf> {
    if host_platform() != "macos" && host_platform() != "windows" {
        return None;
    }
    parsed
        .path("config")
        .or(injected)
        .or_else(|| Some(default_monitor_config()))
}

struct Resolved {
    state_dir: PathBuf,
    config_file: Option<PathBuf>,
    sources_dir: Option<PathBuf>,
    deploy: bool,
}

fn resolve(root: &Path, gui: bool, help: bool) -> Result<Resolved, Fail> {
    let platform = host_platform();
    #[cfg(not(target_os = "macos"))]
    let mut state_dir = managed::default_state_dir();
    let mut config_file = None;
    let mut sources_dir = None;
    let mut deploy = false;
    let installed = managed::home_matches(root)?;
    #[cfg(target_os = "macos")]
    let mut state_dir = managed::macos_state_dir(root, installed);
    if platform == "linux" {
        sources_dir = Some(user_config_dir().join("egress"));
        if installed {
            let scope = managed::linux_scope(root)?;
            state_dir = PathBuf::from(managed::read_setting(root, "stateDir")?);
            let config_dir = PathBuf::from(managed::read_setting(root, "configDir")?);
            config_file = Some(config_dir.join("monitor.json"));
            sources_dir = Some(config_dir.join("egress"));
            if scope == "system" && !help {
                managed::require_monitor_uid()?;
            }
            if gui
                && scope == "user"
                && current_euid().unwrap_or(0) != 0
                && managed::checkout_owner_is_caller(root)
                && managed::pkexec_ready()
            {
                deploy = true;
            }
        }
    } else if platform == "windows" && installed {
        state_dir = PathBuf::from(managed::read_setting(root, "stateDir")?);
        config_file =
            Some(PathBuf::from(managed::read_setting(root, "configDir")?).join("monitor.json"));
    } else if platform == "macos" && gui && installed {
        config_file =
            Some(PathBuf::from(managed::read_setting(root, "configDir")?).join("monitor.json"));
    }
    Ok(Resolved {
        state_dir,
        config_file,
        sources_dir,
        deploy,
    })
}

pub(crate) fn user_config_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(&value);
        if path.is_absolute() {
            return path.join("nmd");
        }
    }
    home_dir().join(".config").join("nmd")
}

fn default_monitor_config() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home_dir().join("AppData").join("Roaming"));
        base.join("nmd").join("monitor.json")
    }
    #[cfg(not(windows))]
    {
        user_config_dir().join("monitor.json")
    }
}

fn home_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(path) = std::env::var_os("USERPROFILE") {
        if !path.is_empty() {
            return PathBuf::from(path);
        }
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("/"))
}

struct Flag {
    name: &'static str,
    value: bool,
}

const GUI: &[Flag] = &[
    Flag {
        name: "state-dir",
        value: true,
    },
    Flag {
        name: "config",
        value: true,
    },
    Flag {
        name: "port",
        value: true,
    },
    Flag {
        name: "dry-run",
        value: false,
    },
];

const RUN: &[Flag] = &[
    Flag {
        name: "config",
        value: true,
    },
    Flag {
        name: "state-dir",
        value: true,
    },
    Flag {
        name: "sources-dir",
        value: true,
    },
    Flag {
        name: "once",
        value: false,
    },
];

struct Parsed {
    values: Vec<(&'static str, Option<OsString>)>,
}

impl Parsed {
    fn flag(&self, name: &str) -> bool {
        self.values.iter().any(|(key, _)| *key == name)
    }

    fn seen(&self, name: &str) -> bool {
        self.flag(name)
    }

    fn value(&self, name: &str) -> Option<&OsStr> {
        self.values
            .iter()
            .rev()
            .find(|(key, _)| *key == name)
            .and_then(|(_, value)| value.as_deref())
    }

    fn path(&self, name: &str) -> Option<PathBuf> {
        self.value(name).map(PathBuf::from)
    }
}

fn parse(args: &[OsString], start: usize, flags: &[Flag]) -> Option<Parsed> {
    let mut values = Vec::new();
    let mut index = start;
    while index < args.len() {
        let text = args[index].to_str()?;
        if text == "-h" || text == "--help" || text == "--" || !text.starts_with("--") {
            return None;
        }
        let body = text.strip_prefix("--").unwrap_or("");
        let (name, inline) = match body.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (body, None),
        };
        if name.is_empty() {
            return None;
        }
        let mut hits = flags.iter().filter(|flag| flag.name.starts_with(name));
        let flag = hits.next()?;
        if hits.next().is_some() {
            return None;
        }
        if flag.value {
            let value = if let Some(inline) = inline {
                OsString::from(inline)
            } else {
                index += 1;
                let next = args.get(index)?;
                if next.to_str().is_some_and(|item| item.starts_with('-')) {
                    return None;
                }
                next.clone()
            };
            values.push((flag.name, Some(value)));
        } else if inline.is_some() {
            return None;
        } else {
            values.push((flag.name, None));
        }
        index += 1;
    }
    Some(Parsed { values })
}

fn parse_port_number(text: &str) -> Option<i64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    text.parse().ok()
}

struct Signals;

impl Signals {
    fn install() -> Self {
        STOP.store(false, Ordering::SeqCst);
        #[cfg(unix)]
        unsafe {
            let handler = on_unix_signal as *const () as usize;
            libc::signal(libc::SIGINT, handler);
            libc::signal(libc::SIGTERM, handler);
        }
        #[cfg(windows)]
        unsafe {
            SetConsoleCtrlHandler(Some(on_windows_signal), 1);
        }
        Self
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        #[cfg(unix)]
        unsafe {
            libc::signal(libc::SIGINT, libc::SIG_DFL);
            libc::signal(libc::SIGTERM, libc::SIG_DFL);
        }
        #[cfg(windows)]
        unsafe {
            SetConsoleCtrlHandler(Some(on_windows_signal), 0);
        }
    }
}

#[cfg(unix)]
extern "C" fn on_unix_signal(_: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

#[cfg(windows)]
extern "system" fn on_windows_signal(ctrl: u32) -> i32 {
    if ctrl == 0 || ctrl == 1 {
        STOP.store(true, Ordering::SeqCst);
        1
    } else {
        0
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(handler: Option<extern "system" fn(u32) -> i32>, add: i32) -> i32;
}
