//! Stop only the mihomo captured by this supervisor, never a PID alone.

use std::fs;
use std::path::Path;

use crate::jsonutil::{object_get, parse_json, Json};

use super::rollback::{owned_regular, read_limited, Host};

pub(super) fn stop_owned_mihomo(state: &Path, host: &mut dyn Host) -> &'static str {
    let path = state.join("owned-mihomo.json");
    match fs::symlink_metadata(&path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return "no_owner",
        Ok(meta) if owned_regular(&meta) => {}
        _ => return "owner_untrusted",
    }
    let owner = match read_limited(&path, 4096)
        .ok()
        .and_then(|text| parse_json(&text, true).ok())
    {
        Some(doc) if object_get(&doc, "schema_version") == Some(&Json::Int(1)) => doc,
        _ => return "owner_untrusted",
    };
    let Some(pid) = object_get(&owner, "pid").and_then(|pid| match pid {
        Json::Int(pid) if *pid > 1 => i32::try_from(*pid).ok(),
        _ => None,
    }) else {
        return "owner_invalid";
    };
    let argv = [
        "/bin/ps".into(),
        "-p".into(),
        pid.to_string(),
        "-o".into(),
        "uid=,lstart=,args=".into(),
    ];
    let probe = |host: &mut dyn Host| match host.run(&argv) {
        Ok((0 | 1, text)) if text.trim().is_empty() => Ok(None),
        Ok((0, text)) if text.trim().lines().count() == 1 => Ok(Some(text)),
        _ => Err("owner_unconfirmed"),
    };
    let live = match probe(host) {
        Ok(None) => return "owner_not_running",
        Ok(Some(text)) => text,
        Err(error) => return error,
    };
    let Some(mihomo) = object_get(&owner, "mihomo").and_then(Json::as_str) else {
        return "owner_invalid";
    };
    let Some(work) = object_get(&owner, "work_dir").and_then(Json::as_str) else {
        return "owner_invalid";
    };
    let work_path = Path::new(work);
    let work_ok = state.join("takeover") == work_path;
    if !Path::new(mihomo).is_absolute() || !work_ok {
        return "owner_invalid";
    }
    let Some(lstart) = object_get(&owner, "lstart").and_then(Json::as_str) else {
        return "owner_unconfirmed";
    };
    let Some(args) = object_get(&owner, "args").and_then(Json::as_str) else {
        return "owner_unconfirmed";
    };
    let normalized = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let expected_args = format!("{mihomo} -d {work} -f {work}/config.yaml");
    if lstart.len() != 24
        || lstart.chars().any(char::is_control)
        || args != normalized(&expected_args)
    {
        return "owner_unconfirmed";
    }
    let recorded = normalized(&format!("0 {lstart} {args}"));
    let launcher = object_get(&owner, "watch_ticket")
        .and_then(Json::as_str)
        .and_then(|ticket| super::mihomo::launcher_argv(state, ticket, mihomo).ok())
        .map(|argv| normalized(&argv.join(" ")))
        .filter(|expected| {
            object_get(&owner, "launcher_args").and_then(Json::as_str) == Some(expected.as_str())
        })
        .map(|args| normalized(&format!("0 {lstart} {args}")));
    let matches_owner = |text: &str| {
        let row = normalized(text);
        row == recorded || launcher.as_ref().is_some_and(|command| command == &row)
    };
    if !matches_owner(&live) {
        // A reused PID is not the previous owner. No signal is safe here.
        return "owner_identity_mismatch";
    }
    // Recheck identity before TERM; ShellHost also requires both the session
    // and process-group leader. Never signal a PID reassigned during polling.
    match probe(host) {
        Ok(None) => return "owner_not_running",
        Ok(Some(text)) if matches_owner(&text) => {}
        Ok(Some(_)) => return "owner_identity_mismatch",
        Err(error) => return error,
    }
    if host.signal_owned_session(pid, libc::SIGTERM).is_err() {
        return "owner_signal_failed";
    }
    let end = host.now() + 3.0;
    loop {
        match probe(host) {
            Ok(None) => return "owner_stopped",
            Ok(Some(text)) if !matches_owner(&text) => return "owner_identity_mismatch",
            Err(error) => return error,
            _ => {}
        }
        if host.now() >= end {
            // Retry via the next rollback; don't broaden the identity test.
            return "owner_stop_pending";
        }
        host.sleep(0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::super::trust::TakeoverError;
    use super::*;
    use crate::macos::write_fixture;

    #[test]
    fn owned_mihomo_requires_root_uid_full_command_and_start_time() {
        use std::collections::VecDeque;
        struct Processes {
            events: VecDeque<(i32, String)>,
            sent: Vec<(i32, i32)>,
            clock: f64,
        }
        impl Host for Processes {
            fn run(&mut self, argv: &[String]) -> Result<(i32, String), TakeoverError> {
                assert_eq!(argv, ["/bin/ps", "-p", "400", "-o", "uid=,lstart=,args="]);
                self.events
                    .pop_front()
                    .ok_or_else(|| TakeoverError::new("unexpected_read"))
            }
            fn mutate(&mut self, _: &[String]) -> Result<(), TakeoverError> {
                panic!("no network mutation")
            }
            fn sleep(&mut self, seconds: f64) {
                self.clock += seconds;
            }
            fn now(&self) -> f64 {
                self.clock
            }
            fn signal_owned_session(&mut self, pid: i32, signal: i32) -> Result<(), TakeoverError> {
                self.sent.push((pid, signal));
                Ok(())
            }
        }
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "nmd-owner-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let work = dir.join("takeover");
        let command = format!(
            "/opt/homebrew/bin/mihomo -d {0} -f {0}/config.yaml",
            work.display()
        );
        let old_stamp = "Sun Dec 13 10:30:00 2026";
        let right = format!("0 {old_stamp} {command}");
        let owner = Json::object([
            ("schema_version", Json::Int(1)),
            ("pid", Json::Int(400)),
            ("mihomo", Json::String("/opt/homebrew/bin/mihomo".into())),
            ("work_dir", Json::String(work.display().to_string())),
            ("lstart", Json::String(old_stamp.into())),
            ("args", Json::String(command.clone())),
        ]);
        write_fixture(
            dir.join("owned-mihomo.json"),
            crate::jsonutil::dumps(&owner, None).unwrap(),
        )
        .unwrap();
        for mismatch in [
            format!("501 {old_stamp} {command}"),
            format!("0 Sun Dec 13 10:30:01 2026 {command}"),
            format!("{right} --another-config"),
        ] {
            let mut host = Processes {
                events: [(0, right.clone()), (0, mismatch)].into(),
                sent: vec![],
                clock: 0.0,
            };
            assert_eq!(
                stop_owned_mihomo(&dir, &mut host),
                "owner_identity_mismatch"
            );
            assert!(host.sent.is_empty());
        }
        let mut host = Processes {
            events: [(0, right.clone()), (0, right), (1, String::new())].into(),
            sent: vec![],
            clock: 0.0,
        };
        assert_eq!(stop_owned_mihomo(&dir, &mut host), "owner_stopped");
        assert_eq!(host.sent, [(400, libc::SIGTERM)]);
        let ticket = "abcdefabcdefabcdabcdefabcdefabcd";
        let launcher =
            super::super::mihomo::launcher_argv(&dir, ticket, "/opt/homebrew/bin/mihomo")
                .unwrap()
                .join(" ");
        let launcher = launcher.split_whitespace().collect::<Vec<_>>().join(" ");
        let Json::Object(mut pairs) = owner else {
            panic!("owner document");
        };
        pairs.extend([
            ("launcher_args".into(), Json::String(launcher.clone())),
            ("watch_ticket".into(), Json::String(ticket.into())),
        ]);
        write_fixture(
            dir.join("owned-mihomo.json"),
            crate::jsonutil::dumps(&Json::Object(pairs), None).unwrap(),
        )
        .unwrap();
        let first = format!("0 {old_stamp} {launcher}");
        let second = format!("0 {old_stamp} {command}");
        let mut host = Processes {
            events: [(0, first), (0, second), (1, String::new())].into(),
            sent: vec![],
            clock: 0.0,
        };
        // Same PID/start-time transitioning from the recorded launcher to
        // its expected executable is still the same owned session.
        assert_eq!(stop_owned_mihomo(&dir, &mut host), "owner_stopped");
        assert_eq!(host.sent, [(400, libc::SIGTERM)]);
        fs::remove_dir_all(dir).unwrap();
    }
}
