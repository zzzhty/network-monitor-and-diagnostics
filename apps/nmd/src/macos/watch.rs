//! An independent watchdog for one persisted takeover generation. A closed
//! controller pipe, missing heartbeat or expired deadline drives rollback;
//! this process has no start or cutover operation.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::session::{watch_deadline, watch_restore};

pub(super) const READY: u8 = b'R';
pub(super) const PULSE: u8 = b'H';
const LEASE: Duration = Duration::from_secs(30);
const POLL_MS: i32 = 250;

pub(super) fn wall() -> Option<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs()
        .try_into()
        .ok()
}

pub(super) fn run(
    state: &Path,
    owner: u32,
    ticket: &str,
    input: impl Read + AsRawFd,
    output: impl Write,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<bool, &'static str> {
    run_with_lease(state, owner, ticket, input, output, LEASE, restore)
}

pub(super) fn wait(
    mut pipe: impl Read + AsRawFd,
    limit: Option<i64>,
    lease: Duration,
) -> &'static str {
    let mut last = Instant::now();
    let mut bytes = [0u8; 32];
    let mut fd = libc::pollfd {
        fd: pipe.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        if limit.is_some_and(|deadline| wall().is_none_or(|now| now >= deadline)) {
            return "rollback_after";
        }
        if last.elapsed() >= lease {
            return "watchdog_heartbeat_lost";
        }
        fd.revents = 0;
        let ready = unsafe { libc::poll(&mut fd, 1, POLL_MS) };
        if ready < 0 {
            if std::io::Error::last_os_error().kind() == ErrorKind::Interrupted {
                continue;
            }
            return "watchdog_channel_lost";
        }
        if ready == 0 {
            continue;
        }
        // HUP is terminal even if an old heartbeat is still buffered.
        if fd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
            return "watchdog_controller_lost";
        }
        match pipe.read(&mut bytes) {
            Ok(0) => return "watchdog_controller_lost",
            Ok(count) if bytes[..count].iter().all(|byte| *byte == PULSE) => last = Instant::now(),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            _ => return "watchdog_channel_lost",
        }
    }
}

