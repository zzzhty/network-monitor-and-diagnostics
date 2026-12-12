//! Native entry for the root-owned installed binary only.
//!
//! A checkout `target/debug` or `target/release` path returns `None` so
//! `dispatch` still execs Python. Root never execs that checkout binary.
//! `supervise` and `run-user` stay in this process, so launchd's argv
//! stays the plist. A non-root elevation `exec`s `sudo -- <python>`,
//! and does not leave this process as a parent.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use std::os::unix::process::CommandExt;

use crate::jsonutil::{dumps, object_get, parse_json, Json};
use crate::output::{current_euid, error_line};

use super::phase::{recoverable, Supervisor, PHASE_DIRECT};
use super::plist::{
    is_checkout_build, is_installed_daemon_path, launch_verdict, BinaryMeta, SOCKET_PATH,
};
use super::rollback::{rollback, Host, RollbackReport};
use super::trust::{reexec_argv, RealFs, TrustEnv};

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_signal: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

pub fn try_execute(args: &[OsString]) -> Option<i32> {
    let exe = std::env::current_exe().ok()?;
    dispatch_installed(&exe, args)
}

pub fn dispatch_installed(exe: &Path, args: &[OsString]) -> Option<i32> {
    if !is_installed_daemon_path(exe) || is_checkout_build(exe) {
        return None;
    }
    Some(run_installed(exe, args))
}

fn run_installed(exe: &Path, args: &[OsString]) -> i32 {
    if let Err(message) = verify_installed(exe) {
        return error_line(message);
    }
    match parse_command(args) {
        Some(CommandKind::Supervise {
            config,
            state,
            home,
        }) => supervise(&config, &state, &home),
        Some(CommandKind::RunUser { config, home }) => run_user(&config, &home),
        Some(CommandKind::Rollback { state, home }) => rollback_command(&state, &home),
        None => error_line("invalid_arguments"),
    }
}

fn verify_installed(exe: &Path) -> Result<(), &'static str> {
    let meta = fs::symlink_metadata(exe).map_err(|_| "installed_binary_untrusted")?;
    let file_type = meta.file_type();
    launch_verdict(
        exe,
        &BinaryMeta {
            uid: meta.uid(),
            mode: meta.mode() & 0o7777,
            symlink: file_type.is_symlink(),
            regular: file_type.is_file(),
            nlink: meta.nlink(),
        },
    )
}

enum CommandKind {
    Supervise {
        config: PathBuf,
        state: PathBuf,
        home: PathBuf,
    },
    RunUser {
        config: PathBuf,
        home: PathBuf,
    },
    Rollback {
        state: PathBuf,
        home: PathBuf,
    },
}

fn arg_after(args: &[OsString], name: &str) -> Option<PathBuf> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| PathBuf::from(&pair[1]))
}

fn parse_command(args: &[OsString]) -> Option<CommandKind> {
    if args.len() >= 3 && args[0] == "macos" && args[1] == "daemon" && args[2] == "supervise" {
        Some(CommandKind::Supervise {
            config: arg_after(args, "--config")?,
            state: arg_after(args, "--state-dir")?,
            home: arg_after(args, "--home")?,
        })
    } else if args.len() >= 3 && args[0] == "macos" && args[1] == "daemon" && args[2] == "run-user"
    {
        Some(CommandKind::RunUser {
            config: arg_after(args, "--config")?,
            home: arg_after(args, "--home")?,
        })
    } else if args.first().is_some_and(|arg| arg == "macos")
        && args.get(1).is_some_and(|arg| arg == "rollback")
    {
        Some(CommandKind::Rollback {
            state: arg_after(args, "--state-dir")?,
            home: arg_after(args, "--home").unwrap_or_else(|| PathBuf::from("/")),
        })
    } else {
        None
    }
}

fn operator_step() -> i32 {
    let _ = writeln!(
        std::io::stderr(),
        "ERROR: Rust rollback could not restore the network. Run: sudo nmd macos rollback"
    );
    2
}

fn sudo_uid() -> Option<u32> {
    std::env::var("SUDO_UID")
        .ok()
        .and_then(|text| text.parse().ok())
}

