//! macOS service control. Only the installed executable may send a privileged
//! takeover request. The user-side gate runs before rollback or elevation.
use super::{cli, installed, ipc::Failure, plist, setup};
use crate::{
    jsonutil::{dumps, Json},
    output::{print_line, write_stderr},
};
use serde_json::{json, Value};
use std::{ffi::OsString, path::Path, process::Command, time::Duration};

type Result<T> = std::result::Result<T, &'static str>;

fn duration(s: &str) -> Result<i64> {
    let bad = "invalid_rollback_after";
    let mut rest = s;
    let mut seconds = 0;
    if !s.is_empty() && s.len() <= 6 && s.bytes().all(|c| c.is_ascii_digit()) {
        seconds = s.parse().map_err(|_| bad)?;
        rest = "";
    } else {
        for (unit, multiplier) in [('h', 3600), ('m', 60), ('s', 1)] {
            if let Some((digits, tail)) = rest.split_once(unit) {
                if digits.is_empty()
                    || digits.len() > 5
                    || !digits.bytes().all(|c| c.is_ascii_digit())
                {
                    return Err(bad);
                }
                seconds += digits.parse::<i64>().map_err(|_| bad)? * multiplier;
                rest = tail;
            }
        }
    }
    if !rest.is_empty() || !(60..=28800).contains(&seconds) {
        return Err(bad);
    }
    Ok(seconds)
}

fn timer(args: &[OsString]) -> Result<Option<i64>> {
    match args {
        [] => Ok(None),
        [key, s] if key == "--rollback-after" && !s.as_encoded_bytes().starts_with(b"-") => {
            duration(s.to_str().unwrap_or("")).map(Some)
        }
        _ => Err("invalid_arguments"),
    }
}

fn rearm_command(args: &[OsString]) -> Result<&'static str> {
    match args {
        [] => Ok("boot.rearm"),
        [flag] if flag == "--cancel" => Ok("boot.cancel_rearm"),
        [flag] if flag == "--after-manual-stop" => Ok("boot.rearm_after_manual_stop"),
        _ => Err("invalid_arguments"),
    }
}

pub(super) fn privileged_request(action: &str, args: &[OsString]) -> i32 {
    if crate::output::current_euid() != Some(0) {
        return error("not_authorized");
    }
    let request = match action {
        "takeover-start" => timer(args).map(|seconds| ("takeover.start", seconds)),
        "rearm-on-boot" => rearm_command(args).map(|cmd| (cmd, None)),
        _ => Err("invalid_arguments"),
    };
    let (cmd, seconds) = match request {
        Ok(request) => request,
        Err(e) => return error(e),
    };
    let mut fields = vec![("cmd".to_owned(), Json::String(cmd.into()))];
    if let Some(seconds) = seconds {
        fields.push(("rollback_after_seconds".into(), Json::Int(seconds)));
    }
    let reply = super::ipc::call(
        Path::new(plist::SOCKET_PATH),
        &Json::Object(fields),
        std::time::Duration::from_secs(80),
    );
    match reply {
        Ok(body) => cli::json(&body, crate::jsonutil::object_get(&body, "error").is_some()),
        Err(Failure::Timeout) => error("daemon_unavailable"),
        Err(e) => error(ipc_error(e)),
    }
}

fn ipc_error(err: Failure) -> &'static str {
    match err {
        Failure::Timeout => "stop_timeout",
        Failure::Invalid => "invalid_reply",
        _ => "daemon_unavailable",
    }
}
pub(super) fn error(reason: &str) -> i32 {
    write_stderr(&format!("{}\n", json!({"error":reason})));
    1
}
pub(super) fn emit(report: Value) -> i32 {
    let failed = report.get("error").is_some()
        || ["stop", "start"]
            .iter()
            .any(|k| report[*k].get("error").is_some());
    let code = print_line(&report.to_string());
    if failed {
        1
    } else {
        code
    }
}

pub(super) fn rollback_ready(
    reply: std::result::Result<Json, Failure>,
) -> std::result::Result<(), Value> {
    match reply {
        Err(Failure::Absent) => Ok(()),
        Err(e) => Err(json!({"error":ipc_error(e)})),
        Ok(j) if crate::panel::stop_finished(&j) => Ok(()),
        Ok(j) => {
            let detail = dumps(&j, None)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok());
            Err(json!({"error":"rollback_incomplete","rollback":detail}))
        }
    }
}

