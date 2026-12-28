//! Restart recovery for the native supervisor. It consumes the session written
//! by the Python daemon, but never starts a new takeover.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::jsonutil::{dumps, object_get, parse_json, sort_keys, upsert, Json};

use super::phase::{
    recoverable, Supervisor, PHASE_ACTIVE, PHASE_DIRECT, PHASE_NEEDS_ROLLBACK, PHASE_ROLLED_BACK,
    PHASE_STARTING,
};
use super::trust::{assert_private_ancestors, default_aliases, RealFs};

const SESSION_FILE: &str = "daemon-session.json";
const LIMIT: u64 = 65_536;
static SEQ: AtomicU64 = AtomicU64::new(0);

// Keep the same boot-suppression outcomes as the Python supervisor.
const SUPPRESS_BOOT: &[&str] = &[
    "stopped",
    "critical_failures",
    "mihomo_exited",
    "takeover_error",
    "preflight_failed",
    "rollback_after",
    "watchdog_controller_lost",
    "watchdog_heartbeat_lost",
    "watchdog_channel_lost",
    "wake_restore",
    "manual_stop",
    "ready_timeout",
];

fn read_session(state: &Path, owner: u32) -> Result<Option<(Json, Supervisor)>, &'static str> {
    let path = state.join(SESSION_FILE);
    match fs::symlink_metadata(state) {
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Ok(meta) if meta.is_dir() && meta.uid() == owner && meta.mode() & 0o022 == 0 => {}
        _ => return Err("daemon_session_untrusted"),
    }
    assert_private_ancestors(&path, &RealFs, default_aliases())
        .map_err(|_| "daemon_session_untrusted")?;
    let mut file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("daemon_session_unreadable"),
    };
    let meta = file.metadata().map_err(|_| "daemon_session_unreadable")?;
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != owner || meta.mode() & 0o022 != 0 {
        return Err("daemon_session_untrusted");
    }
    let mut text = String::new();
    (&mut file)
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| "daemon_session_unreadable")?;
    if text.len() as u64 > LIMIT {
        return Err("daemon_session_unreadable");
    }
    let doc = parse_json(&text, true).map_err(|_| "daemon_session_invalid")?;
    if object_get(&doc, "schema_version") != Some(&Json::Int(1))
        || object_get(&doc, "label").and_then(Json::as_str) != Some(super::plist::LABEL)
    {
        return Err("daemon_session_invalid");
    }

    let phase = object_get(&doc, "phase")
        .and_then(Json::as_str)
        .filter(|phase| {
            matches!(
                *phase,
                PHASE_DIRECT
                    | PHASE_STARTING
                    | PHASE_ACTIVE
                    | PHASE_NEEDS_ROLLBACK
                    | PHASE_ROLLED_BACK
            )
        })
        .ok_or("daemon_session_invalid")?;
    let mut supervisor = Supervisor::new(phase);
    supervisor.result = object_get(&doc, "result")
        .and_then(Json::as_str)
        .map(str::to_owned);
    supervisor.last_rollback = object_get(&doc, "last_rollback_result")
        .and_then(Json::as_str)
        .map(str::to_owned);
    supervisor.health_failure = object_get(&doc, "last_health_failure")
        .and_then(Json::as_str)
        .map(str::to_owned);
    supervisor.rollback_checks = object_get(&doc, "rollback_checks")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .map(str::to_owned)
        .collect();
    supervisor.boot_rearm_pending = valid_rearm(state, &doc, &supervisor);
    Ok(Some((doc, supervisor)))
}

// Separate from rollback.lock (which protects the network operation). Keep
// this lock across checking the generation, rollback, and saving the result.
fn lock_session(state: &Path, owner: u32) -> Result<Option<fs::File>, &'static str> {
    match fs::symlink_metadata(state) {
        Ok(meta) if meta.is_dir() && meta.uid() == owner && meta.mode() & 0o022 == 0 => {}
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        _ => return Err("daemon_session_untrusted"),
    };
    assert_private_ancestors(state, &RealFs, default_aliases())
        .map_err(|_| "daemon_session_untrusted")?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(state.join("daemon-session.lock"))
        .map_err(|_| "daemon_session_lock_failed")?;
    let meta = lock.metadata().map_err(|_| "daemon_session_lock_failed")?;
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != owner || meta.mode() & 0o022 != 0 {
        return Err("daemon_session_lock_untrusted");
    }
    loop {
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(Some(lock));
        }
        if std::io::Error::last_os_error().kind() != ErrorKind::Interrupted {
            return Err("daemon_session_lock_failed");
        }
    }
}

pub(super) fn ticket_ok(ticket: &str) -> bool {
    ticket.len() == 32 && ticket.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Used by the startup transaction once native execution is enabled. Until
// then, the offline controller tests exercise this writer without network IO.
#[cfg(test)]
pub(super) fn stage_start(
    state: &Path,
    owner: u32,
    ticket: &str,
    name: &str,
    snapshot: &Json,
    deadline: Option<i64>,
) -> Result<(), &'static str> {
    stage_start_kind(state, owner, ticket, name, snapshot, deadline, false)
}

pub(super) fn stage_start_kind(
    state: &Path,
    owner: u32,
    ticket: &str,
    name: &str,
    snapshot: &Json,
    deadline: Option<i64>,
    acceptance: bool,
) -> Result<(), &'static str> {
    if !ticket_ok(ticket) || !super::rollback::snapshot_name_ok(name) {
        return Err("invalid_start_evidence");
    }
    if object_get(snapshot, "kind").and_then(Json::as_str) != Some("macos_pre_start_snapshot")
        || object_get(snapshot, "schema_version") != Some(&Json::Int(1))
    {
        return Err("invalid_start_snapshot");
    }
    let _lock = lock_session(state, owner)?.ok_or("daemon_session_missing")?;
    let previous = read_session(state, owner)?;
    if previous
        .as_ref()
        .is_some_and(|(_, sup)| recoverable(&sup.phase))
    {
        return Err("rollback_pending");
    }
    let bytes = dumps(&sort_keys(snapshot), Some(2)).map_err(|_| "invalid_start_snapshot")?;
    // Publish a complete file under a name nobody has used. If a second
    // start falls in the same timestamp second, it must wait, not replace
    // the material that a stopped or current session still points at.
    write_private(state, &state.join(name), &bytes, false).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            "snapshot_name_collision"
        } else {
            "snapshot_write_failed"
        }
    })?;
    let boot_id = previous
        .and_then(|(doc, _)| object_get(&doc, "boot_id").cloned())
        .unwrap_or(Json::Null);
    let to_text = |value: &str| Json::String(value.to_owned());
    let doc = Json::object([
        ("schema_version", Json::Int(1)),
        ("label", to_text(super::plist::LABEL)),
        ("boot_id", boot_id),
        ("phase", to_text(PHASE_STARTING)),
        ("result", Json::Null),
        ("snapshot_name", to_text(name)),
        ("watch_ticket", to_text(ticket)),
        ("mutation_eligible", Json::Bool(false)),
        ("acceptance_guard", Json::Bool(acceptance)),
        (
            "rollback_deadline_unix",
            deadline.map_or(Json::Null, Json::Int),
        ),
    ]);
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")
}

