//! Native entry for the root-owned installed binary only.
//!
//! launchd and sudo both enter through the fixed trusted install path.
//! Never promote a checkout executable or a manager script through sudo.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use std::os::unix::process::CommandExt;

use crate::jsonutil::{dumps, object_get, parse_json, Json};
use crate::output::{current_euid, error_line};

use super::boot::Boot;
use super::live::{Live, LiveStatus};
use super::phase::Supervisor;
use super::plist::{
    is_checkout_build, is_installed_daemon_path, launch_verdict, BinaryMeta, DirMeta, SOCKET_PATH,
};
use super::rollback::{rollback, rollback_snapshot, Host, RollbackReport};
use super::session::RearmCause;

mod requests;
use requests::{Gate, Server};

static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_signal: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

pub fn try_execute(args: &[OsString]) -> Option<i32> {
    let exe = std::env::current_exe().ok()?;
    dispatch_installed(&exe, args)
}

pub fn dispatch_installed(exe: &Path, args: &[OsString]) -> Option<i32> {
    if exe == Path::new(super::plist::STAGED_RECOVERY) {
        return Some(run_upgrade_recovery(exe, args));
    }
    if !is_installed_daemon_path(exe) || is_checkout_build(exe) {
        return None;
    }
    Some(run_installed(exe, args))
}

fn upgrade_recovery_args(args: &[OsString]) -> Option<(&Path, &str, bool)> {
    let [platform, command, state_flag, state, snapshot_flag, snapshot, mode] = args else {
        return None;
    };
    let state = Path::new(state);
    let snapshot = snapshot.to_str()?;
    if platform != "macos"
        || command != "upgrade-recovery"
        || state_flag != "--state-dir"
        || snapshot_flag != "--snapshot"
        || !state.is_absolute()
        || is_checkout_build(state)
        || state
            .components()
            .any(|part| part == std::path::Component::ParentDir)
        || !super::rollback::snapshot_name_ok(snapshot)
    {
        return None;
    }
    match mode.to_str()? {
        "--check" => Some((state, snapshot, false)),
        "--apply" => Some((state, snapshot, true)),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn staged_recovery_accepts_only_a_pinned_absolute_request() {
    let args = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
    let good = [
        "macos",
        "upgrade-recovery",
        "--state-dir",
        "/path with spaces",
        "--snapshot",
        "pre-start-20261213T000001Z.json",
        "--check",
    ];
    assert_eq!(
        upgrade_recovery_args(&args(&good)),
        Some((
            Path::new("/path with spaces"),
            "pre-start-20261213T000001Z.json",
            false
        ))
    );
    for (index, value) in [
        (1, "daemon"),
        (3, "relative"),
        (3, "/state/../other"),
        (3, "/tmp/a/target/release"),
        (5, "../pin"),
        (6, "--force"),
    ] {
        let mut invalid = good;
        invalid[index] = value;
        assert!(upgrade_recovery_args(&args(&invalid)).is_none());
    }
    assert!(dispatch_installed(Path::new("/tmp/nmd-recovery"), &args(&good)).is_none());
}

fn run_upgrade_recovery(exe: &Path, args: &[OsString]) -> i32 {
    if let Err(code) = verify_installed(exe) {
        return error_line(code);
    }
    if current_euid() != Some(0) {
        return error_line("not_authorized");
    }
    if !cfg!(target_os = "macos") {
        return error_line("unsupported_platform");
    }
    let Some((state, snapshot, apply)) = upgrade_recovery_args(args) else {
        return error_line("invalid_arguments");
    };
    let sup = match super::session::upgrade_recovery(state, 0, snapshot, apply, |name| {
        restore_session(state, name, true)
    }) {
        Ok(sup) => sup,
        Err(code) => return error_line(code),
    };
    let complete = sup.phase == super::phase::PHASE_ROLLED_BACK;
    if apply && complete {
        if let Err(code) = release_authority(state, None) {
            return error_line(code);
        }
    }
    let result = if apply {
        sup.last_rollback
            .as_deref()
            .unwrap_or("rollback_incomplete")
    } else {
        "upgrade_recovery_ready"
    };
    let report = Json::object([
        ("revision", Json::String(env!("NMD_BUILD_REVISION").into())),
        ("snapshot", Json::String(snapshot.into())),
        ("phase", Json::String(sup.phase)),
        ("result", Json::String(result.into())),
        (
            "rollback_checks",
            Json::Array(sup.rollback_checks.into_iter().map(Json::String).collect()),
        ),
    ]);
    match dumps(&report, Some(2))
        .ok()
        .and_then(|text| writeln!(std::io::stdout(), "{text}").ok())
    {
        Some(()) if !apply || complete => 0,
        _ => 1,
    }
}

fn run_installed(exe: &Path, args: &[OsString]) -> i32 {
    if let Err(message) = verify_installed(exe) {
        return error_line(message);
    }
    #[cfg(target_os = "macos")]
    if let [platform, action, rest @ ..] = args {
        if platform == "macos" && action == "foreground-run" {
            return super::foreground_resources::run_installed(rest);
        }
        if platform == "macos" && (action == "foreground-check" || action == "foreground-stage") {
            return super::foreground_resources::check_installed(
                rest,
                action == "foreground-stage",
            );
        }
    }
    #[cfg(target_os = "macos")]
    if let [platform, daemon, action, rest @ ..] = args {
        if platform == "macos" && daemon == "daemon" {
            if let Some(name @ ("takeover-start" | "rearm-on-boot")) = action.to_str() {
                return super::control::privileged_request(name, rest);
            }
        }
    }
    if let [platform, daemon, action, state_flag, state, ticket_flag, ticket, parent_flag, parent, tail @ ..] =
        args
    {
        if platform == "macos"
            && daemon == "daemon"
            && action == "accept-guard"
            && state_flag == "--state-dir"
            && ticket_flag == "--ticket"
            && parent_flag == "--parent"
        {
            if current_euid() != Some(0) {
                return error_line("not_authorized");
            }
            let Some(ticket) = ticket.to_str() else {
                return error_line("invalid_arguments");
            };
            let Some(parent) = parent.to_str().and_then(|value| value.parse::<i64>().ok()) else {
                return error_line("invalid_arguments");
            };
            let role = match tail {
                [kind] if kind == "--watchdog" => super::accept_evidence::Role::Watchdog,
                [kind, pid] if kind == "--sentinel" => {
                    let Some(pid) = pid.to_str().and_then(|value| value.parse::<i64>().ok()) else {
                        return error_line("invalid_arguments");
                    };
                    super::accept_evidence::Role::Sentinel(pid)
                }
                _ => return error_line("invalid_arguments"),
            };
            let state = Path::new(state);
            return match super::accept_evidence::run(
                state,
                0,
                ticket,
                (parent, role),
                std::io::stdin(),
                std::io::stdout(),
                |pin| restore_session(state, pin, true),
            ) {
                Ok(true) => match release_authority(state, Some(ticket)) {
                    Ok(()) => 0,
                    Err(code) => error_line(code),
                },
                Ok(false) => error_line("rollback_incomplete"),
                Err(code) => error_line(code),
            };
        }
    }
    match parse_command(args) {
        Some(CommandKind::Supervise {
            config,
            state,
            home,
        }) => supervise(&config, &state, &home),
        Some(CommandKind::RunUser { config, home }) => run_user(&config, &home),
        Some(CommandKind::Rollback { state }) => rollback_command(&state),
        Some(CommandKind::ExecChild {
            state,
            ticket,
            binary,
        }) => super::mihomo::exec_child(&state, &ticket, &binary),
        Some(CommandKind::Watch { state, ticket }) => {
            if current_euid() != Some(0) {
                return error_line("not_authorized");
            }
            match super::watch::run(
                &state,
                0,
                &ticket,
                std::io::stdin(),
                std::io::stdout(),
                |name| restore_session(&state, name, true),
            ) {
                Ok(true) => match release_authority(&state, Some(&ticket)) {
                    Ok(()) => 0,
                    Err(code) => error_line(code),
                },
                Ok(false) => error_line("rollback_incomplete"),
                Err(code) => error_line(code),
            }
        }
        None => error_line("invalid_arguments"),
    }
}

pub(super) fn verify_installed(exe: &Path) -> Result<(), &'static str> {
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
        &ancestor_metas(exe)?,
    )
}

pub(super) fn ancestor_metas(path: &Path) -> Result<Vec<DirMeta>, &'static str> {
    let mut current = path
        .parent()
        .ok_or("installed_binary_untrusted")?
        .to_path_buf();
    let mut metas = Vec::new();
    loop {
        let meta = fs::symlink_metadata(&current).map_err(|_| "installed_binary_untrusted")?;
        let kind = meta.file_type();
        metas.push(DirMeta {
            uid: meta.uid(),
            mode: meta.mode() & 0o777,
            symlink: kind.is_symlink(),
            directory: kind.is_dir(),
        });
        match current.parent() {
            Some(parent) if parent != current => current = parent.to_path_buf(),
            _ => break,
        }
    }
    Ok(metas)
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
    },
    ExecChild {
        state: PathBuf,
        ticket: String,
        binary: String,
    },
    Watch {
        state: PathBuf,
        ticket: String,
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
    } else if args.len() == 9
        && args[0] == "macos"
        && args[1] == "daemon"
        && args[2] == "exec-child"
        && args[3] == "--state-dir"
        && args[5] == "--ticket"
        && args[7] == "--binary"
    {
        Some(CommandKind::ExecChild {
            state: PathBuf::from(&args[4]),
            ticket: args[6].to_str()?.into(),
            binary: args[8].to_str()?.into(),
        })
    } else if args.len() == 7
        && args[0] == "macos"
        && args[1] == "daemon"
        && args[2] == "watch"
        && args[3] == "--state-dir"
        && args[5] == "--ticket"
    {
        Some(CommandKind::Watch {
            state: PathBuf::from(&args[4]),
            ticket: args[6].to_str()?.into(),
        })
    } else if let [platform, action, flag, path] = args {
        (platform == "macos" && action == "rollback" && flag == "--state-dir").then(|| {
            CommandKind::Rollback {
                state: PathBuf::from(path),
            }
        })
    } else {
        None
    }
}