fn run_with_lease(
    state: &Path,
    owner: u32,
    ticket: &str,
    input: impl Read + AsRawFd,
    mut output: impl Write,
    lease: Duration,
    restore: impl FnOnce(&str) -> super::rollback::Outcome,
) -> Result<bool, &'static str> {
    let deadline = watch_deadline(state, owner, ticket)?;
    let outcome = if deadline.is_some_and(|expiry| wall().is_none_or(|now| now >= expiry)) {
        // An already expired session is restored without offering readiness.
        "rollback_after"
    } else if output
        .write_all(&[READY])
        .and_then(|_| output.flush())
        .is_err()
    {
        "watchdog_controller_lost"
    } else {
        wait(input, deadline, lease)
    };
    let result = watch_restore(state, owner, ticket, outcome, None, restore)?;
    Ok(result.is_none_or(|sup| {
        matches!(
            sup.phase.as_str(),
            super::phase::PHASE_ROLLED_BACK | super::phase::PHASE_DIRECT
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::write_fixture;
    use std::fs;
    use std::os::unix::fs::DirBuilderExt;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};

    const TICKET: &str = "0123456789abcdef0123456789abcdef";
    const REPLACEMENT: &str = "abcdef0123456789abcdef0123456789";
    const SNAPSHOT: &str = "pre-start-20261213T000000Z.json";
    const NEWER: &str = "pre-start-20261213T000100Z.json";

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let scratch = std::env::temp_dir().canonicalize().unwrap().join(format!(
                "nmd-native-watch-{}-{}-{}",
                SEQ.fetch_add(1, Ordering::Relaxed),
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            fs::DirBuilder::new().mode(0o700).create(&scratch).unwrap();
            for name in [SNAPSHOT, NEWER] {
                write_fixture(
                    scratch.join(name),
                    r#"{"tailscale":{"prefs":{}},"dns":{"services":[]}}"#,
                )
                .unwrap();
            }
            write_fixture(
                scratch.join("rollback-pin.json"),
                format!(r#"{{"snapshot":"{NEWER}"}}"#),
            )
            .unwrap();
            Self(scratch)
        }
        fn session(&self, ticket: &str, phase: &str, snapshot: &str, deadline: &str) {
            let bytes = format!(
                r#"{{"schema_version":1,"label":"io.github.zzzhty.nmd-daemon","phase":"{phase}","snapshot_name":"{snapshot}","watch_ticket":"{ticket}","rollback_deadline_unix":{deadline}}}"#
            );
            let pending = self.0.join(".new-session");
            write_fixture(&pending, bytes).unwrap();
            fs::rename(pending, self.0.join("daemon-session.json")).unwrap();
        }
        fn spawn(&self, max_lease_ms: u64) -> Child {
            self.spawn_named(max_lease_ms, "test-ready")
        }
        fn spawn_named(&self, max_lease_ms: u64, name: &str) -> Child {
            self.spawn_with_interrupt(max_lease_ms, name, false)
        }
        fn spawn_with_interrupt(&self, max_lease_ms: u64, name: &str, interrupt: bool) -> Child {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "macos::watch::tests::child_main", "--nocapture"])
                .env("NMD_WATCH_TEST_ROOT", &self.0)
                .env("NMD_WATCH_TEST_LEASE", max_lease_ms.to_string())
                .env("NMD_WATCH_TEST_READY", name)
                .env(
                    "NMD_WATCH_TEST_INTERRUPT",
                    if interrupt { "1" } else { "0" },
                )
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap()
        }
        fn ready(&self) -> bool {
            fs::read(self.0.join("test-ready")).is_ok_and(|bytes| bytes == b"R")
        }
        fn wait_for_ready(&self, child: &mut Child) {
            let end = Instant::now() + Duration::from_secs(5);
            while !self.ready() {
                assert!(child.try_wait().unwrap().is_none());
                assert!(Instant::now() < end, "watchdog never reported readiness");
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        fn wait(child: &mut Child) -> bool {
            let end = Instant::now() + Duration::from_secs(5);
            loop {
                if let Some(status) = child.try_wait().unwrap() {
                    return status.success();
                }
                if Instant::now() >= end {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("watchdog did not finish");
                }
                std::thread::sleep(Duration::from_millis(15));
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn child_main() {
        let Some(dir) = std::env::var_os("NMD_WATCH_TEST_ROOT") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let lease = std::env::var("NMD_WATCH_TEST_LEASE")
            .unwrap()
            .parse()
            .unwrap();
        let output = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(dir.join(std::env::var("NMD_WATCH_TEST_READY").unwrap()))
            .unwrap();
        let owner = unsafe { libc::geteuid() };
        let result = run_with_lease(
            &dir,
            owner,
            TICKET,
            std::io::stdin(),
            output,
            Duration::from_millis(lease),
            |snapshot| {
                if std::env::var("NMD_WATCH_TEST_INTERRUPT").unwrap() == "1" {
                    fs::write(dir.join("restore-in-progress"), snapshot).unwrap();
                    loop {
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
                // A second recovery would fail this exclusive synthetic mutation.
                let mut restored = fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(dir.join("restored-from"))
                    .unwrap();
                restored.write_all(snapshot.as_bytes()).unwrap();
                "rollback_restored".into()
            },
        );
        let ready = std::env::var("NMD_WATCH_TEST_READY").unwrap();
        fs::write(dir.join(format!("{ready}-result")), format!("{result:?}")).unwrap();
    }

    #[test]
    fn controller_pipe_close_restores_this_session_not_global_pin() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut child = state.spawn(4000);
        state.wait_for_ready(&mut child);
        assert!(!state.0.join("restored-from").exists());
        drop(child.stdin.take());
        assert!(Fixture::wait(&mut child));
        assert_eq!(
            fs::read_to_string(state.0.join("restored-from")).unwrap(),
            SNAPSHOT
        );
        let saved = fs::read_to_string(state.0.join("daemon-session.json")).unwrap();
        assert!(saved.contains("watchdog_controller_lost") && saved.contains("rolled_back"));
    }

    #[test]
    fn surviving_guard_retries_interrupted_restore_with_original_trigger() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut primary = state.spawn_with_interrupt(350, "test-ready", true);
        state.wait_for_ready(&mut primary);
        let mut secondary = state.spawn_named(4000, "second-ready");
        let until = Instant::now() + Duration::from_secs(5);
        while !fs::read(state.0.join("second-ready")).is_ok_and(|bytes| bytes == b"R") {
            assert!(secondary.try_wait().unwrap().is_none());
            assert!(Instant::now() < until, "secondary never ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        while !state.0.join("restore-in-progress").exists() {
            assert!(primary.try_wait().unwrap().is_none());
            assert!(Instant::now() < until, "primary never entered restore");
            std::thread::sleep(Duration::from_millis(10));
        }
        let journal = fs::read_to_string(state.0.join("daemon-session.json")).unwrap();
        assert!(journal.contains("needs_rollback"));
        assert!(journal.contains("watchdog_heartbeat_lost"));
        primary.kill().unwrap();
        primary.wait().unwrap();
        drop(secondary.stdin.take());
        assert!(Fixture::wait(&mut secondary));
        assert_eq!(
            fs::read_to_string(state.0.join("restored-from")).unwrap(),
            SNAPSHOT
        );
        let journal = fs::read_to_string(state.0.join("daemon-session.json")).unwrap();
        assert!(journal.contains("rolled_back"));
        assert!(journal.contains("watchdog_heartbeat_lost"));
        assert!(!journal.contains("watchdog_controller_lost"));
    }

    #[test]
    fn concurrent_guards_recover_the_same_generation_once() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut primary = state.spawn(4000);
        state.wait_for_ready(&mut primary);
        let mut secondary = state.spawn_named(4000, "second-ready");
        let until = Instant::now() + Duration::from_secs(5);
        while !fs::read(state.0.join("second-ready")).is_ok_and(|bytes| bytes == b"R") {
            assert!(secondary.try_wait().unwrap().is_none());
            assert!(Instant::now() < until, "secondary never ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(primary.stdin.take());
        drop(secondary.stdin.take());
        assert!(Fixture::wait(&mut primary));
        assert!(Fixture::wait(&mut secondary));
        for name in ["test-ready-result", "second-ready-result"] {
            assert_eq!(fs::read_to_string(state.0.join(name)).unwrap(), "Ok(true)");
        }
        assert_eq!(
            fs::read_to_string(state.0.join("restored-from")).unwrap(),
            SNAPSHOT
        );
    }

    #[test]
    fn surviving_guard_restores_when_peer_and_controller_disappear() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut primary = state.spawn(4000);
        state.wait_for_ready(&mut primary);
        let mut secondary = state.spawn_named(4000, "second-ready");
        let until = Instant::now() + Duration::from_secs(5);
        while !fs::read(state.0.join("second-ready")).is_ok_and(|bytes| bytes == b"R") {
            assert!(secondary.try_wait().unwrap().is_none());
            assert!(Instant::now() < until, "secondary never ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        primary.kill().unwrap();
        primary.wait().unwrap();
        drop(secondary.stdin.take());
        assert!(Fixture::wait(&mut secondary));
        assert_eq!(
            fs::read_to_string(state.0.join("restored-from")).unwrap(),
            SNAPSHOT
        );
        assert!(fs::read_to_string(state.0.join("daemon-session.json"))
            .unwrap()
            .contains("watchdog_controller_lost"));
    }

    #[test]
    fn an_old_watchdog_cannot_restore_over_a_new_arm() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut child = state.spawn(4000);
        state.wait_for_ready(&mut child);
        state.session(REPLACEMENT, "starting", NEWER, "null");
        drop(child.stdin.take());
        assert!(Fixture::wait(&mut child));
        assert!(!state.0.join("restored-from").exists());
        assert!(fs::read_to_string(state.0.join("daemon-session.json"))
            .unwrap()
            .contains(REPLACEMENT));
    }

    #[test]
    fn rejects_missing_snapshot_and_expired_trial_does_not_offer_readiness() {
        for (snapshot, deadline, expected) in [
            ("pre-start-20261213T234500Z.json", "null", false),
            (SNAPSHOT, "1", true),
        ] {
            let state = Fixture::new();
            state.session(TICKET, "starting", snapshot, deadline);
            let mut child = state.spawn(4000);
            assert!(Fixture::wait(&mut child));
            assert!(!state.ready());
            assert_eq!(state.0.join("restored-from").exists(), expected);
        }
    }

    #[test]
    fn independent_watchdog_does_not_mutate_an_uncommitted_cutover() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let journal = state.0.join("daemon-session.json");
        let uncommitted = fs::read_to_string(&journal).unwrap().replacen(
            '{',
            r#"{"mutation_eligible":false,"#,
            1,
        );
        write_fixture(&journal, uncommitted).unwrap();
        let mut child = state.spawn(4000);
        state.wait_for_ready(&mut child);
        drop(child.stdin.take());
        assert!(Fixture::wait(&mut child));
        assert!(!state.0.join("restored-from").exists());
        assert!(fs::read_to_string(journal)
            .unwrap()
            .contains("start_abandoned"));
    }

    #[test]
    fn a_live_but_silent_parent_triggers_the_lease() {
        let state = Fixture::new();
        state.session(TICKET, "starting", SNAPSHOT, "null");
        let mut child = state.spawn(350);
        state.wait_for_ready(&mut child);
        let _pipe = child.stdin.take().unwrap();
        assert!(Fixture::wait(&mut child));
        assert_eq!(
            fs::read_to_string(state.0.join("restored-from")).unwrap(),
            SNAPSHOT
        );
        assert!(fs::read_to_string(state.0.join("daemon-session.json"))
            .unwrap()
            .contains("watchdog_heartbeat_lost"));
    }
}