pub(super) fn commit_start<T>(
    state: &Path,
    owner: u32,
    ticket: &str,
    clock: impl Fn() -> Option<i64>,
    confirm_watch: impl FnOnce() -> Result<(), &'static str>,
    initial_mutation: impl FnOnce() -> T,
) -> Result<T, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (mut doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if !uncommitted_start(&doc, &sup)
        || object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
    {
        return Err("watch_session_changed");
    }
    let snapshot = pinned_snapshot(&doc)?;
    super::rollback::check_named_snapshot(state, snapshot)
        .map_err(|_| "watch_snapshot_unreadable")?;
    let deadline = match object_get(&doc, "rollback_deadline_unix") {
        Some(Json::Null) => None,
        Some(Json::Int(deadline)) if *deadline > 0 => Some(*deadline),
        _ => return Err("watch_deadline_invalid"),
    };
    let time_left = || clock().is_some_and(|now| deadline.is_none_or(|deadline| now < deadline));
    if !time_left() {
        return Err("watch_deadline_expired");
    }
    confirm_watch()?;
    if !time_left() {
        return Err("watch_deadline_expired");
    }
    // Keep manual Python rollback pointed to the same verified material.
    // A controller that never became ready never replaces the existing pin.
    let pin = Json::object([
        ("schema_version", Json::Int(1)),
        ("snapshot", Json::String(snapshot.to_owned())),
    ]);
    let pin = dumps(&pin, Some(2)).map_err(|_| "invalid_start_snapshot")?;
    write_session(state, &state.join("rollback-pin.json"), &pin)
        .map_err(|_| "rollback_pin_write_failed")?;

    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    upsert(pairs, "mutation_eligible", Json::Bool(true));
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")?;
    if !time_left() {
        // The durable write itself might have crossed the deadline. We still
        // hold the session lock and have not invoked the first mutation.
        let mut expired = Supervisor::new(PHASE_DIRECT);
        expired.result = Some("rollback_after".into());
        if let Json::Object(entries) = &mut doc {
            upsert(entries, "mutation_eligible", Json::Bool(false));
        }
        save_outcome(state, doc, &expired)?;
        return Err("watch_deadline_expired");
    }
    // The lock stays held through this first bounded mutation. A watchdog
    // awakened by EOF cannot restore and then get overwritten by this call.
    Ok(initial_mutation())
}

pub(super) fn abandon_uncommitted(
    state: &Path,
    owner: u32,
    ticket: &str,
) -> Result<(), &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if uncommitted_start(&doc, &sup)
        && object_get(&doc, "watch_ticket").and_then(Json::as_str) == Some(ticket)
    {
        let mut aborted = Supervisor::new(PHASE_DIRECT);
        aborted.result = Some("start_abandoned".into());
        save_outcome(state, doc, &aborted)?;
    }
    Ok(())
}

pub(super) fn while_exec_permitted<T>(
    state: &Path,
    owner: u32,
    ticket: &str,
    exec: impl FnOnce() -> T,
) -> Result<T, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if !ticket_ok(ticket)
        || sup.phase != PHASE_STARTING
        || object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || object_get(&doc, "mutation_eligible") != Some(&Json::Bool(true))
    {
        return Err("watch_session_changed");
    }
    let now = super::watch::wall().ok_or("watch_clock_unavailable")?;
    match object_get(&doc, "rollback_deadline_unix") {
        Some(Json::Null) => {}
        Some(Json::Int(deadline)) if *deadline > now => {}
        _ => return Err("watch_deadline_expired"),
    }
    let pin = pinned_snapshot(&doc)?;
    super::rollback::check_named_snapshot(state, pin).map_err(|_| "watch_snapshot_unreadable")?;
    // The lock fd is close-on-exec (OpenOptions). If rollback won first,
    // exec is never called; if exec wins, the owner can prove either image.
    Ok(exec())
}

pub(super) fn mark_active(
    state: &Path,
    owner: u32,
    ticket: &str,
) -> Result<Supervisor, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (mut doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if sup.phase != PHASE_STARTING
        || object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || object_get(&doc, "mutation_eligible") != Some(&Json::Bool(true))
    {
        return Err("watch_session_changed");
    }
    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    upsert(pairs, "phase", Json::String(PHASE_ACTIVE.into()));
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")?;
    Ok(Supervisor::new(PHASE_ACTIVE))
}

const REARM: &str = "next_boot_rearm";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RearmCause {
    TailscaleFailure,
    ManualStop,
}

// An override belongs to one completed, pinned generation. A subsequent
// stage_start replaces this document, so it cannot inherit the grant.
fn rearm_record(
    state: &Path,
    doc: &Json,
    supervisor: &Supervisor,
    boot: i64,
    session: &str,
    cause: RearmCause,
) -> Result<Json, &'static str> {
    let matches_cause = match cause {
        RearmCause::TailscaleFailure => {
            supervisor.result.as_deref() == Some("critical_failures")
                && matches!(
                    supervisor.health_failure.as_deref(),
                    Some(
                        "tailscale_stopped"
                            | "tailscale_not_ready"
                            | "tailscale_status_unavailable"
                            | "tailnet_interface_unavailable"
                    )
                )
        }
        RearmCause::ManualStop => {
            supervisor.result.as_deref() == Some("manual_stop")
                && object_get(doc, "last_health_failure") == Some(&Json::Null)
        }
    };
    if !matches_cause
        || supervisor.phase != PHASE_ROLLED_BACK
        || supervisor.last_rollback.as_deref() != Some("rollback_restored")
        || !matches!(object_get(doc, "rollback_checks"), Some(Json::Array(checks)) if checks.is_empty())
        || object_get(doc, "mutation_eligible") != Some(&Json::Bool(true))
        || object_get(doc, "rollback_deadline_unix") != Some(&Json::Null)
    {
        return Err(match cause {
            RearmCause::TailscaleFailure => "boot_rearm_requires_restored_failure",
            RearmCause::ManualStop => "boot_rearm_requires_restored_manual_stop",
        });
    }
    if boot <= 0
        || object_get(doc, "boot_id") != Some(&Json::Int(boot))
        || !super::power::valid_boot_session(session)
    {
        return Err("boot_rearm_boot_mismatch");
    }
    let ticket = object_get(doc, "watch_ticket")
        .and_then(Json::as_str)
        .filter(|s| ticket_ok(s))
        .ok_or("watch_ticket_invalid")?;
    let name = pinned_snapshot(doc)?;
    if !super::rollback::read_pin(state).is_ok_and(|pin| pin == name) {
        return Err("boot_rearm_pin_mismatch");
    }
    let snapshot = super::rollback::check_named_snapshot(state, name)
        .map_err(|_| "boot_rearm_snapshot_untrusted")?;
    if !super::preflight_snapshot::has_rearm_evidence(&snapshot) {
        return Err("boot_rearm_snapshot_untrusted");
    }
    // Preserve the existing health grant format. An explicit manual-stop
    // grant cannot be replayed against a different suppression reason.
    let mut fields = Vec::new();
    if cause == RearmCause::ManualStop {
        fields.push(("after_manual_stop".into(), Json::Bool(true)));
    }
    fields.extend([
        ("boot_id".into(), Json::Int(boot)),
        ("boot_session".into(), Json::String(session.into())),
        ("snapshot_name".into(), Json::String(name.into())),
        ("watch_ticket".into(), Json::String(ticket.into())),
    ]);
    Ok(Json::Object(fields))
}