fn sequence(action: &str, stop: impl FnOnce() -> Value, start: impl FnOnce() -> Value) -> Value {
    match action {
        "start" => start(),
        "stop" => stop(),
        "restart" => {
            let result = stop();
            if result.get("error").is_some() {
                json!({"result":"restart","stop":result})
            } else {
                json!({"result":"restart","stop":result,"start":start()})
            }
        }
        _ => json!({"error":"invalid_command"}),
    }
}

pub(super) fn launchctl(args: &[&str]) -> Result<()> {
    let out = Command::new("/usr/bin/sudo")
        .args(["--", "/bin/launchctl"])
        .args(args)
        .output()
        .map_err(|_| "launchctl_unavailable")?;
    let detail = String::from_utf8_lossy(&out.stderr);
    launch_result(
        args[0],
        out.status.success(),
        &detail,
        Duration::from_secs(5),
        system_job_loaded,
    )
}

fn job_absent(detail: &str) -> bool {
    ["Could not find service", "No such process", "not loaded"]
        .iter()
        .any(|v| detail.contains(v))
}

fn system_job_loaded(timeout: Duration) -> Result<bool> {
    let (code, _, detail) = installed::bounded_capture(
        &[
            "/bin/launchctl".into(),
            "print".into(),
            format!("system/{}", plist::LABEL),
        ],
        timeout,
        65536,
        true,
    )
    .map_err(|_| "launchctl_unavailable")?;
    if code == 0 {
        Ok(true)
    } else if job_absent(&detail) {
        Ok(false)
    } else {
        Err("launchctl_status_unavailable")
    }
}

fn launch_result(
    action: &str,
    success: bool,
    detail: &str,
    budget: Duration,
    mut loaded: impl FnMut(Duration) -> Result<bool>,
) -> Result<()> {
    if action != "bootout" {
        return if success
            || (action == "bootstrap"
                && detail.contains("already")
                && !detail.contains("in progress")
                && loaded(budget)?)
        {
            Ok(())
        } else {
            Err("launchctl_start_failed")
        };
    }
    if !success && !job_absent(detail) {
        return Err("launchctl_stop_failed");
    }
    // launchd acknowledges bootout before removing the job. A new
    // bootstrap during this interval can fail with error 37.
    let start = std::time::Instant::now();
    loop {
        let remaining = budget.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err("launchctl_stop_timeout");
        }
        if !loaded(remaining)? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50).min(budget.saturating_sub(start.elapsed())));
    }
}

fn service(start: bool) -> Result<Value> {
    let job = format!("system/{}", plist::LABEL);
    if !start {
        launchctl(&["bootout", &job])?;
        return Ok(json!({"result":"stop"}));
    }
    installed::verify_installed(plist::installed_daemon_path())?;
    let kick = ["kickstart", "-k", &job];
    if launchctl(&kick).is_err() {
        let path = format!("/Library/LaunchDaemons/{}.plist", plist::LABEL);
        use std::os::unix::fs::MetadataExt;
        if !Path::new(&path)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.uid() == 0 && m.nlink() == 1 && m.mode() & 0o022 == 0)
        {
            return Err("launchctl_start_failed");
        }
        launchctl(&["bootstrap", "system", &path])?;
        launchctl(&kick)?;
    }
    Ok(json!({"result":"start"}))
}

