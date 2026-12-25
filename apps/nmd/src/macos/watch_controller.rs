//! Parent half of the independent guard. Both detached watchers must
//! acknowledge the same staged generation before mutation is permitted.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use super::{session, watch};

#[cfg_attr(test, derive(Default))]
pub(super) struct Guard {
    child: Option<Child>,
    pipe: Option<ChildStdin>,
}

impl Guard {
    fn spawn(command: &mut Command, ready_timeout: Duration) -> Result<Self, &'static str> {
        // A terminal signal or controller process-group kill must not also
        // destroy either independent recovery process.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "watch_spawn_failed")?;
        let mut guard = Self {
            child: Some(child),
            pipe: None,
        };
        let child = guard.child.as_mut().expect("watch owns child");
        guard.pipe = child.stdin.take();
        let fd = guard
            .pipe
            .as_ref()
            .ok_or("watch_channel_missing")?
            .as_raw_fd();
        let status_flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
        if status_flags < 0
            || unsafe { libc::fcntl(fd, libc::F_SETFL, status_flags | libc::O_NONBLOCK) } < 0
        {
            return Err("watch_channel_unusable");
        }
        let mut ready = child.stdout.take().ok_or("watch_ready_channel_missing")?;
        if !read_ready(&mut ready, ready_timeout)? {
            return Err("watch_not_ready");
        }
        guard.heartbeat()?;
        Ok(guard)
    }

    pub(super) fn heartbeat(&mut self) -> Result<(), &'static str> {
        let child = self.child.as_mut().ok_or("watch_not_running")?;
        if child.try_wait().map_err(|_| "watch_poll_failed")?.is_some() {
            return Err("watch_not_running");
        }
        self.pipe
            .as_mut()
            .ok_or("watch_channel_missing")?
            .write_all(&[watch::PULSE])
            .map_err(|_| "watch_channel_lost")
    }

    #[cfg(test)]
    fn wait_after_eof(mut self) -> std::io::Result<std::process::ExitStatus> {
        self.pipe.take();
        self.child.take().expect("watch owns child").wait()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        // EOF requests the independent process to unwind. Killing the
        // child here could destroy the only remaining rollback agent.
        self.pipe.take();
        if let Some(child) = self.child.take() {
            reap(child);
        }
    }
}

pub(super) fn reap(mut child: Child) {
    if !matches!(child.try_wait(), Ok(Some(_))) {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

fn read_ready(pipe: &mut (impl Read + AsRawFd), timeout: Duration) -> Result<bool, &'static str> {
    let until = Instant::now() + timeout;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(false);
        }
        let millis: i32 = left.as_millis().max(1).min(i32::MAX as u128) as i32;
        let mut fd = libc::pollfd {
            fd: pipe.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        match unsafe { libc::poll(&mut fd, 1, millis) } {
            n if n < 0 => {
                if std::io::Error::last_os_error().kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Err("watch_ready_read_failed");
            }
            0 => return Ok(false),
            _ if fd.revents & libc::POLLIN == 0 => return Ok(false),
            _ => {
                let mut byte = [0];
                return Ok(pipe.read_exact(&mut byte).is_ok() && byte == [watch::READY]);
            }
        }
    }
}

// Call only after the candidate geodata/config/executable have been
// validated. The caller must keep Guard alive and pulse from its event loop;
// a returned mutation error still requires the same snapshot to be restored.
#[cfg_attr(test, derive(Default))]
pub(super) struct Guards(Vec<Guard>);

impl Guards {
    pub(super) fn heartbeat(&mut self) -> Result<(), &'static str> {
        if self.0.is_empty() {
            return Err("watch_not_running");
        }
        for guard in &mut self.0 {
            guard.heartbeat()?;
        }
        Ok(())
    }
}

