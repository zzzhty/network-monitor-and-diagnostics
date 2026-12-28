//! Exact acceptance watchdog/sentinel evidence contract. This is isolated
//! from the resident lease guards until the foreground route is enabled.
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::time::Duration;

use super::{rollback, session};
use crate::jsonutil::{dumps, object_get, parse_json, upsert, Json};

const GRACE_SECONDS: i64 = 45;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Generation {
    pin: String,
    deadline: i64,
    ticket: String,
    parent_pid: i64,
    watchdog_pid: i64,
}

impl Generation {
    fn new(
        pin: &str,
        deadline: i64,
        ticket: &str,
        parent_pid: i64,
        watchdog_pid: i64,
    ) -> Option<Self> {
        (rollback::snapshot_name_ok(pin)
            && session::ticket_ok(ticket)
            && deadline > 0
            && deadline.checked_add(GRACE_SECONDS).is_some()
            && parent_pid > 1
            && watchdog_pid > 1
            && parent_pid != watchdog_pid
            && libc::pid_t::try_from(parent_pid).is_ok()
            && libc::pid_t::try_from(watchdog_pid).is_ok())
        .then(|| Self {
            pin: pin.into(),
            deadline,
            ticket: ticket.into(),
            parent_pid,
            watchdog_pid,
        })
    }

    // Native records add an exact ticket to the three legacy matching
    // fields, preserving the original pin/deadline/watchdog-PID contract.
    fn watchdog_restored(&self, doc: &Json) -> bool {
        object_get(doc, "schema_version") == Some(&Json::Int(1))
            && object_get(doc, "result").and_then(Json::as_str) == Some("rollback_restored")
            && object_get(doc, "pin").and_then(Json::as_str) == Some(self.pin.as_str())
            && object_get(doc, "snapshot").is_none_or(|name| name.as_str() == Some(&self.pin))
            && object_get(doc, "deadline_unix") == Some(&Json::Int(self.deadline))
            && object_get(doc, "pid") == Some(&Json::Int(self.watchdog_pid))
            && object_get(doc, "watch_ticket").and_then(Json::as_str) == Some(self.ticket.as_str())
    }

    fn watchdog_receipt(&self, result: &str, trigger: &str) -> Json {
        Json::object([
            ("schema_version", Json::Int(1)),
            ("result", Json::String(result.into())),
            ("trigger", Json::String(trigger.into())),
            ("pin", Json::String(self.pin.clone())),
            ("deadline_unix", Json::Int(self.deadline)),
            ("pid", Json::Int(self.watchdog_pid)),
            ("watch_ticket", Json::String(self.ticket.clone())),
            ("guarantees_restore_if_watchdog_dies", Json::Bool(false)),
        ])
    }

    fn sentinel_decision(
        &self,
        now: i64,
        watchdog_alive: Option<bool>,
        receipt: Option<&Json>,
    ) -> Decision {
        // Same precedence as the legacy sentinel. A successful receipt wins
        // even if the process has exited; disappearance wins over grace.
        if receipt.is_some_and(|doc| self.watchdog_restored(doc)) {
            Decision::WatchdogRestored
        } else if watchdog_alive == Some(false) {
            Decision::WatchdogDead
        } else if now >= self.deadline + GRACE_SECONDS {
            Decision::WatchdogStuck
        } else {
            Decision::Wait
        }
    }