pub(super) fn run(root: &Path, action: &str, args: &[OsString]) -> i32 {
    if action == "rearm-on-boot" {
        let Ok(cmd) = rearm_command(args) else {
            return cli::usage();
        };
        match cli::receipt(root) {
            Ok(Some(_)) => {}
            Ok(None) => return error("daemon_not_installed"),
            Err(e) => return error(e),
        }
        let mut request = vec!["macos".as_ref(), "daemon".as_ref(), action.as_ref()];
        if cmd != "boot.cancel_rearm" {
            if let Some(code) = setup::mutation_gate(root, action) {
                return code;
            }
        }
        request.extend(args.iter().map(OsString::as_os_str));
        return installed::elevate(&request);
    }
    let seconds = if action == "takeover-start" {
        match timer(args) {
            Ok(v) => v,
            Err("invalid_arguments") => return cli::usage(),
            Err(e) => return error(e),
        }
    } else if !args.is_empty() {
        return cli::usage();
    } else {
        None
    };
    if action != "takeover-start" && cli::receipt(root).is_err() {
        return error("daemon_invalid_receipt");
    }
    if action != "stop" {
        if let Some(code) = setup::mutation_gate(root, action) {
            return code;
        }
    }
    if action == "takeover-start" {
        let mut args = vec![
            "macos".as_ref(),
            "daemon".as_ref(),
            "takeover-start".as_ref(),
        ];
        let duration = seconds.map(|n| OsString::from(n.to_string()));
        if let Some(ref s) = duration {
            args.extend(["--rollback-after".as_ref(), s.as_os_str()]);
        }
        return installed::elevate(&args);
    }
    if action == "restart" {
        if let Err(e) = installed::verify_installed(plist::installed_daemon_path()) {
            return error(e);
        }
    }
    let helper = |start| service(start).unwrap_or_else(|e| json!({"error":e}));
    emit(sequence(
        action,
        || match rollback_ready(cli::rpc("takeover.stop", 80000)) {
            Ok(()) => helper(false),
            Err(e) => e,
        },
        || helper(true),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_waits_for_removal_and_never_reloads_an_uncertain_job() {
        let mut checks = [Ok(true), Ok(true), Ok(false)].into_iter();
        let stopped = launch_result("bootout", true, "", Duration::from_secs(2), |_| {
            checks.next().expect("poll after confirmed removal")
        });
        assert_eq!(stopped, Ok(()));
        assert_eq!(
            checks.len(),
            0,
            "bootout returned before launchd removed the old job"
        );
        for result in [
            launch_result("bootout", true, "", Duration::ZERO, |_| Ok(true)),
            launch_result("bootout", true, "", Duration::from_secs(1), |_| {
                Err("launchctl_unavailable")
            }),
            launch_result(
                "bootout",
                false,
                "Not permitted",
                Duration::from_secs(1),
                |_| Ok(false),
            ),
        ] {
            let report = sequence(
                "restart",
                || json!({"error":result.unwrap_err()}),
                || panic!("premature start"),
            );
            assert!(report.get("start").is_none());
        }
        for (detail, loaded, ok) in [
            ("37: Operation already in progress", true, false),
            ("Service already loaded", false, false),
            ("Service already loaded", true, true),
        ] {
            assert_eq!(
                launch_result("bootstrap", false, detail, Duration::from_secs(1), |_| Ok(
                    loaded
                ))
                .is_ok(),
                ok
            );
        }
    }

    #[test]
    fn timed_start_only_accepts_bounded_ordered_units() {
        for (raw, n) in [("60", 60), ("1m30s", 90), ("1h10s", 3610), ("8h", 28800)] {
            assert_eq!(duration(raw), Ok(n));
        }
        for raw in [
            "", "0", "59", "8h1s", "1m1h", "1h+20s", "2m2m", "3600ms", "0000001m", "-1", "1 h",
        ] {
            assert!(duration(raw).is_err(), "{raw}");
        }
    }
    #[test]
    fn restart_does_not_bootout_or_start_on_uncertain_rollback() {
        for response in [
            Err(Failure::Invalid),
            Err(Failure::Timeout),
            Err(Failure::Unavailable),
            Ok(Json::object([(
                "result",
                Json::String("rollback_incomplete".into()),
            )])),
        ] {
            let reply = sequence(
                "restart",
                || rollback_ready(response).unwrap_err(),
                || panic!("restart after incomplete rollback"),
            );
            assert!(reply["stop"]["error"].is_string());
            assert!(reply.get("start").is_none());
        }
        assert!(rollback_ready(Err(Failure::Absent)).is_ok());
        assert!(rollback_ready(Ok(Json::object([(
            "result",
            Json::String("rollback_restored".into())
        )])))
        .is_ok());
    }
}