fn reexec_python(home: &Path, script_name: &str, script_argv: &[String]) -> i32 {
    if is_checkout_build(home) || !home.is_absolute() {
        return operator_step();
    }
    let interpreter = match crate::managed::read_setting(home, "python") {
        Ok(value) => PathBuf::from(value.trim()),
        Err(_) => return operator_step(),
    };
    if is_checkout_build(&interpreter) {
        return operator_step();
    }
    let script = home.join("scripts").join(script_name);
    let env = TrustEnv {
        euid: current_euid().unwrap_or(0),
        sudo_uid: sudo_uid(),
    };
    let argv = match reexec_argv(&interpreter, &script, script_argv, &RealFs, &env) {
        Ok(argv) => argv,
        Err(_) => return operator_step(),
    };
    if argv.iter().any(|item| is_checkout_build(Path::new(item))) {
        return operator_step();
    }
    let error = Command::new(&argv[0]).args(&argv[1..]).exec();
    let _ = error;
    operator_step()
}

fn supervise(config: &Path, state: &Path, home: &Path) -> i32 {
    if current_euid() != Some(0) {
        return reexec_python(
            home,
            "nmd_daemon.py",
            &[
                "supervise".into(),
                "--config".into(),
                config.display().to_string(),
                "--state-dir".into(),
                state.display().to_string(),
            ],
        );
    }
    if is_checkout_build(home) {
        return error_line("checkout_binary_refused");
    }
    let phase = recover(state);
    let supervisor = Mutex::new(Supervisor::new(&phase));
    serve_socket(config, state, &supervisor)
}

fn recover(state: &Path) -> String {
    let path = state.join("daemon-session.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return PHASE_DIRECT.to_string();
    };
    let Ok(document) = parse_json(&text, false) else {
        return PHASE_DIRECT.to_string();
    };
    let saved = object_get(&document, "phase")
        .and_then(Json::as_str)
        .unwrap_or(PHASE_DIRECT);
    if !recoverable(saved) {
        return saved.to_string();
    }
    let mut host = ShellHost::new();
    let tailscale = first_tailscale();
    let restored = match rollback(state, &mut host, &tailscale) {
        Ok(report) => report.result == "rollback_restored",
        Err(_) => false,
    };
    let phase = if restored {
        "rolled_back"
    } else {
        "needs_rollback"
    };
    write_phase(&path, &document, phase);
    phase.to_string()
}

fn write_phase(path: &Path, document: &Json, phase: &str) {
    let Json::Object(pairs) = document else {
        return;
    };
    let mut pairs = pairs.clone();
    if let Some((_, slot)) = pairs.iter_mut().find(|(key, _)| key == "phase") {
        *slot = Json::String(phase.to_string());
    } else {
        pairs.push(("phase".into(), Json::String(phase.to_string())));
    }
    let sorted = crate::jsonutil::sort_keys(&Json::Object(pairs));
    if let Ok(text) = dumps(&sorted, Some(2)) {
        let _ = fs::write(path, format!("{text}\n"));
    }
}

fn serve_socket(config: &Path, state: &Path, supervisor: &Mutex<Supervisor>) -> i32 {
    let path = Path::new(SOCKET_PATH);
    if let Ok(meta) = fs::symlink_metadata(path) {
        let kind = meta.file_type();
        if kind.is_symlink() || kind.is_socket() {
            let _ = fs::remove_file(path);
        } else {
            return error_line("socket_path_not_socket");
        }
    }
    let listener = match UnixListener::bind(path) {
        Ok(listener) => listener,
        Err(_) => return error_line("socket_bind_failed"),
    };
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o660));
    chown_admin(path);
    let _ = listener.set_nonblocking(true);
    STOP.store(false, Ordering::SeqCst);
    unsafe {
        let handler = on_signal as *const () as usize;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
    let on_boot = read_on_boot(config);
    while !STOP.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => answer(stream, supervisor, state, on_boot),
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(_) => break,
        }
    }
    let _ = fs::remove_file(path);
    0
}

fn chown_admin(path: &Path) {
    let Ok(name) = std::ffi::CString::new("admin") else {
        return;
    };
    let Ok(path_c) = std::ffi::CString::new(path.to_string_lossy().as_bytes()) else {
        return;
    };
    unsafe {
        let group = libc::getgrnam(name.as_ptr());
        if group.is_null() {
            return;
        }
        libc::chown(path_c.as_ptr(), u32::MAX, (*group).gr_gid);
    }
}

