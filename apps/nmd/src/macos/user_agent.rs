//! Move the per-user collector and panel to the installed binary.
//!
//! A job loaded at login keeps the launch constraint of the binary it first
//! ran. After the file is replaced, an in-place restart is killed once with a
//! code signing error and then throttled. Unloading and loading the job again
//! discards that constraint, so this module never uses kickstart or signals.
use super::{deploy, installed, plist};
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, &'static str>;
type FileId = (u64, u64);

const POLL: Duration = Duration::from_millis(250);
const UNLOAD: Duration = Duration::from_secs(10);
const LOAD: Duration = Duration::from_secs(5);
// One launchd throttle interval plus a margin, so a single failed spawn that
// launchd retries by itself is not reported as a failure.
const CONFIRM: Duration = Duration::from_secs(20);
const STEADY: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq)]
enum Job {
    Absent,
    Idle,
    Running(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kept {
    NotLoaded,
    NotRunning,
    Current,
    Reloaded,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Failed {
    /// No unload or load was requested by this operation.
    Untouched(&'static str),
    /// The unload was requested, but removal is not confirmed. No load was requested.
    Unloading(&'static str),
    /// The last successful status query found no job.
    Unloaded(&'static str),
    /// A load was attempted, but the resulting job state is unknown.
    LoadUnknown(&'static str),
    /// A load was attempted, but the installed binary was not seen running.
    Unconfirmed(&'static str),
}

pub(crate) type Outcome = std::result::Result<Kept, Failed>;

trait Host {
    fn job(&mut self) -> Result<Job>;
    fn runs_installed(&mut self, pid: u32) -> Result<bool>;
    fn trusted(&mut self) -> Result<()>;
    fn unload(&mut self) -> Result<()>;
    fn load(&mut self) -> Result<()>;
    fn now(&mut self) -> Duration;
    fn pause(&mut self);
}

fn refresh_with(host: &mut impl Host) -> Outcome {
    let pid = match host.job().map_err(Failed::Untouched)? {
        Job::Absent => return Ok(Kept::NotLoaded),
        Job::Idle => return Ok(Kept::NotRunning),
        Job::Running(pid) => pid,
    };
    if host.runs_installed(pid).map_err(Failed::Untouched)? {
        return Ok(Kept::Current);
    }
    host.trusted().map_err(Failed::Untouched)?;
    // A timed-out command may already have changed launchd. Do not claim
    // the previous job is untouched or issue another mutation.
    host.unload().map_err(Failed::Unloading)?;
    let start = host.now();
    while host.job().map_err(Failed::Unloading)? != Job::Absent {
        if host.now() - start >= UNLOAD {
            return Err(Failed::Unloading("launchctl_stop_timeout"));
        }
        host.pause();
    }
    let start = host.now();
    loop {
        // Revalidate the installed executable and receipt before each load.
        host.trusted().map_err(Failed::Unloaded)?;
        let reason = match host.load() {
            Ok(()) => break,
            Err(reason) => reason,
        };
        match host.job() {
            // An owned job may have been loaded despite the command error.
            Ok(Job::Running(_) | Job::Idle) => break,
            Err(reason) => return Err(Failed::LoadUnknown(reason)),
            Ok(Job::Absent) => {
                // A capture error (including timeout) cannot prove launchd
                // finished handling the request. Do not retry in that case.
                if reason != "launchctl_start_failed" {
                    return Err(Failed::LoadUnknown(reason));
                }
                if host.now() - start >= LOAD {
                    return Err(Failed::Unloaded(reason));
                }
                host.pause();
                // Recheck after the delay: another login or launchd may
                // have loaded the job while we were waiting.
                match host.job() {
                    Ok(Job::Absent) => {}
                    Ok(Job::Running(_) | Job::Idle) => break,
                    Err(reason) => return Err(Failed::LoadUnknown(reason)),
                }
            }
        }
    }
    confirm(host)
}

fn confirm(host: &mut impl Host) -> Outcome {
    let start = host.now();
    let mut seen: Option<(u32, Duration)> = None;
    loop {
        // A process can exit between the two queries, so an unreadable
        // answer only restarts the observation until the deadline.
        let observed = match host.job() {
            Ok(Job::Running(pid)) if host.runs_installed(pid) == Ok(true) => Some(pid),
            // A foreign job must never be treated as an owned replacement.
            Err("user_agent_not_owned") => return Err(Failed::LoadUnknown("user_agent_not_owned")),
            _ => None,
        };
        let now = host.now();
        if now - start >= CONFIRM {
            return Err(Failed::Unconfirmed("user_agent_not_running"));
        }
        seen = match observed {
            Some(pid) => match seen {
                Some((old, since)) if old == pid => {
                    if now - since >= STEADY {
                        return Ok(Kept::Reloaded);
                    }
                    seen
                }
                _ => Some((pid, now)),
            },
            _ => None,
        };
        host.pause();
    }
}

/// Only the job's own fields are indented by a single tab. Nested blocks
/// repeat names such as `state`.
fn parse_job(text: &str, expected: &Path) -> Result<Job> {
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix('\t')?.strip_prefix(key))
    };
    if field("path = ").map(Path::new) != Some(expected) {
        return Err("user_agent_not_owned");
    }
    match (field("state = "), field("pid = ")) {
        (Some("running"), Some(pid)) => pid
            .parse()
            .ok()
            .filter(|pid| *pid > 0)
            .map(Job::Running)
            .ok_or("launchctl_status_unavailable"),
        (Some(_), _) => Ok(Job::Idle),
        (None, _) => Err("launchctl_status_unavailable"),
    }
}

/// `lsof -F Di` prints one device and one inode line for each mapped file.
fn maps_file(text: &str, wanted: FileId) -> Result<bool> {
    let mut device = None;
    let mut any = false;
    for line in text.lines() {
        if line.starts_with('f') {
            device = None;
        } else if let Some(hex) = line.strip_prefix("D0x") {
            device = u64::from_str_radix(hex, 16).ok();
        } else if let (Some(inode), Some(dev)) = (line.strip_prefix('i'), device) {
            any = true;
            if inode.parse() == Ok(wanted.1) && dev == wanted.0 {
                return Ok(true);
            }
        }
    }
    if any {
        Ok(false)
    } else {
        Err("running_binary_unreadable")
    }
}

struct Live<'a> {
    root: &'a Path,
    binary: &'a Path,
    label: &'a str,
    uid: u32,
    plist: PathBuf,
    started: Instant,
}

impl Live<'_> {
    fn capture(argv: &[&str], seconds: u64) -> Result<(i32, String, String)> {
        installed::bounded_capture(
            &argv.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            Duration::from_secs(seconds),
            262_144,
            true,
        )
        .map_err(|_| "launchctl_unavailable")
    }
    fn target(&self) -> String {
        format!("gui/{}/{}", self.uid, self.label)
    }
}

impl Host for Live<'_> {
    fn job(&mut self) -> Result<Job> {
        let (code, out, err) = Self::capture(&["/bin/launchctl", "print", &self.target()], 5)?;
        if code == 0 {
            return parse_job(&out, &self.plist);
        }
        if ["Could not find service", "Could not find domain"]
            .iter()
            .any(|s| err.contains(s))
        {
            return Ok(Job::Absent);
        }
        Err("launchctl_status_unavailable")
    }
    fn runs_installed(&mut self, pid: u32) -> Result<bool> {
        let meta = fs::symlink_metadata(self.binary).map_err(|_| "installed_binary_missing")?;
        let pid = pid.to_string();
        let (code, out, _) = Self::capture(
            &[
                "/usr/sbin/lsof",
                "-nP",
                "-a",
                "-p",
                &pid,
                "-d",
                "txt",
                "-F",
                "fDi",
            ],
            5,
        )
        .map_err(|_| "running_binary_unreadable")?;
        if code != 0 {
            return Err("running_binary_unreadable");
        }
        maps_file(&out, (meta.dev(), meta.ino()))
    }
    fn trusted(&mut self) -> Result<()> {
        installed::verify_installed(self.binary)?;
        let path = deploy::owned_user_plist(self.root)?;
        let program = format!("<string>{}</string>", self.binary.display());
        if path != self.plist || !fs::read_to_string(path).is_ok_and(|text| text.contains(&program))
        {
            return Err("user_agent_not_owned");
        }
        Ok(())
    }
    fn unload(&mut self) -> Result<()> {
        let (code, _, err) = Self::capture(&["/bin/launchctl", "bootout", &self.target()], 15)?;
        // launchd reports 36 while it is still removing the job.
        if matches!(code, 0 | 36) || err.contains("No such process") {
            Ok(())
        } else {
            Err("launchctl_stop_failed")
        }
    }
    fn load(&mut self) -> Result<()> {
        let domain = format!("gui/{}", self.uid);
        let path = self.plist.to_str().ok_or("launchctl_start_failed")?;
        match Self::capture(&["/bin/launchctl", "bootstrap", &domain, path], 15)? {
            (0, ..) => Ok(()),
            _ => Err("launchctl_start_failed"),
        }
    }
    fn now(&mut self) -> Duration {
        self.started.elapsed()
    }
    fn pause(&mut self) {
        std::thread::sleep(POLL);
    }
}

pub(super) fn refresh(root: &Path) -> Outcome {
    let uid = crate::output::current_euid()
        .filter(|uid| *uid != 0)
        .ok_or(Failed::Untouched("not_authorized"))?;
    refresh_with(&mut Live {
        root,
        binary: plist::installed_daemon_path(),
        label: plist::LABEL,
        uid,
        plist: deploy::user_plist_path(),
        started: Instant::now(),
    })
}

pub(super) fn describe(outcome: Outcome) -> std::result::Result<&'static str, String> {
    let uid = crate::output::current_euid().unwrap_or_default();
    let job = format!("gui/{uid}/{}", plist::LABEL);
    let path = crate::output::display_path(&deploy::user_plist_path());
    let load = format!("launchctl bootstrap gui/{uid} \"{path}\"");
    let inspect =
        format!("用 launchctl print {job} 核对作业状态与归属；状态不明或归属不符时不要卸载或加载");
    let recover =
        format!("{inspect}。只有确认旧作业已移除、登录域可用且安装文件可信后，才运行 {load}");
    let (state, reason, fix) = match outcome {
        Ok(Kept::NotLoaded) => return Ok("用户采集器和面板的登录作业没有加载，没有启动它。"),
        Ok(Kept::NotRunning) => return Ok("用户采集器和面板的登录作业没有在运行，没有启动它。"),
        Ok(Kept::Current) => return Ok("用户采集器和面板已在运行当前安装的程序，没有重启。"),
        Ok(Kept::Reloaded) => return Ok("用户采集器和面板已重新加载，正在运行当前安装的程序。"),
        Err(Failed::Untouched(reason)) => (
            "本次未请求卸载或重新加载用户采集器和面板",
            reason,
            inspect.clone(),
        ),
        Err(Failed::Unloading(reason)) => (
            "已请求卸载用户采集器和面板，但没有确认旧作业已移除；未请求重新加载",
            reason,
            recover.clone(),
        ),
        Err(Failed::Unloaded(reason)) => (
            "最近一次状态查询未发现用户采集器和面板的登录作业，未确认重新加载成功",
            reason,
            recover,
        ),
        Err(Failed::LoadUnknown(reason)) => (
            "已尝试重新加载用户采集器和面板，但当前作业状态未知；已停止重试",
            reason,
            inspect,
        ),
        Err(Failed::Unconfirmed(reason)) => (
            "已尝试重新加载用户采集器和面板，但没有确认当前安装程序稳定运行",
            reason,
            format!("用 launchctl print {job} 查看状态和上次退出原因"),
        ),
    };
    Err(format!(
        "{state}（{reason}）。常驻守护已重载，版本已记录；用户作业步骤未再次改动网络接管。若 apply 前接管正在运行，它已在前面的守护重载中回退。不要为此重跑 nmd apply，它会再次重载守护。{fix}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct Fake {
        jobs: VecDeque<Result<Job>>,
        new_pids: Vec<u32>,
        unreadable: bool,
        trusted: Result<()>,
        unload: Result<()>,
        loads: VecDeque<Result<()>>,
        calls: Vec<&'static str>,
        clock: Duration,
    }
    impl Fake {
        /// The last job answer repeats.
        fn new(jobs: impl IntoIterator<Item = Result<Job>>) -> Self {
            Self {
                jobs: jobs.into_iter().collect(),
                new_pids: vec![2],
                unreadable: false,
                trusted: Ok(()),
                unload: Ok(()),
                loads: VecDeque::from([Ok(())]),
                calls: vec![],
                clock: Duration::ZERO,
            }
        }
    }
    impl Host for Fake {
        fn job(&mut self) -> Result<Job> {
            if self.jobs.len() > 1 {
                self.jobs.pop_front().unwrap()
            } else {
                self.jobs[0].clone()
            }
        }
        fn runs_installed(&mut self, pid: u32) -> Result<bool> {
            if self.unreadable {
                return Err("running_binary_unreadable");
            }
            Ok(self.new_pids.contains(&pid))
        }
        fn trusted(&mut self) -> Result<()> {
            self.trusted
        }
        fn unload(&mut self) -> Result<()> {
            self.calls.push("unload");
            self.unload
        }
        fn load(&mut self) -> Result<()> {
            self.calls.push("load");
            if self.loads.len() > 1 {
                self.loads.pop_front().unwrap()
            } else {
                self.loads[0]
            }
        }
        fn now(&mut self) -> Duration {
            self.clock
        }
        fn pause(&mut self) {
            self.clock += POLL;
        }
    }
    const OLD: Result<Job> = Ok(Job::Running(1));
    const NEW: Result<Job> = Ok(Job::Running(2));
    const GONE: Result<Job> = Ok(Job::Absent);

    #[test]
    fn a_replaced_binary_reloads_the_job_after_the_old_one_is_gone() {
        let mut host = Fake::new([OLD, OLD, GONE, Ok(Job::Idle), NEW]);
        assert_eq!(refresh_with(&mut host), Ok(Kept::Reloaded));
        assert_eq!(host.calls, ["unload", "load"]);
        assert!(host.clock >= STEADY);
    }

    #[test]
    fn current_absent_and_idle_jobs_are_left_alone() {
        for (job, kept) in [
            (NEW, Kept::Current),
            (GONE, Kept::NotLoaded),
            (Ok(Job::Idle), Kept::NotRunning),
        ] {
            let mut host = Fake::new([job]);
            assert_eq!(refresh_with(&mut host), Ok(kept));
            assert!(host.calls.is_empty());
        }
    }

    #[test]
    fn uncertain_or_foreign_jobs_are_never_unloaded() {
        let mut unknown = Fake::new([Err("launchctl_status_unavailable")]);
        let mut unreadable = Fake::new([OLD]);
        unreadable.unreadable = true;
        let mut foreign = Fake::new([OLD]);
        foreign.trusted = Err("daemon_file_not_owned");
        for (host, reason) in [
            (&mut unknown, "launchctl_status_unavailable"),
            (&mut unreadable, "running_binary_unreadable"),
            (&mut foreign, "daemon_file_not_owned"),
        ] {
            assert_eq!(refresh_with(host), Err(Failed::Untouched(reason)));
            assert!(host.calls.is_empty());
        }
    }

    #[test]
    fn each_failed_step_reports_what_is_still_running() {
        let mut refused = Fake::new([OLD]);
        refused.unload = Err("launchctl_stop_failed");
        assert_eq!(
            refresh_with(&mut refused),
            Err(Failed::Unloading("launchctl_stop_failed"))
        );
        assert_eq!(refused.calls, ["unload"]);

        let mut stuck = Fake::new([OLD]);
        assert_eq!(
            refresh_with(&mut stuck),
            Err(Failed::Unloading("launchctl_stop_timeout"))
        );
        assert_eq!(stuck.calls, ["unload"]);

        let mut lost = Fake::new([OLD, GONE]);
        lost.loads = VecDeque::from([Err("launchctl_start_failed")]);
        assert_eq!(
            refresh_with(&mut lost),
            Err(Failed::Unloaded("launchctl_start_failed"))
        );
        assert!(lost.calls.len() > 2);
    }

    #[test]
    fn a_transient_load_error_is_retried() {
        let mut host = Fake::new([OLD, GONE, GONE, GONE, NEW]);
        host.loads = VecDeque::from([Err("launchctl_start_failed"), Ok(())]);
        assert_eq!(refresh_with(&mut host), Ok(Kept::Reloaded));
        assert_eq!(host.calls, ["unload", "load", "load"]);
    }

    #[test]
    fn an_unload_capture_error_never_claims_the_job_was_untouched() {
        let mut host = Fake::new([OLD, GONE]);
        host.unload = Err("launchctl_unavailable");
        assert_eq!(
            refresh_with(&mut host),
            Err(Failed::Unloading("launchctl_unavailable"))
        );
        assert_eq!(host.calls, ["unload"]);
    }

    #[test]
    fn a_failed_load_with_uncertain_status_does_not_retry() {
        for reason in ["launchctl_status_unavailable", "user_agent_not_owned"] {
            let mut host = Fake::new([OLD, GONE, Err(reason)]);
            host.loads = VecDeque::from([Err("launchctl_start_failed")]);
            assert_eq!(refresh_with(&mut host), Err(Failed::LoadUnknown(reason)));
            assert_eq!(host.calls, ["unload", "load"]);
        }
        let mut host = Fake::new([OLD, GONE, GONE]);
        host.loads = VecDeque::from([Err("launchctl_unavailable")]);
        assert_eq!(
            refresh_with(&mut host),
            Err(Failed::LoadUnknown("launchctl_unavailable"))
        );
        assert_eq!(host.calls, ["unload", "load"]);
    }

    #[test]
    fn a_job_loaded_despite_an_error_is_confirmed_without_another_load() {
        let mut host = Fake::new([OLD, GONE, NEW]);
        host.loads = VecDeque::from([Err("launchctl_start_failed")]);
        assert_eq!(refresh_with(&mut host), Ok(Kept::Reloaded));
        assert_eq!(host.calls, ["unload", "load"]);
        let mut host = Fake::new([OLD, GONE, GONE, NEW]);
        host.loads = VecDeque::from([Err("launchctl_start_failed")]);
        assert_eq!(refresh_with(&mut host), Ok(Kept::Reloaded));
        assert_eq!(host.calls, ["unload", "load"]);
    }

    #[test]
    fn only_a_steady_installed_process_confirms_the_reload() {
        for job in [Ok(Job::Idle), GONE, OLD, Err("launchctl_unavailable")] {
            let mut host = Fake::new([OLD, GONE, job]);
            assert_eq!(
                refresh_with(&mut host),
                Err(Failed::Unconfirmed("user_agent_not_running"))
            );
        }
        let restarts = (10..200).map(|pid| Ok(Job::Running(pid)));
        let mut looping = Fake::new([OLD, GONE].into_iter().chain(restarts));
        looping.new_pids = (10..200).collect();
        assert!(matches!(
            refresh_with(&mut looping),
            Err(Failed::Unconfirmed(_))
        ));
        // launchd retries a killed first spawn after its throttle interval.
        let throttled = std::iter::repeat_n(Ok(Job::Idle), 44);
        let mut retried = Fake::new([OLD, GONE].into_iter().chain(throttled).chain([NEW]));
        assert_eq!(refresh_with(&mut retried), Ok(Kept::Reloaded));
    }

    #[test]
    fn the_recorded_launchctl_job_is_parsed_from_its_own_fields() {
        let path = Path::new("/Users/alice/Library/LaunchAgents/io.github.zzzhty.nmd-daemon.plist");
        let text =
            include_str!("../../../../tests/fixtures/macos/launchctl-print-gui-501-nmd-daemon.txt");
        assert!(matches!(parse_job(text, path), Ok(Job::Running(_))));
        assert_eq!(
            parse_job(text, Path::new("/other.plist")),
            Err("user_agent_not_owned")
        );
        let nested = "gui/501/x = {\n\tpath = /p\n\tstate = spawn scheduled\n\tc = {\n\t\tstate = running\n\t\tpid = 7\n\t}\n}\n";
        assert_eq!(parse_job(nested, Path::new("/p")), Ok(Job::Idle));
        assert_eq!(
            parse_job("\tpath = /p\n", Path::new("/p")),
            Err("launchctl_status_unavailable")
        );
    }

    #[test]
    fn a_replaced_file_is_told_apart_by_device_and_inode() {
        let text = "p53\nftxt\nD0x1000012\ni21696105\nftxt\nD0x1000012\ni1152921500312613838\n";
        assert_eq!(maps_file(text, (0x1000012, 21696105)), Ok(true));
        assert_eq!(maps_file(text, (0x1000012, 21696106)), Ok(false));
        assert_eq!(maps_file(text, (0x1000013, 21696105)), Ok(false));
        assert_eq!(
            maps_file("", (0x1000012, 21696105)),
            Err("running_binary_unreadable")
        );
    }

    #[test]
    fn the_running_test_binary_is_recognized_with_the_real_tool() {
        let exe = std::env::current_exe().unwrap();
        let meta = fs::metadata(&exe).unwrap();
        let pid = std::process::id().to_string();
        let argv = [
            "/usr/sbin/lsof",
            "-nP",
            "-a",
            "-p",
            &pid,
            "-d",
            "txt",
            "-F",
            "fDi",
        ];
        let (_, out, _) = Live::capture(&argv, 30).unwrap();
        assert_eq!(maps_file(&out, (meta.dev(), meta.ino())), Ok(true));
        assert_eq!(maps_file(&out, (meta.dev(), 1)), Ok(false));
    }

    #[test]
    fn failures_say_the_daemon_is_unaffected_and_how_to_recover() {
        for failed in [
            Failed::Untouched("r"),
            Failed::Unloading("r"),
            Failed::Unloaded("r"),
            Failed::LoadUnknown("r"),
            Failed::Unconfirmed("r"),
        ] {
            let text = describe(Err(failed)).unwrap_err();
            assert!(text.contains("（r）"));
            assert!(text.contains("用户作业步骤未再次改动网络接管"));
            assert!(text.contains("已在前面的守护重载中回退"));
            assert!(text.contains("launchctl "));
        }
        assert!(describe(Err(Failed::Unloaded("r")))
            .unwrap_err()
            .contains("launchctl bootstrap gui/"));
        for failure in [Failed::Untouched("r"), Failed::LoadUnknown("r")] {
            let text = describe(Err(failure)).unwrap_err();
            assert!(text.contains("launchctl print"));
            assert!(!text.contains("launchctl bootout"));
            assert!(!text.contains("launchctl bootstrap"));
        }
        assert!(describe(Ok(Kept::Current)).unwrap().contains("没有重启"));
    }
}