    fn watchdog_decision(&self, now: i64, parent_alive: Option<bool>) -> WatchDecision {
        // Legacy watchdog treats a normal deadline as the primary trigger.
        if now >= self.deadline {
            WatchDecision::Deadline
        } else if parent_alive == Some(false) {
            WatchDecision::ParentDead
        } else {
            WatchDecision::Wait
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Wait,
    WatchdogRestored,
    WatchdogDead,
    WatchdogStuck,
}

#[derive(Debug, PartialEq, Eq)]
enum WatchDecision {
    Wait,
    Deadline,
    ParentDead,
}

fn trusted_receipt(path: &Path) -> Option<Json> {
    // The root-private state and generation are established separately.
    // Missing, malformed, linked or oversized files are never success.
    rollback::read_limited(path, 4096)
        .ok()
        .and_then(|text| parse_json(&text, true).ok())
}

const WATCH_READY: &str = "rollback-watch-ready.json";
const WATCH_RESULT: &str = "rollback-watch-result.json";
const SENTINEL_READY: &str = "rollback-sentinel-ready.json";
const SENTINEL_RESULT: &str = "rollback-sentinel-result.json";

fn write_result(state: &Path, name: &str, doc: &Json) -> Result<(), &'static str> {
    let path = state.join(name);
    match std::fs::symlink_metadata(&path) {
        Ok(meta) if rollback::owned_regular(&meta) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err("accept_evidence_untrusted"),
    }
    let text = dumps(doc, Some(2)).map_err(|_| "accept_evidence_invalid")?;
    session::write_private(state, &path, &text, true).map_err(|_| "accept_evidence_write_failed")
}

fn alive(pid: i64) -> Option<bool> {
    let pid = libc::pid_t::try_from(pid).ok()?;
    if pid <= 1 {
        return None;
    }
    if unsafe { libc::kill(pid, 0) } == 0 {
        return Some(true);
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::ESRCH) => Some(false),
        Some(libc::EPERM) => Some(true),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Role {
    Watchdog,
    Sentinel(i64),
}

impl Generation {
    fn ready(&self, pid: i64, role: Role) -> Json {
        let mut fields = vec![
            ("schema_version".into(), Json::Int(1)),
            ("ready".into(), Json::Bool(true)),
            ("reason".into(), Json::String("ready".into())),
            ("pid".into(), Json::Int(pid)),
            (
                "pgid".into(),
                Json::Int(i64::from(unsafe { libc::getpgrp() })),
            ),
            (
                "euid".into(),
                Json::Int(i64::from(unsafe { libc::geteuid() })),
            ),
            ("pin".into(), Json::String(self.pin.clone())),
            ("deadline_unix".into(), Json::Int(self.deadline)),
            ("parent_pid".into(), Json::Int(self.parent_pid)),
            ("watch_ticket".into(), Json::String(self.ticket.clone())),
        ];
        if matches!(role, Role::Sentinel(_)) {
            upsert(&mut fields, "watchdog_pid", Json::Int(self.watchdog_pid));
            upsert(
                &mut fields,
                "guarantees_restore_if_watchdog_dies",
                Json::Bool(false),
            );
        }
        Json::Object(fields)
    }
}

pub(super) fn verify_ready(
    state: &Path,
    ticket: &str,
    pin: &str,
    deadline: i64,
    parent: i64,
    watchdog: u32,
    sentinel: u32,
) -> Result<(), &'static str> {
    let generation = Generation::new(pin, deadline, ticket, parent, i64::from(watchdog))
        .ok_or("accept_generation_invalid")?;
    if sentinel <= 1
        || sentinel == watchdog
        || i64::from(sentinel) == parent
        || libc::pid_t::try_from(sentinel).is_err()
    {
        return Err("accept_generation_invalid");
    }
    for (name, pid, role) in [
        (WATCH_READY, watchdog, Role::Watchdog),
        (
            SENTINEL_READY,
            sentinel,
            Role::Sentinel(i64::from(watchdog)),
        ),
    ] {
        let receipt = trusted_receipt(&state.join(name)).ok_or("accept_guard_not_ready")?;
        if object_get(&receipt, "schema_version") != Some(&Json::Int(1))
            || object_get(&receipt, "ready") != Some(&Json::Bool(true))
            || object_get(&receipt, "pin").and_then(Json::as_str) != Some(generation.pin.as_str())
            || object_get(&receipt, "watch_ticket").and_then(Json::as_str) != Some(ticket)
            || object_get(&receipt, "deadline_unix") != Some(&Json::Int(deadline))
            || object_get(&receipt, "parent_pid") != Some(&Json::Int(parent))
            || object_get(&receipt, "pid") != Some(&Json::Int(i64::from(pid)))
            || object_get(&receipt, "pgid") != Some(&Json::Int(i64::from(pid)))
            || object_get(&receipt, "euid")
                != Some(&Json::Int(i64::from(unsafe { libc::geteuid() })))
            || (matches!(role, Role::Sentinel(_))
                && object_get(&receipt, "watchdog_pid") != Some(&Json::Int(i64::from(watchdog))))
        {
            return Err("accept_guard_not_ready");
        }
    }
    Ok(())
}

// Watcher readiness is durable, then acknowledged over the existing pipe.
// Controller death is observed using the independent lease pipe rather than
// PID alone; sentinel retains exact watchdog receipt/death/grace precedence.
pub(super) fn run(
    state: &Path,
    owner: u32,
    ticket: &str,
    (parent, role): (i64, Role),
    input: impl Read + AsRawFd,
    output: impl Write,
    restore: impl FnOnce(&str) -> rollback::Outcome,
) -> Result<bool, &'static str> {
    run_with_sentinel_clock(
        state,
        owner,
        ticket,
        (parent, role),
        input,
        output,
        super::watch::wall,
        restore,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_with_sentinel_clock(
    state: &Path,
    owner: u32,
    ticket: &str,
    (parent, role): (i64, Role),
    input: impl Read + AsRawFd,
    mut output: impl Write,
    sentinel_clock: impl Fn() -> Option<i64>,
    restore: impl FnOnce(&str) -> rollback::Outcome,
) -> Result<bool, &'static str> {
    let pid = i64::from(std::process::id());
    let watchdog = match role {
        Role::Watchdog => pid,
        Role::Sentinel(watchdog) => watchdog,
    };
    let (pin, deadline) = session::acceptance_generation(state, owner, ticket)?;
    let generation = Generation::new(&pin, deadline, ticket, parent, watchdog)
        .ok_or("accept_generation_invalid")?;
    let now = super::watch::wall().ok_or("watch_clock_unavailable")?;
    if now >= deadline || unsafe { libc::getsid(0) } != pid as libc::pid_t {
        return Err("accept_guard_not_ready");
    }
    for name in [WATCH_READY, WATCH_RESULT, SENTINEL_READY, SENTINEL_RESULT] {
        match std::fs::symlink_metadata(state.join(name)) {
            Ok(meta) if rollback::owned_regular(&meta) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err("accept_evidence_untrusted"),
        }
    }
    let ready_file = match role {
        Role::Watchdog => WATCH_READY,
        Role::Sentinel(_) => SENTINEL_READY,
    };
    write_result(state, ready_file, &generation.ready(pid, role))?;
    output
        .write_all(&[super::watch::READY])
        .and_then(|_| output.flush())
        .map_err(|_| "watch_ready_write_failed")?;
    let (trigger, reason, receipt_file, no_restore) = match role {
        Role::Watchdog => {
            let signal = super::watch::wait(input, Some(deadline), Duration::from_secs(30));
            let detected = generation
                .watchdog_decision(super::watch::wall().unwrap_or(i64::MAX), alive(parent));
            let trigger = if detected == WatchDecision::Deadline || signal == "rollback_after" {
                "deadline"
            } else if detected == WatchDecision::ParentDead {
                "parent_dead"
            } else {
                // Stricter lease safety remains explicit, not mislabelled as
                // legacy parent death or deadline.
                signal
            };
            (trigger, signal, WATCH_RESULT, false)
        }
        Role::Sentinel(_) => {
            // Keep the input pipe open so the parent can confirm liveness;
            // the sentinel's own decision is based on watchdog evidence.
            let mut input = input;
            let fd = input.as_raw_fd();
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
            {
                return Err("watch_channel_unusable");
            }
            let mut bytes = [0u8; 32];
            loop {
                // Read only to keep the controller's liveness channel from
                // filling; EOF does not change the sentinel decision.
                match input.read(&mut bytes) {
                    Ok(_) => {}
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                        ) => {}
                    Err(_) => {}
                }
                let now = sentinel_clock().unwrap_or(i64::MAX);
                let receipt = trusted_receipt(&state.join(WATCH_RESULT));
                match generation.sentinel_decision(now, alive(watchdog), receipt.as_ref()) {
                    Decision::Wait => std::thread::sleep(Duration::from_millis(200)),
                    Decision::WatchdogRestored => {
                        break (
                            "watchdog_restored",
                            "watchdog_restored",
                            SENTINEL_RESULT,
                            true,
                        )
                    }
                    Decision::WatchdogDead => {
                        break ("watchdog_dead", "watchdog_dead", SENTINEL_RESULT, false)
                    }
                    Decision::WatchdogStuck => {
                        break ("watchdog_stuck", "watchdog_stuck", SENTINEL_RESULT, false)
                    }
                }
            }
        }
    };
    // Even the success evidence shortcut must confirm terminal native
    // recovery under the same generation; a stale success cannot mutate.
    // A controller or sibling may finish first. The session lock decides
    // which process actually calls restore, independently of the trigger.
    let mut attempted = false;
    let outcome = if no_restore {
        if session::fence_pending(state, owner, ticket, &pin)? {
            return Err("accept_receipt_unconfirmed");
        }
        None
    } else {
        session::watch_restore(state, owner, ticket, reason, None, |snapshot| {
            attempted = true;
            restore(snapshot)
        })?
    };
    let saved = match outcome {
        Some(saved) => saved,
        None => session::acceptance_outcome(state, owner, ticket, &pin)?,
    };
    let result = saved
        .last_rollback
        .as_deref()
        .unwrap_or("rollback_incomplete");
    let mut receipt = generation.watchdog_receipt(result, trigger);
    let Json::Object(fields) = &mut receipt else {
        unreachable!()
    };
    if saved.phase == super::phase::PHASE_ROLLED_BACK && result == "rollback_restored" {
        upsert(fields, "snapshot", Json::String(pin.clone()));
    }
    let steps = if attempted {
        vec![Json::String("native_session_restore".into())]
    } else {
        Vec::new()
    };
    upsert(fields, "steps", Json::Array(steps));
    session::with_acceptance_outcome(state, owner, ticket, &pin, || {
        write_result(state, receipt_file, &receipt)
    })??;
    Ok(saved.phase == super::phase::PHASE_ROLLED_BACK || saved.phase == super::phase::PHASE_DIRECT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonutil::upsert;
    use std::fs;
    use std::os::unix::fs::{symlink, PermissionsExt};

    const PIN: &str = "pre-start-20261225T000000Z.json";
    const TICKET: &str = "1234567890abcdef1234567890abcdef";
    fn generation() -> Generation {
        Generation::new(PIN, 100, TICKET, 10, 20).unwrap()
    }

    #[test]
    fn child_guard() {
        let Some(state) = std::env::var_os("NMD_ACCEPT_CHILD_STATE") else {
            return;
        };
        let state = std::path::PathBuf::from(state);
        let ticket = std::env::var("NMD_ACCEPT_CHILD_TICKET").unwrap();
        let parent = std::env::var("NMD_ACCEPT_CHILD_PARENT")
            .unwrap()
            .parse()
            .unwrap();
        let role = match std::env::var("NMD_ACCEPT_CHILD_SENTINEL").ok() {
            Some(pid) => Role::Sentinel(pid.parse().unwrap()),
            None => Role::Watchdog,
        };
        let output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(state.join(if matches!(role, Role::Watchdog) {
                "child-watch-ready"
            } else {
                "child-sentinel-ready"
            }))
            .unwrap();
        let result = run_with_sentinel_clock(
            &state,
            unsafe { libc::geteuid() },
            &ticket,
            (parent, role),
            std::io::stdin(),
            output,
            || {
                fs::read_to_string(state.join("sentinel-clock"))
                    .ok()
                    .and_then(|text| text.parse().ok())
                    .or_else(super::super::watch::wall)
            },
            |pin| {
                use std::io::Write;
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(state.join("restored"))
                    .unwrap();
                file.write_all(pin.as_bytes()).unwrap();
                "rollback_restored".into()
            },
        );
        assert_eq!(result, Ok(true));
    }

    #[test]
    fn real_accept_children_dead_watchdog_recover_same_pin_once() {
        real_children(Restorer::Sentinel);
    }

    #[test]
    fn real_accept_children_watchdog_receipt_prevents_second_restore() {
        real_children(Restorer::Watchdog);
    }

    #[test]
    fn completed_controller_rollback_is_not_claimed_by_either_guard() {
        real_children(Restorer::Controller);
    }

    #[test]
    fn real_accept_children_stuck_watchdog_grace_recovers_once() {
        real_children(Restorer::StuckWatchdog);
    }

    enum Restorer {
        Controller,
        Watchdog,
        Sentinel,
        StuckWatchdog,
    }

    fn real_children(restorer: Restorer) {
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        use std::time::Instant;
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().canonicalize().unwrap();
        let owner = unsafe { libc::geteuid() };
        let deadline = super::super::watch::wall().unwrap() + 15;
        session::stage_start_kind(&state, owner, TICKET, PIN,
            &parse_json(r#"{"schema_version":1,"kind":"macos_pre_start_snapshot","tailscale":{"prefs":{}},"dns":{"services":[]}}"#, true).unwrap(),
            Some(deadline), true).unwrap();
        let spawn = |sentinel: Option<u32>| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    "macos::accept_evidence::tests::child_guard",
                    "--nocapture",
                ])
                .env("NMD_ACCEPT_CHILD_STATE", &state)
                .env("NMD_ACCEPT_CHILD_TICKET", TICKET)
                .env("NMD_ACCEPT_CHILD_PARENT", std::process::id().to_string())
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Some(pid) = sentinel {
                command.env("NMD_ACCEPT_CHILD_SENTINEL", pid.to_string());
            }
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        Err(std::io::Error::last_os_error())
                    } else {
                        Ok(())
                    }
                });
            }
            command.spawn().unwrap()
        };
        let until = Instant::now() + Duration::from_secs(5);
        let ready = |child: &mut std::process::Child, name| {
            while fs::read(state.join(name)).ok().as_deref() != Some(b"R") {
                assert!(child.try_wait().unwrap().is_none());
                assert!(Instant::now() < until, "child never ready");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let mut watchdog = spawn(None);
        ready(&mut watchdog, "child-watch-ready");
        let mut sentinel = spawn(Some(watchdog.id()));
        ready(&mut sentinel, "child-sentinel-ready");
        assert_eq!(
            verify_ready(
                &state,
                "00000000000000000000000000000000",
                PIN,
                deadline,
                i64::from(std::process::id()),
                watchdog.id(),
                sentinel.id()
            ),
            Err("accept_guard_not_ready")
        );
        assert_eq!(
            verify_ready(
                &state,
                TICKET,
                PIN,
                deadline,
                i64::from(std::process::id()),
                watchdog.id(),
                watchdog.id()
            ),
            Err("accept_generation_invalid")
        );
        verify_ready(
            &state,
            TICKET,
            PIN,
            deadline,
            i64::from(std::process::id()),
            watchdog.id(),
            sentinel.id(),
        )
        .unwrap();
        let stale = Generation::new(
            PIN,
            deadline,
            "00000000000000000000000000000000",
            i64::from(std::process::id()),
            i64::from(watchdog.id()),
        )
        .unwrap();
        write_result(
            &state,
            WATCH_RESULT,
            &stale.watchdog_receipt("rollback_restored", "deadline"),
        )
        .unwrap();
        session::commit_start(
            &state,
            owner,
            TICKET,
            super::super::watch::wall,
            || Ok(()),
            || (),
        )
        .unwrap();
        assert!(!state.join("restored").exists());
        if matches!(restorer, Restorer::Controller) {
            session::watch_restore(&state, owner, TICKET, "manual_stop", None, |pin| {
                fs::write(state.join("restored"), pin).unwrap();
                "rollback_restored".into()
            })
            .unwrap()
            .unwrap();
        }
        let watchdog_restores = matches!(restorer, Restorer::Watchdog);
        let stuck = matches!(restorer, Restorer::StuckWatchdog);
        struct StoppedChild(Option<libc::pid_t>);
        impl Drop for StoppedChild {
            fn drop(&mut self) {
                if let Some(pid) = self.0 {
                    unsafe {
                        libc::kill(pid, libc::SIGKILL);
                    }
                }
            }
        }
        let mut stopped = StoppedChild(None);
        if stuck {
            // Stop only the synthetic watchdog, before it can enter rollback.
            // Advance the sentinel's injected wall clock at the real boundary.
            let pid = watchdog.id() as libc::pid_t;
            assert_eq!(unsafe { libc::kill(pid, libc::SIGSTOP) }, 0);
            stopped.0 = Some(pid);
            let mut status = 0;
            assert_eq!(
                unsafe { libc::waitpid(pid, &mut status, libc::WUNTRACED) },
                pid
            );
            assert!(libc::WIFSTOPPED(status));
            fs::write(
                state.join("sentinel-clock"),
                (deadline + GRACE_SECONDS - 1).to_string(),
            )
            .unwrap();
            std::thread::sleep(Duration::from_millis(450));
            assert!(sentinel.try_wait().unwrap().is_none());
            assert!(!state.join("restored").exists());
            fs::write(
                state.join("sentinel-clock"),
                (deadline + GRACE_SECONDS).to_string(),
            )
            .unwrap();
        } else if watchdog_restores {
            drop(watchdog.stdin.take());
            while watchdog.try_wait().unwrap().is_none() {
                assert!(Instant::now() < until, "watchdog did not recover");
                std::thread::sleep(Duration::from_millis(10));
            }
            assert!(watchdog.wait().unwrap().success());
        } else {
            watchdog.kill().unwrap();
            watchdog.wait().unwrap();
        }
        while sentinel.try_wait().unwrap().is_none() {
            assert!(Instant::now() < until, "sentinel did not recover");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(sentinel.wait().unwrap().success());
        if stuck {
            // Resuming a late watchdog must observe the already restored
            // generation and report no own restore steps.
            assert_eq!(
                unsafe { libc::kill(watchdog.id() as libc::pid_t, libc::SIGCONT) },
                0
            );
            drop(watchdog.stdin.take());
            while watchdog.try_wait().unwrap().is_none() {
                assert!(Instant::now() < until, "late watchdog did not finish");
                std::thread::sleep(Duration::from_millis(10));
            }
            stopped.0 = None;
            assert!(watchdog.wait().unwrap().success());
            let late = trusted_receipt(&state.join(WATCH_RESULT)).unwrap();
            assert_eq!(object_get(&late, "steps"), Some(&Json::Array(vec![])));
        }
        assert_eq!(fs::read_to_string(state.join("restored")).unwrap(), PIN);
        if watchdog_restores {
            let watch = trusted_receipt(&state.join(WATCH_RESULT)).unwrap();
            // The test parent is alive and only closed its end of the pipe.
            assert_eq!(
                object_get(&watch, "trigger").and_then(Json::as_str),
                Some("watchdog_controller_lost")
            );
            assert_eq!(
                object_get(&watch, "snapshot").and_then(Json::as_str),
                Some(PIN)
            );
            assert!(
                matches!(object_get(&watch, "steps"), Some(Json::Array(steps)) if !steps.is_empty())
            );
        }
        let receipt = trusted_receipt(&state.join(SENTINEL_RESULT)).unwrap();
        let Some(Json::Array(steps)) = object_get(&receipt, "steps") else {
            panic!("missing steps")
        };
        assert_eq!(
            !steps.is_empty(),
            matches!(restorer, Restorer::Sentinel | Restorer::StuckWatchdog)
        );
        assert_eq!(
            object_get(&receipt, "snapshot").and_then(Json::as_str),
            Some(PIN)
        );
        assert_eq!(
            object_get(&receipt, "trigger").and_then(Json::as_str),
            Some(if watchdog_restores {
                "watchdog_restored"
            } else if stuck {
                "watchdog_stuck"
            } else {
                "watchdog_dead"
            })
        );
        assert_eq!(
            object_get(&receipt, "watch_ticket").and_then(Json::as_str),
            Some(TICKET)
        );
    }

    #[test]
    fn exact_watchdog_and_sentinel_decisions_preserve_legacy_trigger_order() {
        let gen = generation();
        assert_eq!(gen.watchdog_decision(99, Some(true)), WatchDecision::Wait);
        assert_eq!(gen.watchdog_decision(99, None), WatchDecision::Wait);
        assert_eq!(
            gen.watchdog_decision(99, Some(false)),
            WatchDecision::ParentDead
        );
        assert_eq!(
            gen.watchdog_decision(100, Some(false)),
            WatchDecision::Deadline
        );
        for alive in [Some(true), None] {
            assert_eq!(gen.sentinel_decision(144, alive, None), Decision::Wait);
            assert_eq!(
                gen.sentinel_decision(145, alive, None),
                Decision::WatchdogStuck
            );
        }
        assert_eq!(
            gen.sentinel_decision(145, Some(false), None),
            Decision::WatchdogDead
        );
        let success = gen.watchdog_receipt("rollback_restored", "deadline");
        assert_eq!(
            gen.sentinel_decision(145, Some(false), Some(&success)),
            Decision::WatchdogRestored
        );
        assert_eq!(
            object_get(&success, "guarantees_restore_if_watchdog_dies"),
            Some(&Json::Bool(false))
        );
    }

    #[test]
    fn stale_or_incomplete_receipt_never_counts_as_success() {
        let gen = generation();
        for (field, value) in [
            ("result", Json::String("rollback_incomplete".into())),
            (
                "pin",
                Json::String("pre-start-20261225T000100Z.json".into()),
            ),
            (
                "snapshot",
                Json::String("pre-start-20261225T000100Z.json".into()),
            ),
            ("deadline_unix", Json::Int(99)),
            ("deadline_unix", Json::Bool(true)),
            ("pid", Json::Int(21)),
            ("pid", Json::Bool(true)),
            (
                "watch_ticket",
                Json::String("00000000000000000000000000000000".into()),
            ),
        ] {
            let Json::Object(mut fields) = gen.watchdog_receipt("rollback_restored", "deadline")
            else {
                unreachable!()
            };
            upsert(&mut fields, field, value);
            let receipt = Json::Object(fields);
            assert_eq!(
                gen.sentinel_decision(144, Some(true), Some(&receipt)),
                Decision::Wait,
                "{field}"
            );
            assert_eq!(
                gen.sentinel_decision(145, Some(true), Some(&receipt)),
                Decision::WatchdogStuck,
                "{field}"
            );
            assert_eq!(
                gen.sentinel_decision(120, Some(false), Some(&receipt)),
                Decision::WatchdogDead,
                "{field}"
            );
        }
        assert!(Generation::new(PIN, i64::MAX, TICKET, 10, 20).is_none());
        assert!(Generation::new(PIN, 100, TICKET, 20, 20).is_none());
        assert!(Generation::new("../pin", 100, TICKET, 10, 20).is_none());
        assert!(Generation::new(PIN, 100, "bad", 10, 20).is_none());
    }

    #[test]
    fn receipt_loader_refuses_linked_or_untrusted_results() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("result");
        let gen = generation();
        let receipt = gen.watchdog_receipt("rollback_restored", "parent_dead");
        let data = crate::jsonutil::dumps(&receipt, None).unwrap();
        fs::write(&file, &data).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(trusted_receipt(&file).is_some_and(|doc| gen.watchdog_restored(&doc)));
        let link = temp.path().join("link");
        symlink(&file, &link).unwrap();
        assert!(trusted_receipt(&link).is_none());
        fs::remove_file(&link).unwrap();
        fs::hard_link(&file, &link).unwrap();
        assert!(trusted_receipt(&file).is_none());
        fs::remove_file(&link).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).unwrap();
        assert!(trusted_receipt(&file).is_none());
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        fs::write(
            &file,
            br#"{"result":"rollback_restored","result":"rollback_restored"}"#,
        )
        .unwrap();
        assert!(trusted_receipt(&file).is_none());
    }
}