fn answer(mut stream: UnixStream, supervisor: &Mutex<Supervisor>, state: &Path, on_boot: bool) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = [0u8; 4097];
    let mut total = Vec::new();
    loop {
        if total.len() > 4096 {
            break;
        }
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(count) => {
                total.extend_from_slice(&buf[..count]);
                if total.contains(&b'\n') || total.len() > 4096 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let reply = if total.is_empty() || total.len() > 4096 {
        Json::object([("error", Json::String("invalid_payload".into()))])
    } else {
        let text = String::from_utf8_lossy(&total);
        match parse_json(text.trim(), false) {
            Ok(message) => dispatch_ipc(&message, peer_uid(&stream), supervisor, state, on_boot),
            Err(_) => Json::object([("error", Json::String("invalid_payload".into()))]),
        }
    };
    if let Ok(text) = dumps(&reply, None) {
        let _ = stream.write_all(text.as_bytes());
        let _ = stream.write_all(b"\n");
    }
}

fn dispatch_ipc(
    message: &Json,
    uid: i32,
    supervisor: &Mutex<Supervisor>,
    state: &Path,
    on_boot: bool,
) -> Json {
    let Some(cmd) = object_get(message, "cmd").and_then(Json::as_str) else {
        return Json::object([("error", Json::String("invalid_command".into()))]);
    };
    let extra_ok = match message.as_object() {
        Some(pairs) => {
            let keys: Vec<&str> = pairs.iter().map(|(key, _)| key.as_str()).collect();
            keys.iter().all(|key| *key == "cmd")
                || (cmd == "takeover.start"
                    && keys.len() == 2
                    && keys.contains(&"cmd")
                    && keys.contains(&"rollback_after_seconds"))
        }
        None => false,
    };
    if !extra_ok {
        return Json::object([("error", Json::String("invalid_command".into()))]);
    }
    let Ok(mut guard) = supervisor.lock() else {
        return Json::object([("error", Json::String("internal_error".into()))]);
    };
    match cmd {
        "status" => status_json(&guard, on_boot),
        "takeover.stop" => stop_json(&mut guard, state),
        "takeover.start" if uid != 0 => {
            Json::object([("error", Json::String("not_authorized".into()))])
        }
        "takeover.start" => {
            let mut mutated = false;
            match guard.start(&mut || mutated = true) {
                Err(code) => Json::object([("error", Json::String(code.into()))]),
                Ok(result) => {
                    let _ = mutated;
                    Json::object([("result", Json::String(result.into()))])
                }
            }
        }
        _ => Json::object([("error", Json::String("invalid_command".into()))]),
    }
}

fn status_json(supervisor: &Supervisor, on_boot: bool) -> Json {
    Json::object([
        ("schema_version", Json::Int(1)),
        ("label", Json::String(super::plist::LABEL.into())),
        (
            "takeover_active",
            Json::Bool(supervisor.phase == super::phase::PHASE_ACTIVE),
        ),
        ("phase", Json::String(supervisor.phase.clone())),
        (
            "result",
            supervisor
                .result
                .clone()
                .map(Json::String)
                .unwrap_or(Json::Null),
        ),
        ("on_boot", Json::Bool(on_boot)),
        ("failures", Json::Int(0)),
        (
            "guarantees_restore_if_watchdog_dies",
            Json::Bool(super::phase::guarantees().0),
        ),
        (
            "guarantees_restore_if_watchdog_and_sampler_die",
            Json::Bool(super::phase::guarantees().1),
        ),
    ])
}

fn stop_json(supervisor: &mut Supervisor, state: &Path) -> Json {
    let needs_work = matches!(
        supervisor.phase.as_str(),
        super::phase::PHASE_NEEDS_ROLLBACK
            | super::phase::PHASE_ACTIVE
            | super::phase::PHASE_STARTING
    );
    let rollback_result = if needs_work {
        let mut host = ShellHost::new();
        match rollback(state, &mut host, &first_tailscale()) {
            Ok(report) => report.result,
            Err(err) => format!("rollback_error:{}", err.code),
        }
    } else {
        String::new()
    };
    let (_reason, result) = supervisor.stop(&rollback_result);
    Json::object([
        ("result", Json::String(result)),
        ("reason", Json::String("manual_stop".into())),
    ])
}

fn read_on_boot(config: &Path) -> bool {
    let Ok(text) = fs::read_to_string(config) else {
        return false;
    };
    let Ok(document) = parse_json(&text, false) else {
        return false;
    };
    object_get(&document, "takeover")
        .and_then(|takeover| object_get(takeover, "on_boot"))
        .and_then(|value| match value {
            Json::Bool(item) => Some(*item),
            _ => None,
        })
        .unwrap_or(false)
}

fn peer_uid(stream: &UnixStream) -> i32 {
    use std::os::unix::io::AsRawFd;
    #[cfg(target_os = "linux")]
    {
        let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let rc = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                &mut cred as *mut _ as *mut libc::c_void,
                &mut len,
            )
        };
        if rc != 0 {
            return -1;
        }
        cred.uid as i32
    }
    #[cfg(target_os = "macos")]
    {
        let mut buf = [0u8; 256];
        let mut len = buf.len() as libc::socklen_t;
        let rc = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                0,
                0x001,
                buf.as_mut_ptr() as *mut libc::c_void,
                &mut len,
            )
        };
        if rc != 0 || len < 8 {
            return -1;
        }
        let version = i32::from_ne_bytes(buf[0..4].try_into().unwrap_or([0; 4]));
        let uid = u32::from_ne_bytes(buf[4..8].try_into().unwrap_or([0; 4]));
        if version != 0 {
            return -1;
        }
        uid as i32
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = stream;
        -1
    }
}