fn operator_step() -> i32 {
    let _ = writeln!(
        std::io::stderr(),
        "ERROR: Rust rollback incomplete. Preserve the snapshot and follow the macOS manual recovery instructions."
    );
    2
}

pub(super) fn elevate(args: &[&std::ffi::OsStr]) -> i32 {
    let binary = super::plist::installed_daemon_path();
    if verify_installed(binary).is_err() || args.iter().any(|a| is_checkout_build(Path::new(a))) {
        return error_line("installed_binary_untrusted");
    }
    let _ = Command::new("/usr/bin/sudo")
        .arg("--")
        .arg(binary)
        .args(args)
        .exec();
    error_line("sudo_failed")
}

// Global controller exclusion is separate from the session lock: two
// distinct state directories still target the same OS network. Never remove
// this inode on release, as another controller may already hold it open.
// This prevents concurrent native supervisors; the authority record
// separately persists the exact unfinished generation across controller death.
fn operation_lock(path: &Path, owner: u32) -> Result<fs::File, &'static str> {
    private_lock(path, owner, true)
}

pub(super) fn private_lock(
    path: &Path,
    owner: u32,
    nonblocking: bool,
) -> Result<fs::File, &'static str> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "native_controller_lock_unavailable")?;
    let meta = file
        .metadata()
        .map_err(|_| "native_controller_lock_unavailable")?;
    if !meta.is_file() || meta.uid() != owner || meta.nlink() != 1 || meta.mode() & 0o077 != 0 {
        return Err("native_controller_lock_untrusted");
    }
    let flags = libc::LOCK_EX | if nonblocking { libc::LOCK_NB } else { 0 };
    loop {
        if unsafe { libc::flock(file.as_raw_fd(), flags) } == 0 {
            break;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return Err("native_controller_busy");
        }
    }
    Ok(file)
}

pub(super) fn installed_operation_lock() -> Result<fs::File, &'static str> {
    let path = Path::new(super::plist::INSTALLED_DAEMON).with_file_name("controller.lock");
    super::plist::ancestors_trusted(&ancestor_metas(&path)?)?;
    operation_lock(&path, 0)
}

fn supervise(config: &Path, state: &Path, home: &Path) -> i32 {
    if current_euid() != Some(0) {
        return elevate(&[
            "macos".as_ref(),
            "daemon".as_ref(),
            "supervise".as_ref(),
            "--config".as_ref(),
            config.as_os_str(),
            "--state-dir".as_ref(),
            state.as_os_str(),
            "--home".as_ref(),
            home.as_os_str(),
        ]);
    }
    if is_checkout_build(home) {
        return error_line("checkout_binary_refused");
    }
    let _controller = match installed_operation_lock() {
        Ok(lock) => lock,
        Err(code) => return error_line(code),
    };
    if let Err(code) =
        super::authority::Authority::installed().and_then(|authority| authority.admit(state, true))
    {
        return error_line(code);
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(i64::MAX, |elapsed| {
            elapsed.as_secs().try_into().unwrap_or(i64::MAX)
        });
    let recovery = super::session::recover(state, now, 0, |snapshot| {
        restore_session(state, snapshot, true)
    });
    match recovery {
        Ok(supervisor) => match release_authority(state, None) {
            Ok(()) => serve_socket(config, state, supervisor),
            Err(code) => error_line(code),
        },
        Err(error) => error_line(error),
    }
}

pub(super) fn release_authority(state: &Path, ticket: Option<&str>) -> Result<(), &'static str> {
    super::authority::Authority::installed()?.release(state, ticket)
}

#[cfg(target_os = "macos")]
struct ForegroundResult {
    saved: Supervisor,
    reason: String,
    active_observed: bool,
}

#[cfg(target_os = "macos")]
impl ForegroundResult {
    fn receipt(&self, seconds: i64) -> Json {
        // This is a native diagnostic receipt, not the legacy Python schema.
        Json::object([
            ("schema_version", Json::Int(1)),
            ("kind", Json::String("macos_native_foreground".into())),
            ("seconds", Json::Int(seconds)),
            ("phase", Json::String(self.saved.phase.clone())),
            (
                "result",
                Json::String(
                    self.saved
                        .last_rollback
                        .clone()
                        .unwrap_or_else(|| "rollback_incomplete".into()),
                ),
            ),
            ("reason", Json::String(self.reason.clone())),
            ("active_observed", Json::Bool(self.active_observed)),
            (
                "rollback_checks",
                Json::Array(
                    self.saved
                        .rollback_checks
                        .iter()
                        .cloned()
                        .map(Json::String)
                        .collect(),
                ),
            ),
            ("guarantees_restore_if_watchdog_dies", Json::Bool(false)),
            (
                "guarantees_restore_if_watchdog_and_sampler_die",
                Json::Bool(false),
            ),
        ])
    }

    fn exit(&self) -> i32 {
        foreground_exit(&self.saved, &self.reason)
    }
}

// Keep the real controller and the offline lifecycle on the same path.
// A successful start transfers ownership of the running guard to this loop;
// every terminal tick or stop goes through finish exactly once.
#[cfg(target_os = "macos")]
fn drive_foreground<H, L>(
    host: &mut H,
    mut stopped: impl FnMut() -> bool,
    start: impl FnOnce(&mut H, &mut Supervisor) -> Result<L, &'static str>,
    mut tick: impl FnMut(&mut H, &mut L, &mut Supervisor) -> Result<(), &'static str>,
    mut wait: impl FnMut(),
    finish: impl FnOnce(L, &'static str) -> Result<Supervisor, &'static str>,
) -> Result<ForegroundResult, &'static str> {
    if stopped() {
        return Err("foreground_cancelled");
    }
    let mut supervisor = Supervisor::new(super::phase::PHASE_DIRECT);
    let mut live = start(host, &mut supervisor)?;
    let mut active_observed = supervisor.phase == super::phase::PHASE_ACTIVE;
    let outcome = loop {
        if stopped() {
            break "manual_stop";
        }
        let result = tick(host, &mut live, &mut supervisor);
        active_observed |= supervisor.phase == super::phase::PHASE_ACTIVE;
        if let Err(reason) = result {
            break reason;
        }
        wait();
    };
    let saved = finish(live, outcome)?;
    let reason = saved.result.clone().unwrap_or_else(|| outcome.into());
    Ok(ForegroundResult {
        saved,
        reason,
        active_observed,
    })
}

#[cfg(target_os = "macos")]
pub(super) fn run_foreground(
    state: &Path,
    document: &Json,
    request: &Json,
    accept: bool,
    final_legacy_check: impl Fn() -> Result<(), &'static str>,
) -> Result<i32, &'static str> {
    if !super::live::enabled() {
        return Err("prepare_unavailable");
    }
    let seconds = super::prepare::rollback_window(request)?.ok_or("experimental_timer_required")?;
    let tailscale = first_tailscale();
    if !super::mihomo::trusted_root_executable(Path::new(&tailscale)) {
        return Err("native_tailscale_untrusted");
    }
    STOP.store(false, Ordering::SeqCst);
    unsafe {
        let handler = on_signal as *const () as usize;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
    final_legacy_check()?;
    if STOP.load(Ordering::SeqCst) {
        return Err("foreground_cancelled");
    }
    let mut host = ShellHost::new();
    let result = drive_foreground(
        &mut host,
        || STOP.load(Ordering::SeqCst),
        |host, supervisor| {
            let started = super::live::start(
                state,
                document,
                if accept {
                    super::live::Intent::Acceptance(request)
                } else {
                    super::live::Intent::Manual(request)
                },
                &tailscale,
                host,
                |event| match event {
                    super::live::StartEvent::Staged(_) => {
                        *supervisor = Supervisor::new(super::phase::PHASE_STARTING)
                    }
                    super::live::StartEvent::Restoring(reason) => {
                        *supervisor = Supervisor::new(super::phase::PHASE_NEEDS_ROLLBACK);
                        supervisor.result = Some(reason.into());
                    }
                },
                (
                    || {
                        if STOP.load(Ordering::SeqCst) {
                            return Err("foreground_cancelled");
                        }
                        final_legacy_check()
                    },
                    |pin| restore_session(state, pin, true),
                ),
            );
            // start owns recovery for any partially armed session.
            if started.is_err() {
                release_authority(state, None)?;
            }
            started
        },
        |host, active, supervisor| active.tick(state, supervisor, &tailscale, host),
        || std::thread::sleep(Duration::from_millis(100)),
        |active, outcome| active.finish(state, outcome, |pin| restore_session(state, pin, true)),
    )?;
    let report = result.receipt(seconds);
    let report = dumps(&report, Some(2)).map_err(|_| "foreground_receipt_invalid")?;
    if writeln!(std::io::stdout(), "{report}").is_err() {
        return Err("foreground_receipt_unavailable");
    }
    Ok(result.exit())
}

#[cfg(target_os = "macos")]
fn foreground_exit(saved: &Supervisor, reason: &str) -> i32 {
    i32::from(
        saved.phase != super::phase::PHASE_ROLLED_BACK
            || saved.last_rollback.as_deref() != Some("rollback_restored")
            || !saved.rollback_checks.is_empty()
            || !matches!(reason, "manual_stop" | "rollback_after"),
    )
}