fn valid_rearm(state: &Path, doc: &Json, sup: &Supervisor) -> bool {
    let Some(record) = object_get(doc, REARM) else {
        return false;
    };
    let Some(Json::Int(boot)) = object_get(record, "boot_id") else {
        return false;
    };
    let Some(uuid) = object_get(record, "boot_session").and_then(Json::as_str) else {
        return false;
    };
    let cause = match object_get(record, "after_manual_stop") {
        None => RearmCause::TailscaleFailure,
        Some(Json::Bool(true)) => RearmCause::ManualStop,
        _ => return false,
    };
    rearm_record(state, doc, sup, *boot, uuid, cause)
        .is_ok_and(|expected| sort_keys(record) == expected)
}

pub(super) fn set_rearm(
    state: &Path,
    owner: u32,
    current: &mut Supervisor,
    request: Option<(i64, &str, RearmCause)>,
) -> Result<(), &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("daemon_session_missing")?;
    let (mut doc, saved) = read_session(state, owner)?.ok_or("daemon_session_missing")?;
    if recoverable(&saved.phase) || saved.phase != current.phase {
        return Err("rollback_pending");
    }
    let record = if let Some((boot, session, cause)) = request {
        if saved != *current {
            return Err("daemon_session_conflict");
        }
        Some(rearm_record(state, &doc, &saved, boot, session, cause)?)
    } else {
        None
    };
    if object_get(&doc, REARM) == record.as_ref() {
        current.boot_rearm_pending = request.is_some();
        return Ok(());
    }
    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    pairs.retain(|(k, _)| k != REARM);
    if let Some(record) = record {
        pairs.push((REARM.into(), record));
    }
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")?;
    current.boot_rearm_pending = request.is_some();
    Ok(())
}

pub(super) fn claim_boot(
    state: &Path,
    owner: u32,
    boot: Option<i64>,
    enabled: bool,
    resident_session: Option<&str>,
) -> Result<bool, &'static str> {
    let boot = boot.filter(|epoch| *epoch > 0);
    let _lock = lock_session(state, owner)?.ok_or("daemon_session_missing")?;
    let (mut doc, supervisor) = read_session(state, owner)?.unwrap_or_else(|| {
        (
            Json::object([
                ("schema_version", Json::Int(1)),
                ("label", Json::String(super::plist::LABEL.into())),
                ("phase", Json::String(PHASE_DIRECT.into())),
                ("result", Json::Null),
            ]),
            Supervisor::new(PHASE_DIRECT),
        )
    });
    let previous = match object_get(&doc, "boot_id") {
        Some(Json::Int(previous)) => Some(*previous),
        None | Some(Json::Null) => None,
        _ => return Err("daemon_boot_id_untrusted"),
    };
    let grant = object_get(&doc, REARM);
    let new_boot = boot.is_some() && previous != boot;
    if grant.is_none() && !new_boot {
        return Ok(false);
    }
    let next_session = resident_session.filter(|id| super::power::valid_boot_session(id));
    if supervisor.boot_rearm_pending
        && next_session.is_some_and(|id| {
            grant
                .and_then(|g| object_get(g, "boot_session"))
                .and_then(Json::as_str)
                .is_some_and(|from| id.eq_ignore_ascii_case(from))
        })
    {
        return Ok(false);
    }
    let suppressed = supervisor
        .result
        .as_deref()
        .is_some_and(|r| SUPPRESS_BOOT.contains(&r));
    // Only a matching kernel session can keep a grant across a reload.
    // Ambiguous or missing boot identity must not defer it to a later boot.
    let can_start = new_boot
        && enabled
        && !recoverable(&supervisor.phase)
        && if grant.is_some() {
            supervisor.boot_rearm_pending && next_session.is_some()
        } else {
            !suppressed
        };
    // Consume the boot even when takeover is disabled, pending, or refused.
    // A KeepAlive restart, config edit, or later wake cannot replay it.
    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    pairs.retain(|(k, _)| k != REARM);
    if let Some(boot) = boot {
        upsert(pairs, "boot_id", Json::Int(boot));
    }
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")?;
    Ok(can_start)
}

// Fence readers must use the exact staged generation, not a later global
// pin or a state directory that merely happens to have a successful result.
pub(super) fn fence_pending(
    state: &Path,
    owner: u32,
    ticket: &str,
    snapshot: &str,
) -> Result<bool, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("authority_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("authority_session_missing")?;
    if object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || pinned_snapshot(&doc)? != snapshot
    {
        return Err("authority_generation_changed");
    }
    super::rollback::check_named_snapshot(state, snapshot)
        .map_err(|_| "authority_snapshot_untrusted")?;
    if recoverable(&sup.phase) {
        return Ok(true);
    }
    // Only durable successful restoration or a never-authorized start
    // permits moving authority to another state. Unknown results stay fenced.
    let restored = sup.phase == PHASE_ROLLED_BACK
        && sup.last_rollback.as_deref() == Some("rollback_restored")
        && matches!(object_get(&doc, "rollback_checks"), Some(Json::Array(checks)) if checks.is_empty());
    let never_mutated = sup.phase == PHASE_DIRECT
        && object_get(&doc, "mutation_eligible") == Some(&Json::Bool(false));
    if !restored && !never_mutated {
        return Err("authority_recovery_unconfirmed");
    }
    Ok(false)
}

pub(super) fn current(state: &Path, owner: u32) -> Result<Supervisor, &'static str> {
    let _lock = lock_session(state, owner)?;
    Ok(read_session(state, owner)?.map_or_else(|| Supervisor::new(PHASE_DIRECT), |(_, sup)| sup))
}

