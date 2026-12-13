//! Restart recovery for the native supervisor. It consumes the session written
//! by the Python daemon, but never starts a new takeover.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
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
];

pub(super) fn recover(
    state: &Path,
    now: i64,
    owner: u32,
    restore: impl FnOnce() -> String,
) -> Result<Supervisor, &'static str> {
    let path = state.join(SESSION_FILE);
    assert_private_ancestors(&path, &RealFs, default_aliases())
        .map_err(|_| "daemon_session_untrusted")?;
    let mut file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Supervisor::new(PHASE_DIRECT)),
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
    let mut doc = parse_json(&text, true).map_err(|_| "daemon_session_invalid")?;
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
    if !recoverable(phase) {
        return Ok(supervisor);
    }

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

    supervisor.finish(&result, &restore());
    let Json::Object(pairs) = &mut doc else {
        return Err("daemon_session_invalid");
    };
    upsert(pairs, "phase", Json::String(supervisor.phase.clone()));
    upsert(pairs, "result", Json::String(result));
    upsert(pairs, "rollback_deadline_unix", Json::Null);
    upsert(pairs, "tailnet_interface", Json::Null);
    let text = dumps(&sort_keys(&doc), Some(2)).map_err(|_| "daemon_session_invalid")?;
    write_session(state, &path, &text).map_err(|_| "daemon_session_write_failed")?;
    Ok(supervisor)
}

fn write_session(state: &Path, path: &Path, text: &str) -> std::io::Result<()> {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let name = state.join(format!(
        ".{SESSION_FILE}.{}.{tick}.{seq}",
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
        fs::rename(&name, path)?;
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
            fs::write(
                self.file(),
                format!(r#"{{"schema_version":1,"label":"io.github.zzzhty.nmd-daemon","boot_id":"old-boot","phase":"{phase}","result":"{result}","rollback_deadline_unix":{deadline},"tailnet_interface":"utun9","snapshot_name":"pinned.json"}}"#),
            )
            .unwrap();
        }

        fn recover(
            &self,
            now: i64,
            restore: impl FnOnce() -> String,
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
        let report = state.recover(10, || "rollback_restored".into()).unwrap();
        assert_eq!(report.result.as_deref(), Some("rollback_after"));
        assert_eq!(report.phase, PHASE_ROLLED_BACK);
        let doc = parse_json(&fs::read_to_string(state.file()).unwrap(), true).unwrap();
        for (key, expected) in [
            ("boot_id", Json::String("old-boot".into())),
            ("snapshot_name", Json::String("pinned.json".into())),
            ("rollback_deadline_unix", Json::Null),
            ("tailnet_interface", Json::Null),
        ] {
            assert_eq!(object_get(&doc, key), Some(&expected));
        }
        let restarted = state
            .recover(11, || panic!("must not redo completed restore"))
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
                .recover(20, || {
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
    fn only_an_absent_session_is_treated_as_direct_without_evidence() {
        let state = Fixture::new();
        let no_restore = || panic!("no valid rollback evidence");
        assert_eq!(state.recover(0, no_restore).unwrap().phase, PHASE_DIRECT);
        fs::write(state.file(), br#"{"phase":"unexpected"}"#).unwrap();
        assert_eq!(state.recover(0, no_restore), Err("daemon_session_invalid"));
        fs::remove_file(state.file()).unwrap();
        symlink("missing", state.file()).unwrap();
        assert!(state.recover(0, no_restore).is_err());
    }
}