fn serve_socket(config: &Path, state: &Path, mut supervisor: Supervisor) -> i32 {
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
    if listener.set_nonblocking(true).is_err() {
        let _ = fs::remove_file(path);
        return error_line("socket_nonblocking_failed");
    }
    STOP.store(false, Ordering::SeqCst);
    unsafe {
        let handler = on_signal as *const () as usize;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
    let on_boot = read_on_boot(config);
    let mut live: Option<Live> = None;
    let resident_session = super::live::resident_enabled()
        .then(super::power::boot_session)
        .flatten();
    let claimed = (super::live::enabled() || supervisor.boot_rearm_pending)
        && super::session::claim_boot(
            state,
            0,
            super::power::boot_id(),
            on_boot && super::live::boot_enabled(),
            resident_session.as_deref(),
        )
        .unwrap_or_else(|code| {
            let _ = error_line(code);
            false
        });
    if supervisor.boot_rearm_pending {
        // claim_boot consumes the grant before a new boot can begin waiting.
        supervisor.boot_rearm_pending =
            super::session::current(state, 0).is_ok_and(|saved| saved.boot_rearm_pending);
    }
    let supervisor = &Mutex::new(supervisor);
    let mut boot = Boot::new(on_boot, claimed, Instant::now());
    let boot_peer = if boot.waiting() {
        match super::prepare::load_config(config)
            .and_then(|doc| super::prepare::boot_endpoint(&doc))
        {
            Ok(peer) => Some(peer),
            Err(code) => {
                boot.finish_handoff(Some(code));
                None
            }
        }
    } else {
        None
    };
    let initial = status_json(&supervisor.lock().unwrap(), &boot, &LiveStatus::default());
    requests::serve(&listener, initial, |server| {
        let mut retry_at = Instant::now() + Duration::from_secs(20);
        while !STOP.load(Ordering::SeqCst) {
            if let Some(active) = live.as_mut() {
                let Ok(mut guard) = supervisor.lock() else {
                    break;
                };
                if !super::phase::recoverable(&guard.phase) {
                    live.take();
                } else if let Err(outcome) =
                    active.tick(state, &mut guard, &first_tailscale(), &mut ShellHost::new())
                {
                    if let Some(active) = live.take() {
                        let trigger = Some((outcome, active.status()));
                        let saved = during_restore(server, &boot, &guard, trigger, || {
                            active.finish(state, outcome, |pin| restore_session(state, pin, true))
                        });
                        match saved {
                            Ok(saved) => *guard = saved,
                            Err(code) => {
                                let _ = error_line(code);
                            }
                        }
                    }
                }
            }
            if live.is_none() && Instant::now() >= retry_at {
                if let Ok(mut guard) = supervisor.lock() {
                    if guard.phase == super::phase::PHASE_NEEDS_ROLLBACK {
                        let now = super::watch::wall().unwrap_or(i64::MAX);
                        let result = during_restore(server, &boot, &guard, None, || {
                            super::session::recover(state, now, 0, |pin| {
                                restore_session(state, pin, true)
                            })
                        });
                        if let Ok(recovery) = result {
                            *guard = recovery;
                            if let Err(code) = release_authority(state, None) {
                                let _ = error_line(code);
                            }
                        }
                    }
                }
                retry_at = Instant::now() + Duration::from_secs(20);
            }
            publish(server, supervisor, &boot, live.as_ref());
            match server.next() {
                Ok(request) => {
                    let message = &request.message;
                    let response = dispatch_ipc(
                        message,
                        request.uid,
                        supervisor,
                        &mut boot,
                        live.as_ref().map_or_else(LiveStatus::default, Live::status),
                        |guard, boot| stop_with_status(server, boot, guard, state),
                        |guard, boot, action| match action {
                            AdminRequest::Takeover => start_request(
                                config, state, message, guard, &mut live, server, boot,
                            ),
                            AdminRequest::Rearm(_) if live.is_some() => Err("takeover_busy"),
                            AdminRequest::Rearm(cause) => {
                                rearm_request(config, state, guard, cause)
                            }
                        },
                    );
                    publish(server, supervisor, &boot, live.as_ref());
                    request.reply(response);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
            // Process an already queued operator stop before acting on readiness.
            let Some(peer) = boot_peer.filter(|_| boot.waiting()) else {
                continue;
            };
            let window = boot.window;
            let trial_state = state.to_owned();
            if boot.poll(
                Instant::now(),
                move || {
                    let uid = fs::metadata("/dev/console").ok().map(|meta| meta.uid());
                    super::boot::observe(&mut ShellHost::new(), &first_tailscale(), uid)
                        .and_then(|ready| {
                            ready.with_peer(
                                peer,
                                window.remaining(Instant::now()),
                                super::boot::tcp_reachable,
                            )
                        })
                        .and_then(|ready| ready.after_baseline(&trial_state))
                },
                |vpn| connect_tailscale(config, vpn, peer),
            ) {
                let Ok(mut guard) = supervisor.lock() else {
                    break;
                };
                if STOP.load(Ordering::SeqCst) {
                    break;
                }
                let started = super::prepare::load_config(config).and_then(|doc| {
                    begin_live(
                        state,
                        &doc,
                        super::live::Intent::Boot { peer, window },
                        &mut guard,
                        &mut live,
                        server,
                        &mut boot,
                    )
                });
                boot.finish_handoff(started.err());
                drop(guard);
                publish(server, supervisor, &boot, live.as_ref());
                if let Err(code) = started {
                    let _ = error_line(code);
                }
            }
        }
        if let Some(active) = live.take() {
            let pending = Supervisor::new(super::phase::PHASE_NEEDS_ROLLBACK);
            if let Err(code) = during_restore(server, &boot, &pending, None, || {
                active.finish(state, "supervisor_stopping", |pin| {
                    restore_session(state, pin, true)
                })
            }) {
                let _ = error_line(code);
            }
        }
    });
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

fn publish(server: &Server<'_>, supervisor: &Mutex<Supervisor>, boot: &Boot, live: Option<&Live>) {
    let guard = supervisor.lock().unwrap();
    let starting = guard.phase == super::phase::PHASE_STARTING;
    let status = live
        .filter(|_| starting || guard.phase == super::phase::PHASE_ACTIVE)
        .map_or_else(LiveStatus::default, Live::status);
    server.publish(
        status_json(&guard, boot, &status),
        if starting { Gate::Starting } else { Gate::Open },
    );
}

fn authorize(message: &Json, uid: i32) -> Result<&str, &'static str> {
    match ipc_command(message) {
        Some(cmd @ ("status" | "takeover.stop")) => Ok(cmd),
        Some(
            cmd @ ("takeover.start"
            | "boot.rearm"
            | "boot.rearm_after_manual_stop"
            | "boot.cancel_rearm"),
        ) => {
            if uid == 0 {
                Ok(cmd)
            } else {
                Err("not_authorized")
            }
        }
        _ => Err("invalid_command"),
    }
}

fn ipc_command(message: &Json) -> Option<&str> {
    let cmd = object_get(message, "cmd")?.as_str()?;
    let extra_ok = match message.as_object() {
        Some(pairs) => {
            let keys: Vec<&str> = pairs.iter().map(|(key, _)| key.as_str()).collect();
            keys == ["cmd"]
                || (cmd == "takeover.start"
                    && keys.len() == 2
                    && keys.contains(&"cmd")
                    && keys.contains(&"rollback_after_seconds"))
        }
        None => false,
    };
    extra_ok.then_some(cmd)
}

fn stop_with_status(
    server: &Server<'_>,
    boot: &Boot,
    guard: &mut Supervisor,
    state: &Path,
) -> Json {
    if !super::phase::recoverable(&guard.phase) {
        return stop_json(guard, state);
    }
    let prior = guard.clone();
    during_restore(server, boot, &prior, None, || stop_json(guard, state))
}

// Keep recovery on the controller under the existing session locks.
// The reader serves this view until the controller publishes the outcome.
fn during_restore<T>(
    server: &Server<'_>,
    boot: &Boot,
    prior: &Supervisor,
    trigger: Option<(&str, LiveStatus)>,
    restore: impl FnOnce() -> T,
) -> T {
    let mut pending = prior.clone();
    // The first restore has no persisted outcome yet. Expose its cause
    // without advertising a stale child, timer or successful rollback.
    if prior.phase != super::phase::PHASE_NEEDS_ROLLBACK {
        if let Some((outcome, live)) = trigger {
            pending.result = Some(outcome.to_owned());
            pending.health_failure = live.health_failure.map(str::to_owned);
        }
    }
    pending.phase = super::phase::PHASE_NEEDS_ROLLBACK.to_owned();
    server.publish(
        status_json(&pending, boot, &LiveStatus::default()),
        Gate::Restoring,
    );
    restore()
}

enum AdminRequest {
    Takeover,
    Rearm(Option<RearmCause>),
}

fn rearm_request(
    config: &Path,
    state: &Path,
    guard: &mut Supervisor,
    cause: Option<RearmCause>,
) -> Result<&'static str, &'static str> {
    if !super::live::resident_enabled() {
        return Err("resident_required");
    }
    let Some(cause) = cause else {
        super::session::set_rearm(state, 0, guard, None)?;
        return Ok("boot_rearm_cancelled");
    };

    // This daemon may have started with the policy off during installation.
    // Validate the saved policy and current network without staging a takeover.
    let doc = super::prepare::load_config(config)?;
    let takeover = super::prepare::takeover_config(&doc)?;
    if object_get(takeover, "on_boot") != Some(&Json::Bool(true)) {
        return Err("on_boot_disabled");
    }
    if object_get(takeover, "state_dir")
        .and_then(Json::as_str)
        .is_some_and(|dir| Path::new(dir) != state)
    {
        return Err("daemon_state_path_changed");
    }
    let mut host = ShellHost::new();
    let tailscale = first_tailscale();
    super::boot::probe(&mut host, &tailscale)?;
    super::prepare::preflight(&doc, &mut host, &tailscale)?;
    if super::prepare::load_config(config)? != doc {
        return Err("config_changed");
    }
    let boot = super::power::boot_id().ok_or("boot_identity_unavailable")?;
    let session = super::power::boot_session().ok_or("boot_identity_unavailable")?;
    super::session::set_rearm(state, 0, guard, Some((boot, &session, cause)))?;
    Ok("boot_rearmed")
}

fn dispatch_ipc(
    message: &Json,
    uid: i32,
    supervisor: &Mutex<Supervisor>,
    boot: &mut Boot,
    live_status: LiveStatus,
    stop: impl FnOnce(&mut Supervisor, &Boot) -> Json,
    admin: impl FnOnce(&mut Supervisor, &mut Boot, AdminRequest) -> Result<&'static str, &'static str>,
) -> Json {
    let cmd = match authorize(message, uid) {
        Ok(cmd) => cmd,
        Err(code) => return Json::object([("error", Json::String(code.into()))]),
    };
    let Ok(mut guard) = supervisor.lock() else {
        return Json::object([("error", Json::String("internal_error".into()))]);
    };
    let privileged =
        |guard: &mut Supervisor, boot: &mut Boot, action| match admin(guard, boot, action) {
            Ok(result) => Json::object([("result", Json::String(result.into()))]),
            Err(code) => Json::object([("error", Json::String(code.into()))]),
        };
    match cmd {
        "status" => status_json(&guard, boot, &live_status),
        "takeover.stop" => {
            boot.cancel();
            stop(&mut guard, boot)
        }
        "boot.rearm" | "boot.rearm_after_manual_stop" | "boot.cancel_rearm" => {
            if boot.waiting() {
                return Json::object([("error", Json::String("boot_pending".into()))]);
            }
            if super::phase::recoverable(&guard.phase) {
                return Json::object([("error", Json::String("rollback_pending".into()))]);
            }
            let cause = match cmd {
                "boot.rearm" => Some(RearmCause::TailscaleFailure),
                "boot.rearm_after_manual_stop" => Some(RearmCause::ManualStop),
                _ => None,
            };
            privileged(&mut guard, boot, AdminRequest::Rearm(cause))
        }
        "takeover.start" => {
            // A deliberate operator start supersedes pending automatic work.
            boot.cancel();
            let mut mutated = false;
            match guard.start(&mut || mutated = true) {
                Err("prepare_unavailable") => privileged(&mut guard, boot, AdminRequest::Takeover),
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

fn start_request(
    config: &Path,
    state: &Path,
    request: &Json,
    supervisor: &mut Supervisor,
    live: &mut Option<Live>,
    server: &Server<'_>,
    boot: &mut Boot,
) -> Result<&'static str, &'static str> {
    super::prepare::rollback_window(request)?;
    if live.is_some() || supervisor.phase == super::phase::PHASE_STARTING {
        return Err("takeover_starting");
    }
    let document = super::prepare::load_config(config)?;
    let tailscale = first_tailscale();
    if !super::live::enabled() {
        // The default installation still permits only a read-only preview.
        let candidate = super::prepare::preflight(&document, &mut ShellHost::new(), &tailscale)?;
        dumps(&candidate.config, None).map_err(|_| "invalid_candidate_config")?;
        dumps(&candidate.snapshot, None).map_err(|_| "invalid_candidate_snapshot")?;
        return Err("prepare_unavailable");
    }
    begin_live(
        state,
        &document,
        super::live::Intent::Manual(request),
        supervisor,
        live,
        server,
        boot,
    )
}

pub(super) fn validate_mihomo(argv: &[String]) -> Result<(i32, String), &'static str> {
    bounded(argv).map_err(|_| "mihomo_t_failed")
}

fn report_start(
    server: &Server<'_>,
    boot: &mut Boot,
    supervisor: &mut Supervisor,
    event: super::live::StartEvent,
) {
    let mut status = LiveStatus::default();
    let gate = match event {
        super::live::StartEvent::Staged(remaining) => {
            if boot.waiting() {
                boot.finish_handoff(None);
            }
            *supervisor = Supervisor::new(super::phase::PHASE_STARTING);
            status.deadline_remaining = remaining;
            Gate::Starting
        }
        super::live::StartEvent::Restoring(reason) => {
            *supervisor = Supervisor::new(super::phase::PHASE_NEEDS_ROLLBACK);
            supervisor.result = Some(reason.into());
            Gate::Restoring
        }
    };
    server.publish(status_json(supervisor, boot, &status), gate);
}

fn begin_live(
    state: &Path,
    document: &Json,
    intent: super::live::Intent<'_>,
    supervisor: &mut Supervisor,
    live: &mut Option<Live>,
    server: &Server<'_>,
    boot: &mut Boot,
) -> Result<&'static str, &'static str> {
    let tailscale = first_tailscale();
    if !super::mihomo::trusted_root_executable(Path::new(&tailscale)) {
        return Err("native_tailscale_untrusted");
    }
    // Keep the last confirmed phase during preflight. The rollback clock
    // and the starting phase both begin at durable session staging.
    server.publish(
        status_json(supervisor, boot, &LiveStatus::default()),
        Gate::Starting,
    );
    let started = super::live::start(
        state,
        document,
        intent,
        &tailscale,
        &mut ShellHost::new(),
        |event| report_start(server, boot, supervisor, event),
        (|| Ok(()), |pin| restore_session(state, pin, true)),
    );
    match started {
        Ok(started) => {
            *live = Some(started);
            Ok("takeover_starting")
        }
        Err(error) => {
            if let Ok(saved) = super::session::current(state, 0) {
                *supervisor = saved;
            }
            release_authority(state, None)?;
            Err(error)
        }
    }
}

fn status_json(supervisor: &Supervisor, boot: &Boot, live: &LiveStatus) -> Json {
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
        ("on_boot", Json::Bool(boot.on_boot)),
        (
            "resident_enabled",
            Json::Bool(super::live::resident_enabled()),
        ),
        ("boot_waiting", Json::Bool(boot.waiting())),
        (
            "boot_rearm_pending",
            Json::Bool(supervisor.boot_rearm_pending),
        ),
        ("boot_connect", Json::String(boot.connect_status().into())),
        (
            "boot_connect_method",
            boot.connect_method
                .map_or(Json::Null, |m| Json::String(m.into())),
        ),
        (
            "boot_connect_attempts",
            Json::Int(boot.connect_attempts.into()),
        ),
        ("boot_ready_streak", Json::Int(boot.ready_streak.into())),
        (
            "boot_reason",
            boot.reason
                .map_or(Json::Null, |reason| Json::String(reason.into())),
        ),
        ("failures", Json::Int(live.failures)),
        (
            "last_health_failure",
            live.health_failure
                .or(supervisor.health_failure.as_deref())
                .map_or(Json::Null, |reason| Json::String(reason.into())),
        ),
        (
            "rollback_checks",
            Json::Array(
                supervisor
                    .rollback_checks
                    .iter()
                    .cloned()
                    .map(Json::String)
                    .collect(),
            ),
        ),
        ("mihomo_pid", live.pid.map_or(Json::Null, Json::Int)),
        (
            "rollback_after_remaining_seconds",
            live.deadline_remaining.map_or(Json::Null, Json::Int),
        ),
        (
            "last_rollback_result",
            supervisor
                .last_rollback
                .clone()
                .map_or(Json::Null, Json::String),
        ),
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

fn restore_session(state: &Path, snapshot: &str, await_tailnet: bool) -> super::rollback::Outcome {
    match rollback_snapshot(
        state,
        &mut ShellHost::new(),
        &first_tailscale(),
        Some(snapshot),
        await_tailnet,
    ) {
        Ok(report) => report.into(),
        Err(err) => super::rollback::Outcome {
            result: format!("rollback_error:{}", err.code),
            checks: vec![err.code],
        },
    }
}

fn stop_json(supervisor: &mut Supervisor, state: &Path) -> Json {
    // A plain status-only stop has no native session to release.
    let had_session = super::phase::recoverable(&supervisor.phase);
    match super::session::stop(state, 0, supervisor, |snapshot| {
        restore_session(state, snapshot, false)
    }) {
        Ok(result) => match if had_session || supervisor.phase == super::phase::PHASE_ROLLED_BACK {
            release_authority(state, None)
        } else {
            Ok(())
        } {
            Ok(()) => Json::object([
                ("result", Json::String(result)),
                ("reason", Json::String("manual_stop".into())),
            ]),
            Err(code) => Json::object([("error", Json::String(code.into()))]),
        },
        Err(code) => Json::object([("error", Json::String(code.into()))]),
    }
}

// Separate from Host::mutate: neither manual takeover nor rollback can
// start a VPN. The probe alone cannot authorize a command as root.
fn connect_tailscale(
    config: &Path,
    vpn: &super::allow::BootVpn,
    peer: std::net::SocketAddr,
) -> Result<Option<std::process::Child>, &'static str> {
    if super::prepare::boot_endpoint(&super::prepare::load_config(config)?)? != peer {
        return Err("boot_endpoint_changed");
    }
    if !super::live::boot_enabled() || STOP.load(Ordering::SeqCst) {
        return Err("boot_cancelled");
    }
    if !super::mihomo::trusted_root_executable(Path::new(&first_tailscale())) {
        return Err("native_tailscale_untrusted");
    }
    let argv: Vec<_> = vpn.start_command().into_iter().map(str::to_owned).collect();
    if !trusted_tailscale_invocation(&argv) {
        return Err("native_tailscale_untrusted");
    }
    if vpn.method() == "tailscale_up" {
        // Spawn only on the IPC thread, then poll without blocking stop/status.
        return tool_command(&argv)
            .map_err(|_| "tailscale_connect_failed")?
            .spawn()
            .map(Some)
            .map_err(|_| "tailscale_connect_failed");
    }
    match bounded_until(&argv, Duration::from_secs(2)) {
        Ok((0, _)) => Ok(None),
        _ => Err("tailscale_connect_failed"),
    }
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
    super::allow::TAILSCALE_CANDIDATES
        .iter()
        .copied()
        .find(|path| super::mihomo::trusted_root_executable(Path::new(path)))
        .unwrap_or(super::allow::TAILSCALE_CANDIDATES[0])
        .to_owned()
}

fn trusted_tailscale_invocation(argv: &[String]) -> bool {
    argv.first().is_none_or(|path| {
        !super::allow::TAILSCALE_CANDIDATES.contains(&path.as_str())
            || super::mihomo::trusted_root_executable(Path::new(path))
    })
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
        if !read_allowed(argv) || !trusted_tailscale_invocation(argv) {
            return Err(super::trust::TakeoverError::new("tool_missing"));
        }
        bounded(argv)
    }

    fn mutate(&mut self, argv: &[String]) -> Result<(), super::trust::TakeoverError> {
        let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
        if !super::allow::mutating_allowlisted(&refs, None) || !trusted_tailscale_invocation(argv) {
            return Err(super::trust::TakeoverError::new("mutation_not_allowlisted"));
        }
        let (code, _) = bounded(argv)?;
        if code != 0 {
            return Err(super::trust::TakeoverError::new("mutation_failed"));
        }
        Ok(())
    }

    fn signal_owned_session(
        &mut self,
        pid: i32,
        signal: i32,
    ) -> Result<(), super::trust::TakeoverError> {
        if pid <= 1 || signal != libc::SIGTERM {
            return Err(super::trust::TakeoverError::new(
                "owner_signal_not_allowlisted",
            ));
        }
        // The process must have been launched in its own session. Never signal
        // our session, a generic user process group or a system-wide group.
        let sent = unsafe {
            libc::getpgid(pid) == pid && libc::getsid(pid) == pid && libc::kill(-pid, signal) == 0
        };
        if sent {
            Ok(())
        } else {
            Err(super::trust::TakeoverError::new("owner_signal_failed"))
        }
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
        [a, b, c, d] if a == "/usr/sbin/netstat" && b == "-rn" && c == "-f" && d == "inet"
    ) || matches!(
        argv,
        [a, b] if a == "/usr/sbin/scutil" && (b == "--dns" || b == "--proxy")
    ) || matches!(
        argv,
        [a, b] if a == "/usr/sbin/networksetup" && matches!(b.as_str(), "-listallnetworkservices" | "-listnetworkserviceorder")
    ) || matches!(
        argv,
        [a, b, device, option] if a == "/usr/sbin/ipconfig" && b == "getoption"
            && super::rollback::wifi::device_name(device)
            && matches!(option.as_str(), "router" | "domain_name_server")
    ) || matches!(
        argv,
        [a, b, service] if a == "/usr/sbin/networksetup" && (b == "-getdnsservers" || super::preflight_snapshot::PROXY_READS.contains(&b.as_str()))
            && super::allow::service_name_ok(service)
    ) || matches!(
        argv,
        [a, b, c] if super::allow::TAILSCALE_CANDIDATES.contains(&a.as_str()) && ((b == "debug" && c == "prefs") || (b == "status" && c == "--json"))
    ) || matches!(
        argv,
        [a, b, c] if a == "/usr/sbin/scutil" && b == "--nc" && c == "list"
    ) || matches!(
        argv,
        [a, b, c] if a == "/bin/ps" && b == "-axo" && (c == "pid=,comm=" || c == "uid=,comm=")
    ) || matches!(
        argv,
        [a, b, pid, c, fields] if a == "/bin/ps" && b == "-p" && c == "-o" && matches!(fields.as_str(), "uid=,lstart=,args=" | "state=,uid=,lstart=,args=") && pid.parse::<i32>().is_ok_and(|pid| pid > 1)
    )
}

const COMMAND_OUTPUT_LIMIT: usize = 1024 * 1024;

fn bounded(argv: &[String]) -> Result<(i32, String), super::trust::TakeoverError> {
    bounded_until(argv, Duration::from_secs(10))
}

// The supervisor only needs the status code. Keep credentials, proxy settings,
// curlrc, redirects and the response body out of the privileged probe.
pub(super) fn start_ipv4_https() -> std::io::Result<std::process::Child> {
    let argv = [
        "/usr/bin/curl",
        "-q",
        "-4",
        "--noproxy",
        "*",
        "--max-time",
        "5",
        "--silent",
        "--output",
        "/dev/null",
        "--write-out",
        "%{http_code}",
        "https://www.cloudflare.com/cdn-cgi/trace",
    ]
    .map(String::from);
    tool_command(&argv)
        .map_err(|_| std::io::Error::other("invalid probe command"))?
        .stdout(std::process::Stdio::piped())
        .spawn()
}

fn tool_command(argv: &[String]) -> Result<Command, super::trust::TakeoverError> {
    use super::trust::TakeoverError;
    if argv.is_empty() || is_checkout_build(Path::new(&argv[0])) {
        return Err(TakeoverError::new("checkout_binary_refused"));
    }
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..])
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .process_group(0)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    Ok(cmd)
}

fn bounded_until(
    argv: &[String],
    timeout: Duration,
) -> Result<(i32, String), super::trust::TakeoverError> {
    bounded_output(argv, timeout, COMMAND_OUTPUT_LIMIT)
}

pub(crate) fn bounded_output(
    argv: &[String],
    timeout: Duration,
    limit: usize,
) -> Result<(i32, String), super::trust::TakeoverError> {
    bounded_capture(argv, timeout, limit, false).map(|(code, out, _)| (code, out))
}

/// Capture diagnostics only for probes where a clean miss is meaningful.
/// Never mix stderr with the protocol on stdout.
pub(super) fn bounded_capture(
    argv: &[String],
    timeout: Duration,
    limit: usize,
    diagnostics: bool,
) -> Result<(i32, String, String), super::trust::TakeoverError> {
    use super::trust::TakeoverError;
    use std::io::ErrorKind;
    use std::os::unix::io::AsRawFd;
    let mut command = tool_command(argv)?;
    if diagnostics {
        command.stderr(std::process::Stdio::piped());
    }
    let mut child = command
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|err| {
            TakeoverError::new(if err.kind() == ErrorKind::PermissionDenied {
                "permission_denied"
            } else {
                "tool_missing"
            })
        })?;
    let mut finished = None;
    let result = (|| {
        let unavailable = || TakeoverError::new("output_unavailable");
        let stdout = child.stdout.take().ok_or_else(unavailable)?;
        let stderr = child.stderr.take();
        let mut pipes = vec![(
            stdout.as_raw_fd(),
            Box::new(stdout) as Box<dyn Read>,
            Vec::new(),
            false,
        )];
        if let Some(pipe) = stderr {
            pipes.push((pipe.as_raw_fd(), Box::new(pipe), Vec::new(), false));
        }
        for (fd, ..) in &pipes {
            let flags = unsafe { libc::fcntl(*fd, libc::F_GETFL) };
            if flags < 0 || unsafe { libc::fcntl(*fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
            {
                return Err(unavailable());
            }
        }
        let started = Instant::now();
        let mut buf = [0; 8192];
        loop {
            if started.elapsed() >= timeout {
                return Err(TakeoverError::new("timeout"));
            }
            if finished.is_none() {
                finished = child
                    .try_wait()
                    .map_err(|_| TakeoverError::new("tool_wait_failed"))?;
            }
            let mut received = false;
            for (_, pipe, bytes, eof) in &mut pipes {
                if *eof {
                    continue;
                }
                match pipe.read(&mut buf) {
                    Ok(0) => *eof = true,
                    Ok(n) => {
                        if bytes.len().saturating_add(n) > limit {
                            return Err(TakeoverError::new("output_too_large"));
                        }
                        bytes.extend_from_slice(&buf[..n]);
                        received = true;
                    }
                    Err(e)
                        if matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock) => {}
                    Err(_) => return Err(unavailable()),
                }
            }
            if received {
                continue;
            }
            if let Some(status) = finished.filter(|_| pipes.iter().all(|p| p.3)) {
                let mut text = pipes.into_iter().map(|(_, _, bytes, _)| {
                    String::from_utf8(bytes).map_err(|_| TakeoverError::new("invalid_text"))
                });
                return Ok((
                    status.code().unwrap_or(1),
                    text.next().ok_or_else(unavailable)??,
                    text.next().transpose()?.unwrap_or_default(),
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    })();
    // Do not wait for a reader thread or a pipe held by descendants. Only
    // signal a still-unreaped direct child's group, never a recycled id.
    if result.is_err() && finished.is_none() {
        terminate_command(child);
    }
    result
}

pub(super) fn terminate_command(mut child: std::process::Child) {
    let pid = child.id() as libc::pid_t;
    if pid > 1 && unsafe { libc::getpgid(pid) } == pid {
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    let _ = child.kill();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

pub(super) fn rollback_command(state: &Path) -> i32 {
    if !state.is_absolute() || is_checkout_build(state) {
        return error_line("unsafe_path_component");
    }
    if current_euid() != Some(0) {
        return elevate(&[
            "macos".as_ref(),
            "rollback".as_ref(),
            "--state-dir".as_ref(),
            state.as_os_str(),
        ]);
    }
    let authority = match super::authority::Authority::installed() {
        Ok(value) => value,
        Err(code) => return error_line(code),
    };
    match authority.manual_rollback(
        state,
        || rollback(state, &mut ShellHost::new(), &first_tailscale()),
        |pin| {
            rollback_snapshot(
                state,
                &mut ShellHost::new(),
                &first_tailscale(),
                Some(pin),
                true,
            )
        },
    ) {
        Ok(report) => {
            emit_report(&report);
            if report.result == "rollback_restored" {
                0
            } else {
                operator_step()
            }
        }
        Err(error) => {
            error_line(&error.code);
            operator_step()
        }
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

pub(super) fn collector_can_lock(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    let kind = meta.file_type();
    if kind.is_symlink() || !kind.is_dir() {
        return false;
    }
    current_euid() == Some(meta.uid()) && meta.mode() & 0o077 == 0
}

pub(crate) fn collector_state_dir(preferred: &Path) -> Result<PathBuf, &'static str> {
    if collector_can_lock(preferred) {
        return Ok(preferred.to_path_buf());
    }
    let name = preferred
        .file_name()
        .and_then(|part| part.to_str())
        .unwrap_or("nmd");
    let sibling = preferred
        .parent()
        .unwrap_or_else(|| Path::new("/"))
        .join(format!("{name}-user"));
    if preferred.exists() && sibling.exists() && !collector_can_lock(&sibling) {
        return Err("collector_state_unusable");
    }
    Ok(sibling)
}

fn collector_needs_restart(
    previous: &mut Option<std::time::SystemTime>,
    observed: Option<std::time::SystemTime>,
    worker_exited: bool,
) -> bool {
    if *previous == observed {
        // A busy SQLite lock can clear without any config edit. Reuse
        // the supervisor poll interval as backoff, never overlap workers.
        return worker_exited && observed.is_some();
    }
    *previous = observed;
    true
}

fn supervise_collector(
    monitor: PathBuf,
    state: PathBuf,
    scripts: PathBuf,
    stop: &'static AtomicBool,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut seen = None;
        let mut worker: Option<(std::sync::Arc<AtomicBool>, std::thread::JoinHandle<()>)> = None;
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let observed = fs::metadata(&monitor).and_then(|meta| meta.modified()).ok();
            if collector_needs_restart(
                &mut seen,
                observed,
                worker.as_ref().is_some_and(|(_, job)| job.is_finished()),
            ) && !is_checkout_build(&monitor)
            {
                if let Some((flag, handle)) = worker.take() {
                    flag.store(true, Ordering::SeqCst);
                    let _ = handle.join();
                }
                if let Ok(loaded) = crate::configcheck::load_normalized(&monitor) {
                    let flag = std::sync::Arc::new(AtomicBool::new(false));
                    let collect_stop = std::sync::Arc::clone(&flag);
                    let collect_state = state.clone();
                    let collect_scripts = scripts.clone();
                    let handle = std::thread::spawn(move || {
                        if let Err(err) = crate::collect::collect(
                            &loaded,
                            &collect_state,
                            false,
                            None,
                            &collect_scripts,
                            &collect_stop,
                        ) {
                            let reason = match err {
                                crate::output::Fail::Diagnostic { detail, .. }
                                    if detail == "collector_already_running" =>
                                {
                                    "collector_already_running"
                                }
                                _ => "collector_failed",
                            };
                            error_line(reason);
                        }
                    });
                    worker = Some((flag, handle));
                }
            }
            for _ in 0..15 {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
        if let Some((flag, handle)) = worker {
            flag.store(true, Ordering::SeqCst);
            let _ = handle.join();
        }
    })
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
    let Ok(state) = collector_state_dir(&state) else {
        return error_line("collector_state_unusable");
    };
    let monitor = crate::managed::read_setting(home, "configDir")
        .ok()
        .map(|dir| PathBuf::from(dir.trim()).join("monitor.json"));
    STOP.store(false, Ordering::SeqCst);
    unsafe {
        let handler = on_signal as *const () as usize;
        libc::signal(libc::SIGINT, handler);
        libc::signal(libc::SIGTERM, handler);
    }
    let collector = monitor.clone().map(|monitor_path| {
        supervise_collector(monitor_path, state.clone(), home.join("scripts"), &STOP)
    });
    let mut panel = crate::panel::Panel::new(
        state,
        None,
        monitor,
        None,
        home.join("scripts"),
        home.join("web"),
    );
    panel = panel.with_daemon(PathBuf::from(SOCKET_PATH), config.to_path_buf());
    let code = match crate::panel::serve(panel, port as u16, &STOP) {
        Ok(()) => 0,
        Err(err) => err.render(),
    };
    STOP.store(true, Ordering::SeqCst);
    if let Some(collector) = collector {
        let _ = collector.join();
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_readback_allows_only_the_two_dhcp_queries_on_en_devices() {
        let allowed =
            |args: &[&str]| read_allowed(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert!(allowed(&[
            "/usr/sbin/networksetup",
            "-listnetworkserviceorder"
        ]));
        for key in ["router", "domain_name_server"] {
            assert!(allowed(&["/usr/sbin/ipconfig", "getoption", "en12", key]));
        }
        for args in [
            ["/usr/sbin/ipconfig", "getoption", "utun4", "router"],
            ["/usr/sbin/ipconfig", "getoption", "en0/1", "router"],
            ["/usr/sbin/ipconfig", "getoption", "en0", "host_name"],
            ["/usr/sbin/ipconfig", "set", "en0", "DHCP"],
            ["/tmp/ipconfig", "getoption", "en0", "router"],
        ] {
            assert!(!allowed(&args));
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn isolated_foreground_lifecycle_uses_exact_session_and_finish_contract() {
        use super::super::{phase, session};
        use std::cell::Cell;
        const PIN: &str = "pre-start-20261225T000000Z.json";
        const TICKET: &str = "1234567890abcdef1234567890abcdef";
        for (reason, active, restore_result, early_guard, expected) in [
            ("manual_stop", false, "rollback_restored", false, 0),
            ("manual_stop", true, "rollback_restored", false, 0),
            ("rollback_after", true, "rollback_restored", false, 0),
            ("ready_timeout", false, "rollback_restored", false, 1),
            ("critical_failures", true, "rollback_restored", false, 1),
            ("wake_restore", true, "rollback_restored", false, 1),
            ("watchdog_channel_lost", true, "rollback_restored", true, 1),
            ("manual_stop", true, "rollback_incomplete", false, 1),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let state = temp.path().canonicalize().unwrap();
            fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
            let owner = current_euid().unwrap();
            let snapshot = parse_json(r#"{"schema_version":1,"kind":"macos_pre_start_snapshot","tailscale":{"prefs":{}},"dns":{"services":[]}}"#, true).unwrap();
            let tick_count = Cell::new(0);
            let restores = Cell::new(0);
            let finishes = Cell::new(0);
            let restore = |pin: &str| {
                assert_eq!(pin, PIN);
                restores.set(restores.get() + 1);
                super::super::rollback::Outcome {
                    result: restore_result.into(),
                    checks: if restore_result == "rollback_restored" {
                        vec![]
                    } else {
                        vec!["prefs_unreadable".into()]
                    },
                }
            };
            let result = drive_foreground(
                &mut (),
                || reason == "manual_stop" && tick_count.get() == 1,
                |_, supervisor| {
                    session::stage_start_kind(
                        &state,
                        owner,
                        TICKET,
                        PIN,
                        &snapshot,
                        Some(100),
                        true,
                    )?;
                    session::commit_start(&state, owner, TICKET, || Some(1), || Ok(()), || ())?;
                    *supervisor = session::current(&state, owner)?;
                    assert_eq!(supervisor.phase, phase::PHASE_STARTING);
                    Ok(())
                },
                |_, _, supervisor| {
                    tick_count.set(tick_count.get() + 1);
                    if active {
                        *supervisor = session::mark_active(&state, owner, TICKET)?;
                    }
                    if early_guard {
                        session::watch_restore(
                            &state,
                            owner,
                            TICKET,
                            "watchdog_stuck",
                            None,
                            restore,
                        )?;
                    }
                    if reason == "manual_stop" {
                        Ok(())
                    } else {
                        Err(reason)
                    }
                },
                || assert_eq!(reason, "manual_stop"),
                |_, outcome| {
                    finishes.set(finishes.get() + 1);
                    Ok(
                        session::watch_restore(&state, owner, TICKET, outcome, None, restore)?
                            .unwrap_or(session::current(&state, owner)?),
                    )
                },
            )
            .unwrap();
            assert_eq!(restores.get(), 1);
            assert_eq!(finishes.get(), 1);
            let expected_reason = if early_guard {
                "watchdog_stuck"
            } else {
                reason
            };
            assert_eq!(result.reason, expected_reason);
            assert_eq!(
                session::watch_outcome(
                    &state,
                    owner,
                    "00000000000000000000000000000000",
                    Some(PIN)
                ),
                Err("watch_session_changed")
            );
            assert_eq!(result.active_observed, active);
            assert_eq!(result.exit(), expected);
            let receipt = result.receipt(120);
            assert_eq!(
                object_get(&receipt, "active_observed"),
                Some(&Json::Bool(active))
            );
            assert_eq!(
                object_get(&receipt, "reason").and_then(Json::as_str),
                Some(expected_reason)
            );
            assert_eq!(
                object_get(&receipt, "result").and_then(Json::as_str),
                Some(restore_result)
            );
            assert_eq!(
                object_get(&receipt, "rollback_checks")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .len(),
                usize::from(restore_result != "rollback_restored")
            );
            if restore_result != "rollback_restored" {
                assert_eq!(
                    session::stage_start_kind(
                        &state,
                        owner,
                        TICKET,
                        PIN,
                        &snapshot,
                        Some(100),
                        true
                    ),
                    Err("rollback_pending")
                );
            }
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn foreground_cancellation_or_refused_start_never_ticks_or_finishes() {
        for cancelled in [true, false] {
            let started = std::cell::Cell::new(0usize);
            let result = drive_foreground(
                &mut (),
                || cancelled,
                |_, _| {
                    started.set(1);
                    Err::<(), _>("preflight_failed")
                },
                |_, _, _| panic!("tick without successful start"),
                || panic!("wait without successful start"),
                |_, _| panic!("finish without successful start"),
            );
            assert_eq!(
                result.err(),
                Some(if cancelled {
                    "foreground_cancelled"
                } else {
                    "preflight_failed"
                })
            );
            assert_eq!(started.get(), usize::from(!cancelled));
        }
    }

    #[test]
    fn native_controller_lock_excludes_other_state_and_rejects_aliases() {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("nmd-operation-lock-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("controller.lock");
        let uid = unsafe { libc::geteuid() };
        let first = operation_lock(&path, uid).unwrap();
        assert_eq!(
            operation_lock(&path, uid).err(),
            Some("native_controller_busy")
        );
        drop(first);
        drop(operation_lock(&path, uid).unwrap());
        let alias = dir.join("alias");
        symlink(&path, &alias).unwrap();
        assert!(operation_lock(&alias, uid).is_err());
        fs::remove_file(&alias).unwrap();
        fs::hard_link(&path, &alias).unwrap();
        assert_eq!(
            operation_lock(&path, uid).err(),
            Some("native_controller_lock_untrusted")
        );
        fs::remove_file(&alias).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            operation_lock(&path, uid).err(),
            Some("native_controller_lock_untrusted")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn installed_rollback_accepts_only_an_explicit_state_argument() {
        let args = |words: &[&str]| words.iter().map(OsString::from).collect::<Vec<_>>();
        assert!(matches!(
            parse_command(&args(&["macos", "rollback", "--state-dir", "/path with spaces"])),
            Some(CommandKind::Rollback { state }) if state == Path::new("/path with spaces")
        ));
        for invalid in [
            vec!["macos", "rollback"],
            vec!["macos", "rollback", "--home", "/"],
            vec![
                "macos",
                "rollback",
                "--state-dir",
                "/a",
                "--state-dir",
                "/b",
            ],
        ] {
            assert!(parse_command(&args(&invalid)).is_none());
        }
    }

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

    #[test]
    fn a_large_stdout_is_read_while_the_child_is_still_running() {
        let (code, text) = bounded(&[
            "/usr/bin/awk".into(),
            "BEGIN { for (i=0;i<200000;i++) printf \"a\" }".into(),
        ])
        .unwrap();
        assert_eq!(code, 0);
        assert_eq!(text.len(), 200_000);
    }

    #[test]
    fn bounded_child_times_out_if_a_descendant_retains_stdout() {
        let before = Instant::now();
        let result = bounded_until(
            &["/bin/sh".into(), "-c".into(), "/bin/sleep 4 &".into()],
            Duration::from_millis(500),
        );
        assert_eq!(result.unwrap_err().code, "timeout");
        assert!(before.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_group_writable_takeover_directory_uses_the_user_sibling() {
        let root = private_dir("collector");
        let preferred = root.join("state");
        fs::create_dir(&preferred).unwrap();
        let mut mode = fs::metadata(&preferred).unwrap().permissions();
        mode.set_mode(0o770);
        fs::set_permissions(&preferred, mode).unwrap();
        let chosen = collector_state_dir(&preferred).unwrap();
        assert_eq!(chosen, root.join("state-user"));
        let file = root.join("not-dir");
        fs::write(&file, b"x").unwrap();
        assert_eq!(
            collector_state_dir(&file).unwrap(),
            root.join("not-dir-user")
        );
        fs::create_dir(&chosen).unwrap();
        let mut sibling_mode = fs::metadata(&chosen).unwrap().permissions();
        sibling_mode.set_mode(0o770);
        fs::set_permissions(&chosen, sibling_mode).unwrap();
        assert_eq!(
            collector_state_dir(&preferred).unwrap_err(),
            "collector_state_unusable"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn config_mtime_changes_restart_collection() {
        let mut seen = None;
        assert!(!collector_needs_restart(&mut seen, None, false));
        let stamp = std::time::SystemTime::UNIX_EPOCH;
        assert!(collector_needs_restart(&mut seen, Some(stamp), false));
        assert!(!collector_needs_restart(&mut seen, Some(stamp), false));
        assert!(collector_needs_restart(&mut seen, Some(stamp), true));
        assert!(collector_needs_restart(&mut seen, None, false));
    }

    #[test]
    fn the_installed_dashboard_talks_to_the_daemon_socket() {
        let root = private_dir("dash");
        let sock = root.join("daemon.sock");
        let config = root.join("daemon.json");
        fs::write(
            &config,
            r#"{"schema_version":1,"dashboard":{"port":8765},"takeover":{"inputs":{"proxy_name":"VPS","server":"203.0.113.20","port":1080},"profile":null,"on_boot":true,"check_interval_seconds":20,"critical_failures":3,"mihomo_path":null,"state_dir":null}}"#,
        )
        .unwrap();
        let mut file_mode = fs::metadata(&config).unwrap().permissions();
        file_mode.set_mode(0o600);
        fs::set_permissions(&config, file_mode).unwrap();
        let before = fs::read(&config).unwrap();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let listen_stop = std::sync::Arc::clone(&stop);
        let incoming = std::os::unix::net::UnixListener::bind(&sock).unwrap();
        incoming.set_nonblocking(true).unwrap();
        let listener = std::thread::spawn(move || {
            while !listen_stop.load(Ordering::SeqCst) {
                match incoming.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        // Stream reads are not message boundaries. If we close
                        // with the terminating newline still unread, Linux may
                        // reset the socket and discard a valid reply.
                        use std::io::{BufRead, BufReader};
                        let mut line = Vec::new();
                        let frame =
                            BufReader::new((&mut stream).take(4097)).read_until(b'\n', &mut line);
                        if frame.is_err() || line.len() > 4096 || line.last() != Some(&b'\n') {
                            continue;
                        }
                        let text = String::from_utf8_lossy(&line);
                        let reply = if text.contains("takeover.stop") {
                            "{\"result\": \"not_active\", \"reason\": \"manual_stop\"}\n"
                        } else {
                            "{\"schema_version\": 1, \"takeover_active\": false, \"phase\": \"direct\", \"on_boot\": false}\n"
                        };
                        let _ = stream.write_all(reply.as_bytes());
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(20)),
                }
            }
        });
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let panel = crate::panel::Panel::new(
            root.join("missing"),
            None,
            None,
            None,
            root.join("no-python-scripts"),
            repo.join("web"),
        )
        .with_daemon(sock, config.clone());
        let running = crate::panel::spawn(panel, 0).unwrap();
        let (status, caps) = http(running.port, "GET", "/api/capabilities", None);
        assert_eq!(status, 200, "{caps}");
        assert!(caps.contains("\"daemon\": true"), "{caps}");
        let (status, body) = http(running.port, "GET", "/api/daemon/status", None);
        assert_eq!(status, 200, "{body}");
        assert!(body.contains("\"phase\": \"direct\""), "{body}");
        let (status, body) = http(
            running.port,
            "POST",
            "/api/daemon/takeover/stop",
            Some("{}"),
        );
        assert_eq!(status, 200, "{body}");
        assert!(body.contains("stop_requested"), "{body}");
        let (status, body) = http(running.port, "GET", "/api/daemon/exits", None);
        assert_eq!(status, 200, "{body}");
        assert!(
            body.contains("tailscale_missing") || body.contains("availability"),
            "{body}"
        );
        let (status, body) = http(
            running.port,
            "POST",
            "/api/daemon/takeover/exit",
            Some("{\"server\":\"8.8.8.8\",\"port\":1080}"),
        );
        assert_eq!(status, 409, "{body}");
        assert_eq!(fs::read(&config).unwrap(), before);
        let (status, body) = http(
            running.port,
            "POST",
            "/api/daemon/takeover/exit",
            Some(r#"{"server":"100.64.1.3","port":1081}"#),
        );
        assert_eq!(status, 200, "{body}");
        let reply = parse_json(&body, true).unwrap();
        assert_eq!(
            object_get(&reply, "takeover_started"),
            Some(&Json::Bool(false))
        );
        assert_eq!(object_get(&reply, "on_boot"), Some(&Json::Bool(true)));
        let after = parse_json(&fs::read_to_string(&config).unwrap(), true).unwrap();
        let inputs = object_get(object_get(&after, "takeover").unwrap(), "inputs").unwrap();
        assert_eq!(
            object_get(inputs, "server").and_then(Json::as_str),
            Some("100.64.1.3")
        );
        assert_eq!(
            object_get(inputs, "proxy_name").and_then(Json::as_str),
            Some("VPS")
        );
        assert_eq!(
            object_get(object_get(&after, "takeover").unwrap(), "on_boot"),
            Some(&Json::Bool(true))
        );
        let saved = fs::read(&config).unwrap();
        let backup = root.join("saved.json");
        fs::rename(&config, &backup).unwrap();
        std::os::unix::fs::symlink(&backup, &config).unwrap();
        let (status, body) = http(
            running.port,
            "POST",
            "/api/daemon/takeover/exit",
            Some(r#"{"server":"100.64.1.4","port":1080}"#),
        );
        assert_eq!(status, 409, "{body}");
        assert!(config.is_symlink());
        assert_eq!(fs::read(&backup).unwrap(), saved);
        drop(running);
        stop.store(true, Ordering::SeqCst);
        let _ = listener.join();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ipc_only_runs_readonly_prepare_for_an_authorized_start_and_never_starts() {
        use super::super::phase::{PHASE_DIRECT, PHASE_NEEDS_ROLLBACK};
        let request = Json::object([("cmd", Json::String("takeover.start".into()))]);
        let direct = Mutex::new(Supervisor::new(PHASE_DIRECT));
        let pending = Mutex::new(Supervisor::new(PHASE_NEEDS_ROLLBACK));
        for (uid, supervisor, error) in [
            (501, &direct, "not_authorized"),
            (0, &pending, "rollback_pending"),
        ] {
            let reply = dispatch_ipc(
                &request,
                uid,
                supervisor,
                &mut Boot::new(false, false, Instant::now()),
                LiveStatus::default(),
                |_, _| panic!("unexpected stop"),
                |_, _, _| panic!("start gate bypassed"),
            );
            assert_eq!(
                object_get(&reply, "error").and_then(Json::as_str),
                Some(error)
            );
        }
        for (result, error) in [
            (Err("preflight_dirty_dns"), "preflight_dirty_dns"),
            (Err("prepare_unavailable"), "prepare_unavailable"),
        ] {
            let reply = dispatch_ipc(
                &request,
                0,
                &direct,
                &mut Boot::new(false, false, Instant::now()),
                LiveStatus::default(),
                |_, _| panic!("unexpected stop"),
                |_, _, _| result,
            );
            assert_eq!(
                object_get(&reply, "error").and_then(Json::as_str),
                Some(error)
            );
            assert_eq!(direct.lock().unwrap().phase, PHASE_DIRECT);
        }
    }

    #[test]
    fn ipc_waits_for_a_fragmented_request_on_a_nonblocking_socket() {
        let (server, mut client) = UnixStream::pair().unwrap();
        server.set_nonblocking(true).unwrap();
        client.write_all(br#"{"cmd":"sta"#).unwrap();
        std::thread::scope(|scope| {
            let peer = scope.spawn(move || {
                std::thread::sleep(Duration::from_millis(30));
                client.write_all(b"tus\"}\n").unwrap();
                client
                    .set_read_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                let mut reply = String::new();
                client.read_to_string(&mut reply).unwrap();
                reply
            });
            let mut server = server;
            let message = requests::read_frame(&mut server).unwrap();
            assert_eq!(ipc_command(&message), Some("status"));
            requests::reply(server, Json::Bool(true));
            assert_eq!(peer.join().unwrap(), "true\n");
        });
    }

    #[test]
    fn blocked_start_serves_complete_status_without_the_supervisor_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("start.sock");
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut previous = Supervisor::new(super::super::phase::PHASE_ROLLED_BACK);
        previous.finish("manual_stop", "rollback_restored");
        let supervisor = Mutex::new(previous);
        let mut boot = Boot::new(true, true, Instant::now());
        boot.ready_streak = 3;
        let mut guard = supervisor.lock().unwrap();
        let preflight = status_json(&guard, &boot, &LiveStatus::default());
        let request = |cmd: &str| {
            super::super::ipc::call(
                &path,
                &Json::object([("cmd", Json::String(cmd.into()))]),
                Duration::from_millis(1500),
            )
            .unwrap()
        };
        requests::serve(&listener, preflight.clone(), |server| {
            // Neither preflight nor readiness can finish until we get replies.
            assert_eq!(request("status"), preflight);
            report_start(
                server,
                &mut boot,
                &mut guard,
                super::super::live::StartEvent::Staged(None),
            );
            let reply = request("status");
            assert_eq!(reply, status_json(&guard, &boot, &LiveStatus::default()));
            assert_eq!(
                object_get(&reply, "phase").and_then(Json::as_str),
                Some("starting")
            );
            for k in ["boot_waiting", "takeover_active", "boot_rearm_pending"] {
                assert_eq!(object_get(&reply, k), Some(&Json::Bool(false)));
            }
            for k in [
                "result",
                "last_rollback_result",
                "mihomo_pid",
                "boot_reason",
            ] {
                assert_eq!(object_get(&reply, k), Some(&Json::Null));
            }
            let denied = if current_euid() == Some(0) {
                "takeover_starting"
            } else {
                "not_authorized"
            };
            assert_eq!(
                object_get(&request("takeover.start"), "error").and_then(Json::as_str),
                Some(denied)
            );
            // A stop waits for the controller. A full queue must not block reads
            // or report that the network has already been restored.
            let mut stop = UnixStream::connect(&path).unwrap();
            stop.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            stop.write_all(b"{\"cmd\":\"takeover.stop\"}\n").unwrap();
            assert_eq!(request("status"), reply);
            assert_eq!(
                object_get(&request("takeover.stop"), "error").and_then(Json::as_str),
                Some("takeover_busy")
            );
            let pending = server.next().unwrap();
            assert_eq!(ipc_command(&pending.message), Some("takeover.stop"));
            report_start(
                server,
                &mut boot,
                &mut guard,
                super::super::live::StartEvent::Restoring("mihomo_gate_closed"),
            );
            let recovering = request("status");
            assert_eq!(
                object_get(&recovering, "phase").and_then(Json::as_str),
                Some("needs_rollback")
            );
            assert_eq!(
                object_get(&recovering, "result").and_then(Json::as_str),
                Some("mihomo_gate_closed")
            );
            let outcome = Json::object([("error", Json::String("rollback_incomplete".into()))]);
            pending.reply(outcome.clone());
            let mut text = String::new();
            stop.read_to_string(&mut text).unwrap();
            assert_eq!(parse_json(text.trim(), true).unwrap(), outcome);
        });
    }

    #[test]
    fn blocked_restore_serves_status_without_admitting_mutations() {
        use super::super::phase::{PHASE_ACTIVE, PHASE_NEEDS_ROLLBACK};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("status.sock");
        let listener = UnixListener::bind(&path).unwrap();
        listener.set_nonblocking(true).unwrap();
        let boot = Boot::new(true, false, Instant::now());
        let supervisor = Mutex::new(Supervisor::new(PHASE_ACTIVE));
        let mut guard = supervisor.lock().unwrap();
        let request = |cmd: &str| {
            let started = Instant::now();
            super::super::ipc::call(
                &path,
                &Json::object([("cmd", Json::String(cmd.into()))]),
                Duration::from_millis(1500),
            )
            .unwrap_or_else(|err| panic!("{cmd} failed after {:?} with {err:?}", started.elapsed()))
        };
        // Recovery cannot finish until the client gets its response. Holding
        // the real mutex here catches any attempt to consult it in the reader.
        let live = LiveStatus {
            health_failure: Some("tailscale_stopped"),
            ..LiveStatus::default()
        };
        let trigger = Some(("critical_failures", live));
        let initial = status_json(&guard, &boot, &LiveStatus::default());
        requests::serve(&listener, initial, |server| {
            let result = during_restore(server, &boot, &guard, trigger, || {
                let _slow_client = UnixStream::connect(&path).unwrap();
                let status = request("status");
                assert_eq!(
                    object_get(&status, "phase").and_then(Json::as_str),
                    Some(PHASE_NEEDS_ROLLBACK)
                );
                assert_eq!(
                    object_get(&status, "result").and_then(Json::as_str),
                    Some("critical_failures")
                );
                assert_eq!(
                    object_get(&status, "last_health_failure").and_then(Json::as_str),
                    Some("tailscale_stopped")
                );
                assert_eq!(
                    object_get(&status, "last_rollback_result"),
                    Some(&Json::Null)
                );
                assert_eq!(object_get(&status, "on_boot"), Some(&Json::Bool(true)));
                assert_eq!(
                    object_get(&status, "takeover_active"),
                    Some(&Json::Bool(false))
                );
                let denied = if current_euid() == Some(0) {
                    "rollback_pending"
                } else {
                    "not_authorized"
                };
                for (cmd, error) in [
                    ("takeover.start", denied),
                    ("boot.rearm", denied),
                    ("boot.rearm_after_manual_stop", denied),
                    ("boot.cancel_rearm", denied),
                    ("takeover.stop", "rollback_pending"),
                    ("unknown", "invalid_command"),
                ] {
                    assert_eq!(
                        object_get(&request(cmd), "error").and_then(Json::as_str),
                        Some(error)
                    );
                }
                assert_eq!(request("status"), status);
                "rollback_incomplete"
            });
            assert_eq!(guard.phase, PHASE_ACTIVE);
            guard.finish("critical_failures", result);
            assert_eq!(
                guard.start(&mut || panic!("rollback bypassed")),
                Err("rollback_pending")
            );
            server.publish(
                status_json(&guard, &boot, &LiveStatus::default()),
                Gate::Open,
            );
            let final_status = request("status");
            assert_eq!(
                object_get(&final_status, "last_rollback_result").and_then(Json::as_str),
                Some("rollback_incomplete")
            );
        });
    }

    #[test]
    fn boot_rearm_needs_a_root_peer_and_never_interrupts_a_boot_or_rollback() {
        use super::super::phase::{PHASE_NEEDS_ROLLBACK, PHASE_ROLLED_BACK};
        for cmd in [
            "boot.rearm",
            "boot.rearm_after_manual_stop",
            "boot.cancel_rearm",
        ] {
            for (uid, phase, waiting, error) in [
                (501, PHASE_ROLLED_BACK, false, "not_authorized"),
                (0, PHASE_NEEDS_ROLLBACK, false, "rollback_pending"),
                (0, PHASE_ROLLED_BACK, true, "boot_pending"),
            ] {
                let mut boot = Boot::new(true, waiting, Instant::now());
                let request = Json::object([("cmd", Json::String(cmd.into()))]);
                let supervisor = Mutex::new(Supervisor::new(phase));
                let response = dispatch_ipc(
                    &request,
                    uid,
                    &supervisor,
                    &mut boot,
                    LiveStatus::default(),
                    |_, _| panic!("unexpected stop"),
                    |_, _, _| panic!("unauthorized mutation"),
                );
                assert_eq!(
                    object_get(&response, "error").and_then(Json::as_str),
                    Some(error)
                );
                assert_eq!(boot.waiting(), waiting);
            }
        }
    }

    #[test]
    fn boot_wait_allows_status_and_stop_without_giving_an_unprivileged_start_control() {
        let direct = Mutex::new(Supervisor::new(super::super::phase::PHASE_DIRECT));
        let mut boot = Boot::new(true, true, Instant::now());
        let mut request = |cmd: &str| {
            dispatch_ipc(
                &Json::object([("cmd", Json::String(cmd.into()))]),
                501,
                &direct,
                &mut boot,
                LiveStatus::default(),
                |guard, _| stop_json(guard, Path::new("/not-a-real-state-dir")),
                |_, _, _| panic!("no takeover during IPC test"),
            )
        };
        let denied = request("takeover.start");
        assert_eq!(
            object_get(&denied, "error").and_then(Json::as_str),
            Some("not_authorized")
        );
        let status = request("status");
        assert_eq!(object_get(&status, "boot_waiting"), Some(&Json::Bool(true)));
        assert_eq!(
            object_get(&status, "boot_connect_attempts"),
            Some(&Json::Int(0))
        );
        assert_eq!(
            object_get(&status, "boot_ready_streak"),
            Some(&Json::Int(0))
        );
        assert_eq!(
            object_get(&status, "boot_connect").and_then(Json::as_str),
            Some("not_requested")
        );
        assert_eq!(
            object_get(&status, "takeover_active"),
            Some(&Json::Bool(false))
        );
        let stopped = request("takeover.stop");
        assert_eq!(
            object_get(&stopped, "result").and_then(Json::as_str),
            Some("not_active")
        );
        let status = request("status");
        assert_eq!(
            object_get(&status, "boot_waiting"),
            Some(&Json::Bool(false))
        );
        assert_eq!(
            object_get(&status, "boot_reason").and_then(Json::as_str),
            Some("boot_cancelled")
        );
    }

    #[test]
    fn native_status_exposes_timer_health_and_last_rollback_without_claiming_network_recovery() {
        let mut supervisor = Supervisor::new(super::super::phase::PHASE_ACTIVE);
        let reply = status_json(
            &supervisor,
            &Boot::new(true, false, Instant::now()),
            &LiveStatus {
                pid: Some(420),
                failures: 2,
                health_failure: Some("tailscale_not_ready"),
                deadline_remaining: Some(18),
            },
        );
        assert_eq!(object_get(&reply, "failures"), Some(&Json::Int(2)));
        assert_eq!(
            object_get(&reply, "last_health_failure").and_then(Json::as_str),
            Some("tailscale_not_ready")
        );
        assert_eq!(object_get(&reply, "mihomo_pid"), Some(&Json::Int(420)));
        assert_eq!(
            object_get(&reply, "rollback_after_remaining_seconds"),
            Some(&Json::Int(18))
        );
        supervisor.finish("wake_restore", "rollback_incomplete");
        let status = status_json(
            &supervisor,
            &Boot::new(true, false, Instant::now()),
            &LiveStatus::default(),
        );
        assert_eq!(
            object_get(&status, "takeover_active"),
            Some(&Json::Bool(false))
        );
        assert_eq!(
            object_get(&status, "phase").and_then(Json::as_str),
            Some("needs_rollback")
        );
        assert_eq!(
            object_get(&status, "last_rollback_result").and_then(Json::as_str),
            Some("rollback_incomplete")
        );
    }

    fn private_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nmd-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut perms = fs::metadata(&dir).unwrap().permissions();
        perms.set_mode(0o700);
        fs::set_permissions(&dir, perms).unwrap();
        dir
    }

    fn http(port: u16, method: &str, path: &str, body: Option<&str>) -> (u16, String) {
        use std::io::Write;
        use std::net::TcpStream;
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let payload = body.unwrap_or("");
        let headers = if body.is_some() {
            format!(
                "Content-Type: application/json\r\nContent-Length: {}\r\n",
                payload.len()
            )
        } else {
            String::new()
        };
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{headers}Connection: close\r\n\r\n{payload}"
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        let (head, response) = text.split_once("\r\n\r\n").unwrap();
        let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
        (status, response.to_string())
    }
}
