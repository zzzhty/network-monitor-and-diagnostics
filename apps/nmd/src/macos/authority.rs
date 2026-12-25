//! Durable cross-state native network authority. The caller holds the
//! installed controller lock throughout recovery/admission and staging.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{rollback, session, trust};
use crate::jsonutil::{dumps, object_get, parse_json, Json};

const FILE: &str = "controller-authority.json";
const LOCK: &str = "controller-authority.lock";

#[derive(PartialEq, Eq)]
struct State {
    path: PathBuf,
    dev: u64,
    ino: u64,
}

impl State {
    fn trusted(path: &Path, owner: u32) -> Result<Self, &'static str> {
        trust::assert_private_ancestors(path, &trust::RealFs, trust::default_aliases())
            .map_err(|_| "authority_state_untrusted")?;
        let meta = fs::symlink_metadata(path).map_err(|_| "authority_state_missing")?;
        if !meta.is_dir() || meta.uid() != owner || meta.mode() & 0o077 != 0 {
            return Err("authority_state_untrusted");
        }
        Ok(Self {
            path: path
                .canonicalize()
                .map_err(|_| "authority_state_untrusted")?,
            dev: meta.dev(),
            ino: meta.ino(),
        })
    }
}

struct Record {
    state: State,
    ticket: String,
    snapshot: String,
}

pub(super) struct Authority {
    directory: PathBuf,
    owner: u32,
}