pub(super) fn with_acceptance_outcome<T>(
    state: &Path,
    owner: u32,
    ticket: &str,
    snapshot: &str,
    action: impl FnOnce() -> T,
) -> Result<T, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, _) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || pinned_snapshot(&doc)? != snapshot
    {
        return Err("watch_session_changed");
    }
    Ok(action())
}

// A late controller must not report a newer generation's successful
// recovery as its own. Validate the ticket and the session's own pinned
// snapshot under the lock before reusing a terminal result.
pub(super) fn watch_outcome(
    state: &Path,
    owner: u32,
    ticket: &str,
    expected_snapshot: Option<&str>,
) -> Result<Supervisor, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if !ticket_ok(ticket) || object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
    {
        return Err("watch_session_changed");
    }
    let snapshot = pinned_snapshot(&doc)?;
    if expected_snapshot.is_some_and(|expected| snapshot != expected) {
        return Err("watch_session_changed");
    }
    super::rollback::check_named_snapshot(state, snapshot)
        .map_err(|_| "watch_snapshot_unreadable")?;
    Ok(sup)
}

pub(super) fn acceptance_outcome(
    state: &Path,
    owner: u32,
    ticket: &str,
    snapshot: &str,
) -> Result<Supervisor, &'static str> {
    watch_outcome(state, owner, ticket, Some(snapshot))
}

pub(super) fn acceptance_generation(
    state: &Path,
    owner: u32,
    ticket: &str,
) -> Result<(String, i64), &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if !ticket_ok(ticket)
        || object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || object_get(&doc, "acceptance_guard") != Some(&Json::Bool(true))
        || sup.phase != PHASE_STARTING
        || object_get(&doc, "mutation_eligible") != Some(&Json::Bool(false))
    {
        return Err("watch_session_changed");
    }
    let snapshot = pinned_snapshot(&doc)?;
    super::rollback::check_named_snapshot(state, snapshot)
        .map_err(|_| "watch_snapshot_unreadable")?;
    match object_get(&doc, "rollback_deadline_unix") {
        Some(Json::Int(deadline)) if *deadline > 0 => Ok((snapshot.into(), *deadline)),
        _ => Err("watch_deadline_invalid"),
    }
}

pub(super) fn watch_deadline(
    state: &Path,
    owner: u32,
    ticket: &str,
) -> Result<Option<i64>, &'static str> {
    if !ticket_ok(ticket) {
        return Err("watch_ticket_invalid");
    }
    let _lock = lock_session(state, owner)?.ok_or("watch_session_missing")?;
    let (doc, sup) = read_session(state, owner)?.ok_or("watch_session_missing")?;
    if object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || sup.phase != PHASE_STARTING
    {
        return Err("watch_session_changed");
    }
    let name = pinned_snapshot(&doc)?;
    super::rollback::check_named_snapshot(state, name).map_err(|_| "watch_snapshot_unreadable")?;
    match object_get(&doc, "rollback_deadline_unix") {
        Some(Json::Null) => Ok(None),
        Some(Json::Int(deadline)) if *deadline > 0 => Ok(Some(*deadline)),
        _ => Err("watch_deadline_invalid"),
    }
}

fn uncommitted_start(doc: &Json, supervisor: &Supervisor) -> bool {
    supervisor.phase == PHASE_STARTING
        && object_get(doc, "watch_ticket")
            .and_then(Json::as_str)
            .is_some_and(ticket_ok)
        && object_get(doc, "mutation_eligible") == Some(&Json::Bool(false))
}

pub(super) fn watch_restore(
    state: &Path,
    owner: u32,
    ticket: &str,
    outcome: &str,
    health_failure: Option<&str>,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<Option<Supervisor>, &'static str> {
    if !ticket_ok(ticket) {
        return Err("watch_ticket_invalid");
    }
    let Some(_lock) = lock_session(state, owner)? else {
        return Ok(None);
    };
    let Some((doc, mut sup)) = read_session(state, owner)? else {
        return Ok(None);
    };
    if object_get(&doc, "watch_ticket").and_then(Json::as_str) != Some(ticket)
        || !recoverable(&sup.phase)
    {
        return Ok(None);
    }
    let name = pinned_snapshot(&doc)?;
    if uncommitted_start(&doc, &sup) {
        // The controller never passed the guarded mutation boundary. Restoring
        // an old snapshot would itself be an unnecessary network mutation.
        sup = Supervisor::new(PHASE_DIRECT);
        sup.result = Some("start_abandoned".into());
        save_outcome(state, doc, &sup)?;
        return Ok(Some(sup));
    }
    let reason = if sup.phase == PHASE_NEEDS_ROLLBACK {
        sup.result.clone().unwrap_or_else(|| outcome.to_owned())
    } else {
        outcome.to_owned()
    };
    if sup.phase != PHASE_NEEDS_ROLLBACK {
        sup.health_failure = health_failure.map(str::to_owned);
    }
    // Publish recovery intent before invoking any external command. If a
    // guard is killed mid-restore, the survivor knows which generation and
    // trigger were being recovered, and no new takeover may begin.
    if sup.phase != PHASE_NEEDS_ROLLBACK {
        sup.phase = PHASE_NEEDS_ROLLBACK.into();
        sup.result = Some(reason.clone());
        sup.last_rollback = None;
        save_outcome(state, doc.clone(), &sup)?;
    }
    let restored = restore(name);
    sup.finish(&reason, &restored.result);
    sup.rollback_checks = restored.checks;
    save_outcome(state, doc, &sup)?;
    Ok(Some(sup))
}

fn pinned_snapshot(doc: &Json) -> Result<&str, &'static str> {
    object_get(doc, "snapshot_name")
        .and_then(Json::as_str)
        .filter(|name| super::rollback::snapshot_name_ok(name))
        .ok_or("daemon_session_snapshot_untrusted")
}

pub(super) fn recover(
    state: &Path,
    now: i64,
    owner: u32,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<Supervisor, &'static str> {
    let _lock = lock_session(state, owner)?;
    let Some((doc, mut supervisor)) = read_session(state, owner)? else {
        return Ok(Supervisor::new(PHASE_DIRECT));
    };
    let phase = supervisor.phase.as_str();
    if !recoverable(phase) {
        return Ok(supervisor);
    }
    if uncommitted_start(&doc, &supervisor) {
        supervisor = Supervisor::new(PHASE_DIRECT);
        supervisor.result = Some("start_abandoned".into());
        save_outcome(state, doc, &supervisor)?;
        return Ok(supervisor);
    }
    let snapshot = pinned_snapshot(&doc)?;
    let prior = supervisor
        .result
        .as_deref()
        .filter(|prior| phase == PHASE_NEEDS_ROLLBACK && SUPPRESS_BOOT.contains(prior));
    let result = if let Some(prior) = prior {
        prior
    } else if matches!(phase, PHASE_ACTIVE | PHASE_STARTING)
        && matches!(object_get(&doc, "rollback_deadline_unix"), Some(Json::Int(deadline)) if now >= *deadline)
    {
        "rollback_after"
    } else {
        "recovered_leftovers"
    }
    .to_string();

    let restored = restore(snapshot);
    supervisor.finish(&result, &restored.result);
    supervisor.rollback_checks = restored.checks;
    save_outcome(state, doc, &supervisor)?;
    Ok(supervisor)
}