pub(super) fn guarded_start<T>(
    state: &Path,
    owner: u32,
    ticket: &str,
    commands: (
        &mut Command,
        impl FnOnce(u32) -> Command,
        impl FnOnce(u32, u32) -> Result<(), &'static str>,
    ),
    ready_timeout: Duration,
    mutation: impl FnOnce() -> T,
) -> Result<(Guards, T), &'static str> {
    let start = (|| {
        let mut guards = Guards(Vec::with_capacity(2));
        let deadline = Instant::now() + ready_timeout;
        let (primary, second, verify) = commands;
        guards.0.push(Guard::spawn(primary, ready_timeout)?);
        let pid = guards.0[0].child.as_ref().ok_or("watch_not_running")?.id();
        let mut secondary = second(pid);
        {
            let command = &mut secondary;
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err("watch_not_ready");
            }
            guards.0.push(Guard::spawn(command, left)?);
        }
        let secondary_pid = guards.0[1].child.as_ref().ok_or("watch_not_running")?.id();
        verify(pid, secondary_pid)?;
        let result = session::commit_start(
            state,
            owner,
            ticket,
            watch::wall,
            || guards.heartbeat(),
            mutation,
        )?;
        Ok((guards, result))
    })();
    if start.is_err() {
        // This does nothing once mutation eligibility was durably recorded.
        // In that case the independent watcher/restart must recover.
        session::abandon_uncommitted(state, owner, ticket)?;
    }
    start
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::DirBuilderExt;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::jsonutil::{parse_json, Json};
    const PIN: &str = "pre-start-20261213T000000Z.json";
    const TICKET: &str = "abcdefabcdefabcdabcdefabcdefabcd";
    static SEQ: AtomicU64 = AtomicU64::new(0);

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
                "nmd-watch-parent-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            Self(path)
        }
        fn owner(&self) -> u32 {
            unsafe { libc::geteuid() }
        }
        fn snapshot() -> Json {
            parse_json(r#"{"schema_version":1,"kind":"macos_pre_start_snapshot","tailscale":{"prefs":{"status":"observed"}},"dns":{"services":[]}}"#, true).unwrap()
        }
        fn stage(&self, deadline: Option<i64>) {
            session::stage_start(
                &self.0,
                self.owner(),
                TICKET,
                PIN,
                &Self::snapshot(),
                deadline,
            )
            .unwrap();
        }
        fn journal(&self) -> String {
            fs::read_to_string(self.0.join("daemon-session.json")).unwrap()
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn helper(room: &Path) -> Command {
        let mut cmd = Command::new("python3");
        cmd.arg("-c")
            .arg(
                r#"
import json, pathlib, os, sys
room=pathlib.Path(sys.argv[1])
doc=json.loads((room/'daemon-session.json').read_text())
assert doc['watch_ticket']==sys.argv[2] and doc['phase']=='starting'
assert doc['mutation_eligible'] is False
assert (room/doc['snapshot_name']).stat().st_nlink == 1
assert os.getsid(0) == os.getpid() == os.getpgid(0)
(room/('ready-witness-'+str(os.getpid()))).touch()
os.write(1,b'R')
while os.read(0,1):
    pass
"#,
            )
            .arg(room)
            .arg(TICKET);
        cmd
    }

    #[test]
    fn first_mutation_follows_ready_and_durable_eligibility() {
        let temp = Temp::new();
        temp.stage(None);
        let (mut guard, result) = guarded_start(
            &temp.0,
            temp.owner(),
            TICKET,
            (&mut helper(&temp.0), |_| helper(&temp.0), |_, _| Ok(())),
            Duration::from_secs(3),
            || {
                let witnesses = fs::read_dir(&temp.0)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with("ready-witness-")
                    })
                    .count();
                assert_eq!(witnesses, 2);
                let saved = temp.journal();
                assert!(saved.contains(r#""mutation_eligible": true"#));
                let pin = fs::read_to_string(temp.0.join("rollback-pin.json")).unwrap();
                assert!(pin.contains(PIN));
                17
            },
        )
        .unwrap();
        assert_eq!(result, 17);
        guard.heartbeat().unwrap();
        for watcher in guard.0 {
            assert!(watcher.wait_after_eof().unwrap().success());
        }
    }

    #[test]
    fn no_ready_or_expired_permission_never_calls_the_mutation() {
        let a = Temp::new();
        a.stage(None);
        let mut invalid = Command::new("/usr/bin/printf");
        invalid.arg("X");
        let result = guarded_start(
            &a.0,
            a.owner(),
            TICKET,
            (&mut helper(&a.0), |_| invalid, |_, _| Ok(())),
            Duration::from_secs(2),
            || panic!("invalid watchdog acknowledgement"),
        );
        assert_eq!(result.err(), Some("watch_not_ready"));
        assert!(a.journal().contains("start_abandoned"));
        assert!(!a.0.join("rollback-pin.json").exists());
        assert!(a.journal().contains(r#""phase": "direct""#));

        let b = Temp::new();
        b.stage(Some(1));
        let result = guarded_start(
            &b.0,
            b.owner(),
            TICKET,
            (&mut helper(&b.0), |_| helper(&b.0), |_, _| Ok(())),
            Duration::from_secs(2),
            || panic!("expired start authority"),
        );
        assert_eq!(result.err(), Some("watch_deadline_expired"));
        assert!(b.journal().contains("start_abandoned"));
    }

    #[test]
    fn durable_commit_that_crosses_the_deadline_cannot_mutate() {
        let temp = Temp::new();
        temp.stage(Some(100));
        let calls = std::cell::Cell::new(0);
        let result = session::commit_start(
            &temp.0,
            temp.owner(),
            TICKET,
            || {
                let n = calls.get();
                calls.set(n + 1);
                Some(if n < 2 { 99 } else { 100 })
            },
            || Ok(()),
            || panic!("deadline crossed while committing session"),
        );
        assert_eq!(result, Err("watch_deadline_expired"));
        assert!(temp.journal().contains(r#""phase": "direct""#));
        assert!(temp.journal().contains(r#""result": "rollback_after""#));
    }

    #[test]
    fn launcher_checks_same_durable_ticket_under_the_session_lock() {
        let temp = Temp::new();
        let deadline = watch::wall().unwrap() + 30;
        temp.stage(Some(deadline));
        let run = || session::while_exec_permitted(&temp.0, temp.owner(), TICKET, || 9);
        assert_eq!(run(), Err("watch_session_changed"));
        let (guard, ()) = guarded_start(
            &temp.0,
            temp.owner(),
            TICKET,
            (&mut helper(&temp.0), |_| helper(&temp.0), |_, _| Ok(())),
            Duration::from_secs(2),
            || {},
        )
        .unwrap();
        assert_eq!(run(), Ok(9));
        assert_eq!(
            session::while_exec_permitted(
                &temp.0,
                temp.owner(),
                "00000000000000000000000000000000",
                || panic!("different ticket must not exec")
            ),
            Err("watch_session_changed")
        );
        for watcher in guard.0 {
            assert!(watcher.wait_after_eof().unwrap().success());
        }
    }

    #[test]
    fn a_snapshot_name_collision_does_not_replace_any_evidence() {
        let temp = Temp::new();
        let file = temp.0.join(PIN);
        fs::write(&file, b"previous evidence").unwrap();
        let result =
            session::stage_start(&temp.0, temp.owner(), TICKET, PIN, &Temp::snapshot(), None);
        assert_eq!(result, Err("snapshot_name_collision"));
        assert_eq!(fs::read(&file).unwrap(), b"previous evidence");
        assert!(!temp.0.join("daemon-session.json").exists());
    }
}