impl Authority {
    pub(super) fn installed() -> Result<Self, &'static str> {
        let path = Path::new(super::plist::INSTALLED_DAEMON).with_file_name(FILE);
        super::plist::ancestors_trusted(&super::installed::ancestor_metas(&path)?)?;
        Ok(Self {
            directory: path.parent().unwrap().into(),
            owner: 0,
        })
    }

    // The authority lock is separate from the controller's lifetime lock:
    // independent recovery processes must be able to release a confirmed
    // terminal generation even if their controller is still alive.
    fn lock(&self) -> Result<fs::File, &'static str> {
        super::installed::private_lock(&self.directory.join(LOCK), self.owner, false)
    }

    // Re-read the evidence under its per-session lock. Never automatically
    // recover a different state: it may still have independent guards.
    // Pending same-state authority may be recovered by the existing startup
    // recovery routine; a fresh takeover requires confirmed completion.
    pub(super) fn admit(&self, state: &Path, recovering: bool) -> Result<(), &'static str> {
        let _lock = self.lock()?;
        let Some(record) = self.read()? else {
            return Ok(());
        };
        if session::fence_pending(
            &record.state.path,
            self.owner,
            &record.ticket,
            &record.snapshot,
        )? {
            if recovering && State::trusted(state, self.owner)? == record.state {
                return Ok(());
            }
            return Err("authority_recovery_pending");
        }
        self.remove()
    }

    fn read(&self) -> Result<Option<Record>, &'static str> {
        let file = self.directory.join(FILE);
        match fs::symlink_metadata(&file) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Ok(meta)
                if meta.is_file()
                    && meta.uid() == self.owner
                    && meta.nlink() == 1
                    && meta.mode() & 0o077 == 0 => {}
            _ => return Err("authority_record_untrusted"),
        }
        let text = rollback::read_limited(&file, 8192).map_err(|_| "authority_record_untrusted")?;
        let doc = parse_json(&text, true).map_err(|_| "authority_record_invalid")?;
        let get = |key| {
            object_get(&doc, key)
                .and_then(Json::as_str)
                .ok_or("authority_record_invalid")
        };
        if doc.as_object().is_none_or(|fields| fields.len() != 6)
            || object_get(&doc, "schema_version") != Some(&Json::Int(1))
        {
            return Err("authority_record_invalid");
        }
        let saved = State::trusted(Path::new(get("state")?), self.owner)?;
        if get("dev")? != saved.dev.to_string() || get("ino")? != saved.ino.to_string() {
            return Err("authority_state_changed");
        }
        let ticket = get("ticket")?;
        let snapshot = get("snapshot")?;
        if !session::ticket_ok(ticket) || !rollback::snapshot_name_ok(snapshot) {
            return Err("authority_record_invalid");
        }
        Ok(Some(Record {
            state: saved,
            ticket: ticket.into(),
            snapshot: snapshot.into(),
        }))
    }

    fn remove(&self) -> Result<(), &'static str> {
        let file = self.directory.join(FILE);
        // The generation is terminal. Removal is durable before another
        // owner stages a session; a crash cannot release a pending authority.
        fs::remove_file(&file).map_err(|_| "authority_release_failed")?;
        fs::File::open(&self.directory)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| "authority_release_failed")
    }

    // Called only after a session's recovery result has been committed.
    // A late watcher must never release a newer generation.
    pub(super) fn release(&self, state: &Path, ticket: Option<&str>) -> Result<(), &'static str> {
        let _lock = self.lock()?;
        let Some(record) = self.read()? else {
            return Ok(());
        };
        if ticket.is_some_and(|ticket| ticket != record.ticket)
            || State::trusted(state, self.owner)? != record.state
        {
            return Ok(());
        }
        if session::fence_pending(
            &record.state.path,
            self.owner,
            &record.ticket,
            &record.snapshot,
        )? {
            return Ok(());
        }
        self.remove()
    }

    // Independent manual rollback must not use a stale pin or bypass a
    // pending session in a different state directory. The authority lock
    // also prevents concurrent admission during a legacy rollback.
    pub(super) fn manual_rollback(
        &self,
        state: &Path,
        legacy: impl FnOnce() -> Result<rollback::RollbackReport, trust::TakeoverError>,
        recover: impl FnOnce(&str) -> Result<rollback::RollbackReport, trust::TakeoverError>,
    ) -> Result<rollback::RollbackReport, trust::TakeoverError> {
        let _lock = self.lock().map_err(trust::TakeoverError::new)?;
        let Some(record) = self.read().map_err(trust::TakeoverError::new)? else {
            return legacy();
        };
        if State::trusted(state, self.owner).map_err(trust::TakeoverError::new)? != record.state {
            return Err(trust::TakeoverError::new("authority_recovery_pending"));
        }
        let pending = session::fence_pending(
            &record.state.path,
            self.owner,
            &record.ticket,
            &record.snapshot,
        )
        .map_err(trust::TakeoverError::new)?;
        if !pending {
            self.remove().map_err(trust::TakeoverError::new)?;
            // The exact terminal session has already been settled.
            return Ok(rollback::RollbackReport {
                result: "rollback_restored".into(),
                snapshot: record.snapshot,
                steps: Vec::new(),
                failures: Vec::new(),
            });
        }
        let mut report = None;
        let mut recovery_error = None;
        let outcome = session::watch_restore(
            state,
            self.owner,
            &record.ticket,
            "manual_stop",
            None,
            |pin| match recover(pin) {
                Ok(value) => {
                    let outcome = rollback::Outcome::from(value.clone());
                    report = Some(value);
                    outcome
                }
                Err(error) => {
                    let outcome = rollback::Outcome {
                        result: format!("rollback_error:{}", error.code),
                        checks: vec![error.code.clone()],
                    };
                    recovery_error = Some(error);
                    outcome
                }
            },
        )
        .map_err(trust::TakeoverError::new)?;
        if !session::fence_pending(
            &record.state.path,
            self.owner,
            &record.ticket,
            &record.snapshot,
        )
        .map_err(trust::TakeoverError::new)?
        {
            self.remove().map_err(trust::TakeoverError::new)?;
        }
        if let Some(error) = recovery_error {
            return Err(error);
        }
        if let Some(report) = report {
            return Ok(report);
        }
        // Another guard may have restored first or abandoned uncommitted
        // eligibility. No second network mutation is necessary.
        if outcome.is_none_or(|sup| !super::phase::recoverable(&sup.phase)) {
            return Ok(rollback::RollbackReport {
                result: "rollback_restored".into(),
                snapshot: record.snapshot,
                steps: Vec::new(),
                failures: Vec::new(),
            });
        }
        Err(trust::TakeoverError::new("rollback_failed"))
    }

    pub(super) fn arm(
        &self,
        state: &Path,
        ticket: &str,
        snapshot: &str,
    ) -> Result<(), &'static str> {
        let _lock = self.lock()?;
        let state = State::trusted(state, self.owner)?;
        if !session::ticket_ok(ticket)
            || !rollback::snapshot_name_ok(snapshot)
            || !session::fence_pending(&state.path, self.owner, ticket, snapshot)?
        {
            return Err("authority_generation_changed");
        }
        let as_text = |value: &str| Json::String(value.to_owned());
        let path = state.path.to_str().ok_or("authority_state_untrusted")?;
        let record = Json::object([
            ("schema_version", Json::Int(1)),
            ("state", as_text(path)),
            ("dev", as_text(&state.dev.to_string())),
            ("ino", as_text(&state.ino.to_string())),
            ("ticket", as_text(ticket)),
            ("snapshot", as_text(snapshot)),
        ]);
        let text = dumps(&record, None).map_err(|_| "authority_record_invalid")?;
        session::write_private(&self.directory, &self.directory.join(FILE), &text, false)
            .map_err(|_| "authority_arm_failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{symlink, DirBuilderExt};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    const TICKET: &str = "1234567890abcdef1234567890abcdef";
    const SNAPSHOT: &str = "pre-start-20261225T000000Z.json";
    const OTHER: &str = "pre-start-20261225T000001Z.json";

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
                "nmd-authority-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            for path in [
                &root,
                &root.join("a"),
                &root.join("b"),
                &root.join("global"),
            ] {
                fs::DirBuilder::new().mode(0o700).create(path).unwrap();
            }
            Self(root)
        }
        fn authority(&self) -> Authority {
            Authority {
                directory: self.0.join("global"),
                owner: self.uid(),
            }
        }
        fn uid(&self) -> u32 {
            unsafe { libc::geteuid() }
        }
        fn stage(&self, dir: &Path, snapshot: &str) {
            session::stage_start(dir, self.uid(), TICKET, snapshot,
                &parse_json(r#"{"schema_version":1,"kind":"macos_pre_start_snapshot","tailscale":{"prefs":{}},"dns":{"services":[]}}"#, true).unwrap(), None).unwrap();
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn child_arm() {
        let Some(root) = std::env::var_os("NMD_AUTHORITY_TEST_ROOT") else {
            return;
        };
        let fixture = Fixture(PathBuf::from(root));
        let state = fixture.0.join("a");
        fixture.stage(&state, SNAPSHOT);
        fixture.authority().arm(&state, TICKET, SNAPSHOT).unwrap();
        session::commit_start(
            &state,
            fixture.uid(),
            TICKET,
            || Some(10),
            || Ok(()),
            || {
                fs::write(fixture.0.join("mutation-witness"), "mutated").unwrap();
            },
        )
        .unwrap();
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    #[test]
    fn killed_controller_leaves_cross_state_fence_until_exact_restore() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "macos::authority::tests::child_arm",
                "--nocapture",
            ])
            .env("NMD_AUTHORITY_TEST_ROOT", &fixture.0)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while !fixture.0.join("mutation-witness").exists() {
            assert!(child.try_wait().unwrap().is_none());
            assert!(Instant::now() < until, "child never armed");
            std::thread::sleep(Duration::from_millis(10));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let authority = fixture.authority();
        assert_eq!(authority.admit(&b, true), Err("authority_recovery_pending"));
        assert_eq!(
            authority.admit(&b, false),
            Err("authority_recovery_pending")
        );
        assert_eq!(
            authority.admit(&a, false),
            Err("authority_recovery_pending")
        );
        assert_eq!(authority.admit(&a, true), Ok(()));
        let restore = |_: &str| "rollback_incomplete".into();
        let sup = session::watch_restore(
            &a,
            fixture.uid(),
            TICKET,
            "watchdog_controller_lost",
            None,
            restore,
        )
        .unwrap()
        .unwrap();
        assert_eq!(sup.phase, super::super::phase::PHASE_NEEDS_ROLLBACK);
        assert_eq!(
            authority.admit(&b, false),
            Err("authority_recovery_pending")
        );
        session::watch_restore(
            &a,
            fixture.uid(),
            TICKET,
            "watchdog_controller_lost",
            None,
            |name| {
                assert_eq!(name, SNAPSHOT);
                "rollback_restored".into()
            },
        )
        .unwrap();
        assert_eq!(authority.admit(&b, false), Ok(()));
        fixture.stage(&b, OTHER);
        authority.arm(&b, TICKET, OTHER).unwrap();
        assert_eq!(authority.admit(&a, true), Err("authority_recovery_pending"));
    }

    #[test]
    fn aborted_before_mutation_releases_but_changed_generation_never_does() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        fixture.stage(&a, SNAPSHOT);
        fixture.authority().arm(&a, TICKET, SNAPSHOT).unwrap();
        session::abandon_uncommitted(&a, fixture.uid(), TICKET).unwrap();
        assert_eq!(fixture.authority().admit(&b, false), Ok(()));
        fixture.stage(&a, OTHER);
        fixture.authority().arm(&a, TICKET, OTHER).unwrap();
        session::abandon_uncommitted(&a, fixture.uid(), TICKET).unwrap();
        // An unrelated terminal receipt is not sufficient to clear the fence.
        let journal = a.join("daemon-session.json");
        let text = fs::read_to_string(&journal)
            .unwrap()
            .replace(OTHER, SNAPSHOT);
        fs::write(&journal, text).unwrap();
        assert_eq!(
            fixture.authority().admit(&b, false),
            Err("authority_generation_changed")
        );
    }

    #[test]
    fn independent_manual_restore_only_releases_exact_native_generation() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        let authority = fixture.authority();
        fixture.stage(&a, SNAPSHOT);
        authority.arm(&a, TICKET, SNAPSHOT).unwrap();
        session::commit_start(&a, fixture.uid(), TICKET, || Some(10), || Ok(()), || ()).unwrap();
        let no_legacy = || panic!("native authority must not use current global pin");
        let missing = authority.manual_rollback(&b, no_legacy, |_| panic!("wrong state"));
        assert_eq!(missing.unwrap_err().code, "authority_recovery_pending");
        let report = authority
            .manual_rollback(&a, no_legacy, |pin| {
                assert_eq!(pin, SNAPSHOT);
                Ok(rollback::RollbackReport {
                    result: "rollback_incomplete".into(),
                    snapshot: pin.into(),
                    steps: vec![],
                    failures: vec![],
                })
            })
            .unwrap();
        assert_eq!(report.result, "rollback_incomplete");
        assert!(authority.directory.join(FILE).exists());
        let report = authority
            .manual_rollback(&a, no_legacy, |pin| {
                assert_eq!(pin, SNAPSHOT);
                Ok(rollback::RollbackReport {
                    result: "rollback_restored".into(),
                    snapshot: pin.into(),
                    steps: vec![],
                    failures: vec![],
                })
            })
            .unwrap();
        assert_eq!(report.result, "rollback_restored");
        assert!(!authority.directory.join(FILE).exists());
        fs::remove_dir_all(&a).unwrap();
        assert_eq!(authority.admit(&b, false), Ok(()));
    }

    #[test]
    fn terminal_release_allows_cleanup_and_late_watch_cannot_remove_replacement() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        let authority = fixture.authority();
        fixture.stage(&a, SNAPSHOT);
        authority.arm(&a, TICKET, SNAPSHOT).unwrap();
        // Pending release request is a no-op.
        authority.release(&a, Some(TICKET)).unwrap();
        assert_eq!(
            authority.admit(&b, false),
            Err("authority_recovery_pending")
        );
        session::abandon_uncommitted(&a, fixture.uid(), TICKET).unwrap();
        authority.release(&a, Some(TICKET)).unwrap();
        fs::remove_dir_all(&a).unwrap();
        assert_eq!(authority.admit(&b, false), Ok(()));
        fixture.stage(&b, OTHER);
        authority.arm(&b, TICKET, OTHER).unwrap();
        // A stale watcher cannot release even a subsequently restored
        // session in another directory. A missing old directory fails closed.
        session::abandon_uncommitted(&b, fixture.uid(), TICKET).unwrap();
        assert!(authority.release(&a, Some(TICKET)).is_err());
        assert!(authority.directory.join(FILE).exists());
        authority.release(&b, Some(TICKET)).unwrap();
        assert!(!authority.directory.join(FILE).exists());
    }

    #[test]
    fn missing_replaced_or_untrusted_authority_state_fails_closed() {
        let fixture = Fixture::new();
        let a = fixture.0.join("a");
        let b = fixture.0.join("b");
        fixture.stage(&a, SNAPSHOT);
        let authority = fixture.authority();
        authority.arm(&a, TICKET, SNAPSHOT).unwrap();
        let file = authority.directory.join(FILE);
        let saved = fs::read_to_string(&file).unwrap();
        fs::remove_file(&file).unwrap();
        symlink(&a, &file).unwrap();
        assert_eq!(
            authority.admit(&b, false),
            Err("authority_record_untrusted")
        );
        fs::remove_file(&file).unwrap();
        session::write_private(&authority.directory, &file, &saved, false).unwrap();
        fs::rename(&a, fixture.0.join("old-a")).unwrap();
        assert_eq!(authority.admit(&b, false), Err("authority_state_missing"));
        fs::DirBuilder::new().mode(0o700).create(&a).unwrap();
        assert_eq!(authority.admit(&b, false), Err("authority_state_changed"));
    }
}