/// Explicit upgrade recovery for a pending generation only. The old daemon
/// rereads this same record under this lock before retrying or stopping.
pub(super) fn upgrade_recovery(
    state: &Path,
    owner: u32,
    expected: &str,
    apply: bool,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<Supervisor, &'static str> {
    let _lock = lock_session(state, owner)?.ok_or("daemon_session_missing")?;
    let (doc, mut sup) = read_session(state, owner)?.ok_or("daemon_session_missing")?;
    if sup.phase != PHASE_NEEDS_ROLLBACK {
        return Err("upgrade_recovery_not_pending");
    }
    let snapshot = pinned_snapshot(&doc)?;
    if snapshot != expected {
        return Err("upgrade_recovery_snapshot_changed");
    }
    let pin = super::rollback::read_pin(state).map_err(|_| "upgrade_recovery_pin_unavailable")?;
    if pin != snapshot {
        return Err("upgrade_recovery_pin_mismatch");
    }
    super::rollback::check_named_snapshot(state, snapshot)
        .map_err(|_| "upgrade_recovery_snapshot_untrusted")?;
    if apply {
        let outcome = restore(snapshot);
        let reason = sup
            .result
            .clone()
            .unwrap_or_else(|| "upgrade_recovery".into());
        sup.finish(&reason, &outcome.result);
        sup.rollback_checks = outcome.checks;
        save_outcome(state, doc, &sup)?;
    }
    Ok(sup)
}

pub(super) fn stop(
    state: &Path,
    owner: u32,
    supervisor: &mut Supervisor,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<String, &'static str> {
    if !recoverable(&supervisor.phase) {
        return Ok("not_active".into());
    }
    let _lock = lock_session(state, owner)?;
    let (doc, saved) = read_session(state, owner)?.ok_or("daemon_session_missing")?;
    if saved.phase == PHASE_ROLLED_BACK
        && saved.last_rollback.as_deref() == Some("rollback_restored")
    {
        *supervisor = saved;
        return Ok("rollback_restored".into());
    }
    if !recoverable(&saved.phase) {
        return Err("daemon_session_conflict");
    }
    if uncommitted_start(&doc, &saved) {
        let mut stopped = Supervisor::new(PHASE_DIRECT);
        stopped.result = Some("stopped".into());
        save_outcome(state, doc, &stopped)?;
        *supervisor = stopped;
        return Ok("not_active".into());
    }
    let snapshot = pinned_snapshot(&doc)?;
    let mut next = supervisor.clone();
    let restored = restore(snapshot);
    let (_, result) = next.stop(&restored.result);
    next.rollback_checks = restored.checks;
    save_outcome(state, doc, &next)?;
    *supervisor = next;
    Ok(result)
}

fn save_outcome(state: &Path, mut doc: Json, supervisor: &Supervisor) -> Result<(), &'static str> {
    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    pairs.retain(|(k, _)| k != REARM);
    let as_json = |value: &Option<String>| value.clone().map_or(Json::Null, Json::String);
    upsert(pairs, "phase", Json::String(supervisor.phase.clone()));
    upsert(pairs, "result", as_json(&supervisor.result));
    upsert(
        pairs,
        "last_rollback_result",
        as_json(&supervisor.last_rollback),
    );
    upsert(
        pairs,
        "last_health_failure",
        as_json(&supervisor.health_failure),
    );
    upsert(
        pairs,
        "rollback_checks",
        Json::Array(
            supervisor
                .rollback_checks
                .iter()
                .cloned()
                .map(Json::String)
                .collect(),
        ),
    );
    upsert(pairs, "rollback_deadline_unix", Json::Null);
    upsert(pairs, "tailnet_interface", Json::Null);
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &state.join(SESSION_FILE), &text)
        .map_err(|_| "daemon_session_write_failed")
}

fn write_session(state: &Path, path: &Path, text: &str) -> std::io::Result<()> {
    write_private(state, path, text, true)
}