fn first_tailscale() -> String {
    for candidate in super::allow::TAILSCALE_CANDIDATES {
        if let Ok(meta) = fs::symlink_metadata(candidate) {
            if meta.is_file() && !meta.file_type().is_symlink() {
                return (*candidate).to_string();
            }
        }
    }
    super::allow::TAILSCALE_CANDIDATES[0].to_string()
}

struct ShellHost {
    clock_base: Instant,
}

impl ShellHost {
    fn new() -> Self {
        Self {
            clock_base: Instant::now(),
        }
    }
}

impl Host for ShellHost {
    fn run(&mut self, argv: &[String]) -> Result<(i32, String), super::trust::TakeoverError> {
        if !read_allowed(argv) {
            return Err(super::trust::TakeoverError::new("tool_missing"));
        }
        bounded(argv)
    }

    fn mutate(&mut self, argv: &[String]) -> Result<(), super::trust::TakeoverError> {
        let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
        if !super::allow::mutating_allowlisted(&refs, None) {
            return Err(super::trust::TakeoverError::new("mutation_not_allowlisted"));
        }
        let (code, _) = bounded(argv)?;
        if code != 0 {
            return Err(super::trust::TakeoverError::new("mutation_failed"));
        }
        Ok(())
    }

    fn sleep(&mut self, seconds: f64) {
        std::thread::sleep(Duration::from_secs_f64(seconds.max(0.0)));
    }

    fn now(&self) -> f64 {
        self.clock_base.elapsed().as_secs_f64()
    }
}

fn read_allowed(argv: &[String]) -> bool {
    matches!(
        argv,
        [a, b] if a == "/usr/sbin/scutil" && (b == "--dns" || b == "--proxy")
    ) || matches!(
        argv,
        [a, b, _] if a == "/usr/sbin/networksetup" && b == "-getdnsservers"
    ) || matches!(
        argv,
        [a, b, c] if a.ends_with("/tailscale") && ((b == "debug" && c == "prefs") || (b == "status" && c == "--json"))
    ) || matches!(
        argv,
        [a, b, _, c, _] if a == "/bin/ps" && b == "-p" && c == "-o"
    )
}

fn bounded(argv: &[String]) -> Result<(i32, String), super::trust::TakeoverError> {
    if argv.is_empty() || is_checkout_build(Path::new(&argv[0])) {
        return Err(super::trust::TakeoverError::new("checkout_binary_refused"));
    }
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| super::trust::TakeoverError::new("tool_missing"))?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut out = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    let _ = stdout.read_to_string(&mut out);
                }
                return Ok((status.code().unwrap_or(1), out));
            }
            Ok(None) if started.elapsed() > Duration::from_secs(10) => {
                let _ = child.kill();
                return Err(super::trust::TakeoverError::new("timeout"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return Err(super::trust::TakeoverError::new("tool_missing")),
        }
    }
}