pub(super) fn write_private(
    state: &Path,
    path: &Path,
    text: &str,
    replace: bool,
) -> std::io::Result<()> {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let name = state.join(format!(
        ".{}.{}.{tick}.{seq}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&name)?;
    let result = (|| {
        writeln!(file, "{text}")?;
        file.sync_all()?;
        if replace {
            fs::rename(&name, path)?;
        } else {
            fs::hard_link(&name, path)?;
            fs::remove_file(&name)?;
        }
        fs::File::open(state)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(&name);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::write_fixture;
    use std::cell::Cell;
    use std::os::unix::fs::{symlink, DirBuilderExt};
    use std::path::PathBuf;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let tick = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let seq = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(format!("nmd-session-{}-{tick}-{seq}", std::process::id()));
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join(SESSION_FILE)
        }

        fn seed(&self, phase: &str, result: &str, deadline: i64) {
            write_fixture(
                self.file(),
                format!(r#"{{"schema_version":1,"label":"io.github.zzzhty.nmd-daemon","boot_id":"old-boot","phase":"{phase}","result":"{result}","rollback_deadline_unix":{deadline},"tailnet_interface":"utun9","snapshot_name":"pre-start-20261213T000001Z.json"}}"#),
            )
            .unwrap();
        }

        fn recover(
            &self,
            now: i64,
            restore: impl FnOnce(&str) -> super::super::rollback::Outcome,
        ) -> Result<Supervisor, &'static str> {
            recover(&self.0, now, unsafe { libc::geteuid() }, restore)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn expired_test_deadline_survives_recovery_without_becoming_a_future_timer() {
        let state = Fixture::new();
        state.seed(PHASE_STARTING, "old", 10);
        let report = state
            .recover(10, |name| {
                assert_eq!(name, "pre-start-20261213T000001Z.json");
                "rollback_restored".into()
            })
            .unwrap();
        assert_eq!(report.result.as_deref(), Some("rollback_after"));
        assert_eq!(report.phase, PHASE_ROLLED_BACK);
        let doc = parse_json(&fs::read_to_string(state.file()).unwrap(), true).unwrap();
        for (key, expected) in [
            ("boot_id", Json::String("old-boot".into())),
            (
                "snapshot_name",
                Json::String("pre-start-20261213T000001Z.json".into()),
            ),
            ("rollback_deadline_unix", Json::Null),
            ("tailnet_interface", Json::Null),
        ] {
            assert_eq!(object_get(&doc, key), Some(&expected));
        }
        let restarted = state
            .recover(11, |_| panic!("must not redo completed restore"))
            .unwrap();
        assert_eq!(restarted.phase, PHASE_ROLLED_BACK);
        assert_eq!(restarted.result, report.result);
    }

    #[test]
    fn dirty_dns_remains_pending_and_next_restore_preserves_the_failure_reason() {
        let state = Fixture::new();
        state.seed(PHASE_NEEDS_ROLLBACK, "critical_failures", 10);
        let attempts = Cell::new(0);
        for (result, expected_phase) in [
            ("rollback_blocked_dirty_dns", PHASE_NEEDS_ROLLBACK),
            ("rollback_restored", PHASE_ROLLED_BACK),
        ] {
            let supervisor = state
                .recover(20, |_| {
                    attempts.set(attempts.get() + 1);
                    result.into()
                })
                .unwrap();
            assert_eq!(supervisor.phase, expected_phase);
            assert_eq!(supervisor.result.as_deref(), Some("critical_failures"));
            assert_eq!(supervisor.last_rollback.as_deref(), Some(result));
        }
        assert_eq!(attempts.get(), 2);
    }

    #[test]
    fn recovery_persists_health_failure_and_replaces_retry_codes() {
        let state = Fixture::new();
        state.seed(PHASE_NEEDS_ROLLBACK, "critical_failures", 10);
        let uid = unsafe { libc::geteuid() };
        let (doc, mut sup) = read_session(&state.0, uid).unwrap().unwrap();
        sup.health_failure = Some("tailscale_not_ready".into());
        save_outcome(&state.0, doc, &sup).unwrap();

        let pending = state
            .recover(20, |_| super::super::rollback::Outcome {
                result: "rollback_waiting_for_tailscale".into(),
                checks: vec!["tailnet_interface_changed".into()],
            })
            .unwrap();
        assert_eq!(pending.phase, PHASE_NEEDS_ROLLBACK);
        let saved = current(&state.0, uid).unwrap();
        assert_eq!(saved.rollback_checks, ["tailnet_interface_changed"]);
        assert_eq!(saved.health_failure.as_deref(), Some("tailscale_not_ready"));
        let recovered = state.recover(40, |_| "rollback_restored".into()).unwrap();
        assert_eq!(recovered.phase, PHASE_ROLLED_BACK);
        assert_eq!(recovered.result.as_deref(), Some("critical_failures"));
        assert_eq!(recovered.health_failure, saved.health_failure);
        assert!(recovered.rollback_checks.is_empty());
    }

    #[test]
    fn staged_upgrade_only_recovers_the_verified_pending_generation() {
        use std::cell::Cell;
        let state = Fixture::new();
        let uid = unsafe { libc::geteuid() };
        let snapshot = "pre-start-20261213T000001Z.json";
        let pin = state.0.join("rollback-pin.json");
        let check = |name, apply| {
            upgrade_recovery(&state.0, uid, name, apply, |_| {
                panic!("must not run network recovery")
            })
        };
        state.seed(PHASE_ACTIVE, "critical_failures", 10);
        assert_eq!(check(snapshot, true), Err("upgrade_recovery_not_pending"));
        state.seed(PHASE_NEEDS_ROLLBACK, "critical_failures", 10);
        assert_eq!(
            check("pre-start-20261213T000002Z.json", true),
            Err("upgrade_recovery_snapshot_changed")
        );
        assert_eq!(
            check(snapshot, true),
            Err("upgrade_recovery_pin_unavailable")
        );
        write_fixture(&pin, r#"{"snapshot":"pre-start-20261213T000002Z.json"}"#).unwrap();
        assert_eq!(check(snapshot, true), Err("upgrade_recovery_pin_mismatch"));
        write_fixture(&pin, format!(r#"{{"snapshot":"{snapshot}"}}"#)).unwrap();
        assert_eq!(
            check(snapshot, true),
            Err("upgrade_recovery_snapshot_untrusted")
        );
        write_fixture(state.0.join(snapshot), r#"{"schema_version":1,"kind":"macos_pre_start_snapshot","tailscale":{"prefs":{"status":"observed"}},"dns":{"services":[]}}"#).unwrap();
        let before = fs::read(state.file()).unwrap();
        let pin_before = fs::read(&pin).unwrap();
        assert_eq!(check(snapshot, false).unwrap().phase, PHASE_NEEDS_ROLLBACK);
        assert_eq!(fs::read(state.file()).unwrap(), before);

        let runs = Cell::new(0);
        let mut old_daemon = current(&state.0, uid).unwrap();
        for (result, phase) in [
            ("rollback_incomplete", PHASE_NEEDS_ROLLBACK),
            ("rollback_restored", PHASE_ROLLED_BACK),
        ] {
            let sup = upgrade_recovery(&state.0, uid, snapshot, true, |name| {
                assert_eq!(name, snapshot);
                runs.set(runs.get() + 1);
                result.into()
            })
            .unwrap();
            assert_eq!(sup.phase, phase);
            assert_eq!(sup.result.as_deref(), Some("critical_failures"));
        }
        assert_eq!(runs.get(), 2);
        assert_eq!(fs::read(&pin).unwrap(), pin_before);
        assert_eq!(check(snapshot, true), Err("upgrade_recovery_not_pending"));
        assert_eq!(
            stop(&state.0, uid, &mut old_daemon, |_| panic!(
                "old daemon must not restore again"
            )),
            Ok("rollback_restored".into())
        );
        assert_eq!(old_daemon.phase, PHASE_ROLLED_BACK);
    }

    #[test]
    fn stop_retries_the_same_snapshot_and_persists_its_result() {
        let state = Fixture::new();
        state.seed(PHASE_ACTIVE, "old", 42);
        let mut supervisor = Supervisor::new(PHASE_ACTIVE);
        let uid = unsafe { libc::geteuid() };
        for result in ["rollback_blocked_dirty_dns", "rollback_restored"] {
            assert_eq!(
                stop(&state.0, uid, &mut supervisor, |name| {
                    assert_eq!(name, "pre-start-20261213T000001Z.json");
                    result.into()
                }),
                Ok(result.into())
            );
        }
        let reloaded = state
            .recover(0, |_| panic!("stop was already persisted"))
            .unwrap();
        assert_eq!(reloaded.phase, PHASE_ROLLED_BACK);
        assert_eq!(reloaded.result.as_deref(), Some("manual_stop"));
        assert_eq!(reloaded.last_rollback.as_deref(), Some("rollback_restored"));
    }

    #[test]
    fn unfinished_session_without_its_own_snapshot_never_rolls_back_latest() {
        let state = Fixture::new();
        state.seed(PHASE_STARTING, "old", 30);
        let doc = fs::read_to_string(state.file())
            .unwrap()
            .replace("pre-start-20261213T000001Z.json", "../not-a-snapshot");
        write_fixture(state.file(), doc).unwrap();
        assert_eq!(
            state.recover(0, |_| panic!("must not restore a different snapshot")),
            Err("daemon_session_snapshot_untrusted")
        );
    }

    const CURRENT: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    const NEXT: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
    const SNAPSHOT: &str = "pre-start-20261213T000001Z.json";

    fn restored_failure() -> Fixture {
        let state = Fixture::new();
        write_fixture(state.file(), r#"{
            "schema_version":1,"label":"io.github.zzzhty.nmd-daemon","boot_id":41,
            "phase":"rolled_back","result":"critical_failures","last_health_failure":"tailscale_stopped",
            "last_rollback_result":"rollback_restored","rollback_checks":[],"rollback_deadline_unix":null,
            "snapshot_name":"pre-start-20261213T000001Z.json","mutation_eligible":true,
            "watch_ticket":"0123456789abcdef0123456789abcdef"
        }"#).unwrap();
        write_fixture(
            state.0.join("rollback-pin.json"),
            format!(r#"{{"schema_version":1,"snapshot":"{SNAPSHOT}"}}"#),
        )
        .unwrap();
        write_fixture(state.0.join(SNAPSHOT), r#"{
            "schema_version":1,"kind":"macos_pre_start_snapshot",
            "tailscale":{"prefs":{"status":"observed","CorpDNS":true,"ExitNodeAllowLANAccess":false}},
            "dns":{"services":[{"service":"Wi-Fi","status":"observed","dnsservers":[]}]}
        }"#).unwrap();
        state
    }

    #[test]
    fn rearm_only_permits_the_next_real_boot_and_preserves_the_failure() {
        let state = restored_failure();
        let uid = unsafe { libc::geteuid() };
        let claim = |now, session| claim_boot(&state.0, uid, Some(now), true, Some(session));
        assert_eq!(claim(42, CURRENT), Ok(false));
        let mut saved = current(&state.0, uid).unwrap();
        assert_eq!(
            stop(&state.0, uid, &mut saved, |_| panic!("idle stop")),
            Ok("not_active".into())
        );
        let before = saved.clone();
        set_rearm(
            &state.0,
            uid,
            &mut saved,
            Some((42, CURRENT, RearmCause::TailscaleFailure)),
        )
        .unwrap();
        assert!(saved.boot_rearm_pending);
        assert_eq!(claim(42, CURRENT), Ok(false));
        assert_eq!(claim(43, CURRENT), Ok(false)); // clock change, same kernel session
        assert_eq!(claim(44, NEXT), Ok(true));
        assert_eq!(claim(44, NEXT), Ok(false));
        assert_eq!(claim(45, "cccccccc-cccc-4ccc-8ccc-cccccccccccc"), Ok(false));
        assert_eq!(current(&state.0, uid).unwrap(), before);
    }

    #[test]
    fn manual_stop_requires_explicit_single_use_rearm_and_a_clean_generation() {
        let uid = unsafe { libc::geteuid() };
        for case in [
            "valid",
            "wrong_cause",
            "missing_health",
            "pin_changed",
            "incomplete",
            "stale_failure",
            "changed_result",
        ] {
            let state = restored_failure();
            let manual = Some((41, CURRENT, RearmCause::ManualStop));
            let mut guard = current(&state.0, uid).unwrap();
            assert!(set_rearm(&state.0, uid, &mut guard, manual).is_err());
            let (mut doc, _) = read_session(&state.0, uid).unwrap().unwrap();
            let Json::Object(ref mut pairs) = doc else {
                unreachable!()
            };
            upsert(pairs, "result", Json::String("manual_stop".into()));
            upsert(pairs, "last_health_failure", Json::Null);
            match case {
                "wrong_cause" => upsert(pairs, "result", Json::String("rollback_after".into())),
                "missing_health" => pairs.retain(|(k, _)| k != "last_health_failure"),
                "pin_changed" => write_fixture(state.0.join("rollback-pin.json"), "{}").unwrap(),
                "incomplete" => upsert(
                    pairs,
                    "rollback_checks",
                    Json::Array(vec![Json::String("dns".into())]),
                ),
                "stale_failure" => upsert(
                    pairs,
                    "last_health_failure",
                    Json::String("tailscale_stopped".into()),
                ),
                _ => {}
            }
            write_fixture(state.file(), dumps(&doc, None).unwrap()).unwrap();
            let mut guard = current(&state.0, uid).unwrap();
            assert!(set_rearm(
                &state.0,
                uid,
                &mut guard,
                Some((41, CURRENT, RearmCause::TailscaleFailure))
            )
            .is_err());
            if !matches!(case, "valid" | "changed_result") {
                assert!(
                    set_rearm(&state.0, uid, &mut guard, manual).is_err(),
                    "{case}"
                );
                assert_eq!(read_session(&state.0, uid).unwrap().unwrap().0, doc);
                continue;
            }
            let original = guard.clone();
            set_rearm(&state.0, uid, &mut guard, manual).unwrap();
            assert_eq!(
                claim_boot(&state.0, uid, Some(41), true, Some(CURRENT)),
                Ok(false)
            );
            assert!(current(&state.0, uid).unwrap().boot_rearm_pending);
            if case == "changed_result" {
                let (mut doc, _) = read_session(&state.0, uid).unwrap().unwrap();
                let Json::Object(ref mut pairs) = doc else {
                    unreachable!()
                };
                upsert(pairs, "result", Json::String("critical_failures".into()));
                upsert(
                    pairs,
                    "last_health_failure",
                    Json::String("tailscale_stopped".into()),
                );
                write_fixture(state.file(), dumps(&doc, None).unwrap()).unwrap();
            }
            assert_eq!(
                claim_boot(&state.0, uid, Some(42), true, Some(NEXT)),
                Ok(case == "valid")
            );
            assert_eq!(
                claim_boot(&state.0, uid, Some(42), true, Some(NEXT)),
                Ok(false)
            );
            assert!(!current(&state.0, uid).unwrap().boot_rearm_pending);
            if case == "valid" {
                assert_eq!(current(&state.0, uid).unwrap(), original);
            }
        }
    }

    #[test]
    fn rearm_rejects_missing_or_stale_recovery_evidence() {
        let uid = unsafe { libc::geteuid() };
        for (key, value) in [
            ("phase", Json::String("needs_rollback".into())),
            ("phase", Json::String("active".into())),
            ("phase", Json::String("starting".into())),
            ("result", Json::String("manual_stop".into())),
            ("result", Json::String("rollback_after".into())),
            (
                "last_rollback_result",
                Json::String("rollback_incomplete".into()),
            ),
            ("last_health_failure", Json::Null),
            (
                "last_health_failure",
                Json::String("mihomo_socks_dial".into()),
            ),
            ("rollback_checks", Json::Null),
            ("rollback_checks", Json::Array(vec![Json::Bool(false)])),
            ("mutation_eligible", Json::Bool(false)),
            ("rollback_deadline_unix", Json::Int(100)),
            ("watch_ticket", Json::String("invalid".into())),
            ("boot_id", Json::Int(15)),
        ] {
            let state = restored_failure();
            let (mut doc, _) = read_session(&state.0, uid).unwrap().unwrap();
            let Json::Object(ref mut pairs) = doc else {
                unreachable!()
            };
            upsert(pairs, key, value);
            write_fixture(state.file(), dumps(&doc, None).unwrap()).unwrap();
            let mut guard = current(&state.0, uid).unwrap();
            assert!(
                set_rearm(
                    &state.0,
                    uid,
                    &mut guard,
                    Some((41, CURRENT, RearmCause::TailscaleFailure))
                )
                .is_err(),
                "{key}"
            );
            assert_eq!(read_session(&state.0, uid).unwrap().unwrap().0, doc);
        }
    }

    #[test]
    fn rearm_cancellation_disabled_policy_and_changed_pin_fail_closed() {
        let uid = unsafe { libc::geteuid() };
        for case in [
            "cancel",
            "disabled",
            "missing_uuid",
            "missing_epoch",
            "same_epoch_new_uuid",
            "pin_changed",
            "snapshot_changed",
            "unobserved_prefs",
            "missing_prefs_fields",
            "missing_dns_services",
            "new_generation",
        ] {
            let state = restored_failure();
            let mut guard = current(&state.0, uid).unwrap();
            set_rearm(
                &state.0,
                uid,
                &mut guard,
                Some((41, CURRENT, RearmCause::TailscaleFailure)),
            )
            .unwrap();
            assert!(current(&state.0, uid).unwrap().boot_rearm_pending);
            match case {
                "cancel" => set_rearm(&state.0, uid, &mut guard, None).unwrap(),
                "pin_changed" => write_fixture(
                    state.0.join("rollback-pin.json"),
                    r#"{"snapshot":"pre-start-20261213T000002Z.json"}"#,
                )
                .unwrap(),
                "snapshot_changed" => write_fixture(state.0.join(SNAPSHOT), "{}").unwrap(),
                "unobserved_prefs" | "missing_prefs_fields" | "missing_dns_services" => {
                    let snapshot = state.0.join(SNAPSHOT);
                    let text = fs::read_to_string(&snapshot).unwrap();
                    let bad = match case {
                        "unobserved_prefs" => text.replacen("observed", "unknown", 1),
                        "missing_prefs_fields" => text.replace("CorpDNS", "unrecognized"),
                        _ => text.replace(
                            r#"[{"service":"Wi-Fi","status":"observed","dnsservers":[]}]"#,
                            "[]",
                        ),
                    };
                    write_fixture(snapshot, bad).unwrap();
                }
                "new_generation" => {
                    let (mut doc, _) = read_session(&state.0, uid).unwrap().unwrap();
                    let Json::Object(ref mut pairs) = doc else {
                        unreachable!()
                    };
                    upsert(
                        pairs,
                        "watch_ticket",
                        Json::String("2123456789abcdef0123456789abcdef".into()),
                    );
                    write_fixture(state.file(), dumps(&doc, None).unwrap()).unwrap();
                }
                _ => {}
            }
            let session = (case != "missing_uuid").then_some(NEXT);
            if matches!(
                case,
                "pin_changed"
                    | "unobserved_prefs"
                    | "snapshot_changed"
                    | "missing_prefs_fields"
                    | "missing_dns_services"
            ) {
                let mut guard = current(&state.0, uid).unwrap();
                assert!(
                    set_rearm(
                        &state.0,
                        uid,
                        &mut guard,
                        Some((41, CURRENT, RearmCause::TailscaleFailure))
                    )
                    .is_err(),
                    "{case}"
                );
            }
            let epoch = match case {
                "missing_epoch" => None,
                "same_epoch_new_uuid" => Some(41),
                _ => Some(42),
            };
            assert_eq!(
                claim_boot(&state.0, uid, epoch, case != "disabled", session),
                Ok(false),
                "{case}"
            );
            assert!(
                !current(&state.0, uid).unwrap().boot_rearm_pending,
                "{case}"
            );
            assert_eq!(
                claim_boot(&state.0, uid, Some(43), true, Some(NEXT)),
                Ok(false)
            );
        }
    }

    #[test]
    fn boot_claim_survives_restart_and_never_replays_after_recovery_or_enablement() {
        let state = Fixture::new();
        let uid = unsafe { libc::geteuid() };
        assert_eq!(claim_boot(&state.0, uid, None, true, None), Ok(false));
        assert!(!state.file().exists());
        assert_eq!(claim_boot(&state.0, uid, Some(10), false, None), Ok(false));
        assert_eq!(claim_boot(&state.0, uid, Some(10), true, None), Ok(false));
        assert_eq!(claim_boot(&state.0, uid, Some(11), true, None), Ok(true));
        assert_eq!(claim_boot(&state.0, uid, Some(11), true, None), Ok(false));

        use crate::jsonutil::parse_json;
        let pending = r#"{"schema_version":1,"label":"io.github.zzzhty.nmd-daemon","phase":"needs_rollback","result":"wake_restore","boot_id":11,"snapshot_name":"pre-start-20261213T000001Z.json"}"#;
        write_fixture(state.file(), pending).unwrap();
        assert_eq!(claim_boot(&state.0, uid, Some(12), true, None), Ok(false));
        let restored = state.recover(0, |_| "rollback_restored".into()).unwrap();
        assert_eq!(restored.phase, PHASE_ROLLED_BACK);
        assert_eq!(restored.result.as_deref(), Some("wake_restore"));
        assert_eq!(claim_boot(&state.0, uid, Some(12), true, None), Ok(false));
        assert_eq!(claim_boot(&state.0, uid, Some(13), true, None), Ok(false));
        let saved = parse_json(&fs::read_to_string(state.file()).unwrap(), true).unwrap();
        assert_eq!(object_get(&saved, "boot_id"), Some(&Json::Int(13)));
    }

    #[test]
    fn only_an_absent_session_is_treated_as_direct_without_evidence() {
        let state = Fixture::new();
        let no_restore = |_: &str| panic!("no valid rollback evidence");
        assert_eq!(state.recover(0, no_restore).unwrap().phase, PHASE_DIRECT);
        write_fixture(state.file(), br#"{"phase":"unexpected"}"#).unwrap();
        assert_eq!(state.recover(0, no_restore), Err("daemon_session_invalid"));
        fs::remove_file(state.file()).unwrap();
        symlink("missing", state.file()).unwrap();
        assert!(state.recover(0, no_restore).is_err());
    }
}