fn rollback_command(state: &Path, home: &Path) -> i32 {
    if current_euid() != Some(0) {
        return reexec_python(
            home,
            "macos_takeover.py",
            &[
                "rollback".into(),
                "--state-dir".into(),
                state.display().to_string(),
            ],
        );
    }
    let mut host = ShellHost::new();
    match rollback(state, &mut host, &first_tailscale()) {
        Ok(report) => {
            emit_report(&report);
            if report.result == "rollback_restored" {
                0
            } else {
                operator_step()
            }
        }
        Err(_) => operator_step(),
    }
}

fn emit_report(report: &RollbackReport) {
    let failures = report
        .failures
        .iter()
        .map(|failure| {
            Json::object([
                ("step", Json::String(failure.step.clone())),
                ("error", Json::String(failure.error.clone())),
            ])
        })
        .collect();
    let value = Json::object([
        ("result", Json::String(report.result.clone())),
        ("snapshot", Json::String(report.snapshot.clone())),
        (
            "steps",
            Json::Array(report.steps.iter().cloned().map(Json::String).collect()),
        ),
        ("failures", Json::Array(failures)),
    ]);
    if let Ok(text) = dumps(&value, Some(2)) {
        let _ = writeln!(std::io::stdout(), "{text}");
    }
}

fn run_user(config: &Path, home: &Path) -> i32 {
    if is_checkout_build(home) || !home.is_absolute() {
        return error_line("checkout_binary_refused");
    }
    let Ok(text) = fs::read_to_string(config) else {
        return error_line("config_missing");
    };
    let Ok(document) = parse_json(&text, false) else {
        return error_line("config_unreadable");
    };
    let port = object_get(&document, "dashboard")
        .and_then(|dash| object_get(dash, "port"))
        .and_then(|value| match value {
            Json::Int(number) => Some(*number),
            _ => None,
        })
        .unwrap_or(8765);
    if !(1..=65535).contains(&port) {
        return error_line("invalid_port");
    }
    let state = object_get(&document, "takeover")
        .and_then(|takeover| object_get(takeover, "state_dir"))
        .and_then(Json::as_str)
        .map(PathBuf::from)
        .or_else(|| {
            crate::managed::read_setting(home, "stateDir")
                .ok()
                .map(PathBuf::from)
        });
    let Some(state) = state else {
        return error_line("state_dir_missing");
    };
    if is_checkout_build(&state) {
        return error_line("checkout_binary_refused");
    }
    let monitor = crate::managed::read_setting(home, "configDir")
        .ok()
        .map(|dir| PathBuf::from(dir.trim()).join("monitor.json"));
    let stop: &'static AtomicBool = Box::leak(Box::new(AtomicBool::new(false)));
    if let Some(monitor_path) = monitor.clone() {
        if !is_checkout_build(&monitor_path) {
            if let Ok(loaded) = crate::configcheck::load_normalized(&monitor_path) {
                let scripts = home.join("scripts");
                let collect_state = state.clone();
                std::thread::spawn(move || {
                    let _ = crate::collect::collect(
                        &loaded,
                        &collect_state,
                        false,
                        None,
                        &scripts,
                        stop,
                    );
                });
            }
        }
    }
    let panel = crate::panel::Panel::new(
        state,
        None,
        monitor,
        None,
        home.join("scripts"),
        home.join("web"),
    );
    match crate::panel::serve(panel, port as u16, stop) {
        Ok(()) => 0,
        Err(err) => err.render(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checkout_binary_is_not_the_native_daemon_even_if_the_name_is_nmd() {
        for path in [
            "/tmp/repo/apps/nmd/target/release/nmd",
            "/tmp/repo/apps/nmd/target/debug/nmd",
            "/opt/nmd/apps/nmd/target/release/nmd",
        ] {
            assert!(dispatch_installed(Path::new(path), &[]).is_none(), "{path}");
        }
        assert!(dispatch_installed(Path::new("/usr/local/bin/nmd"), &[]).is_none());
    }

    #[test]
    fn the_installed_path_does_not_fall_through_when_it_is_not_root_owned() {
        let code = dispatch_installed(Path::new("/Library/Application Support/nmd/nmd"), &[]);
        assert!(code.is_some());
    }
}
