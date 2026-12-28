//! Installed macOS takeover. Build selection and the administrator's
//! opt-in must agree. Trial markers never authorize a resident session.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::jsonutil::{object_get, Json};

use super::dns::parse_scutil_dns;
use super::mihomo;
use super::phase::{self, Supervisor};
use super::preflight_snapshot::proxy_unchanged;
use super::rollback::{owned_regular, read_limited, Host};
use super::watch_controller::{guarded_start, Guards};
use super::{plist, power, prepare, session, watch};

const VALIDATION_WINDOW: Duration = Duration::from_secs(15);
const STARTING_POLL: Duration = Duration::from_secs(2);
const PULSE_PERIOD: Duration = Duration::from_secs(1);
const STARTUP_WINDOW: Duration = Duration::from_secs(60);

pub(super) struct Live {
    ticket: String,
    child: Option<Child>,
    guard: Guards,
    https: StartupHttps,
    start: Instant,
    deadline: Option<i64>,
    next_health: Instant,
    next_pulse: Instant,
    failures: u32,
    health_failure: Option<&'static str>,
    failure_limit: u32,
    active_period: Duration,
    expected_proxy: Json,
    previous_power: Option<power::Sample>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    ManualTrial,
    BootTrial,
    Resident,
}

impl Mode {
    fn selected() -> Option<Self> {
        match (
            cfg!(feature = "macos-resident"),
            cfg!(feature = "isolated-cutover"),
        ) {
            (true, false) => Some(Self::Resident),
            (false, true) if cfg!(feature = "isolated-on-boot") => Some(Self::BootTrial),
            (false, true) => Some(Self::ManualTrial),
            // Default and mixed production/trial builds stay read-only.
            _ => None,
        }
    }

    fn authorized(self, installed: &Path) -> bool {
        let (name, expected) = match self {
            Self::Resident => ("native-cutover.enabled", "nmd-macos-resident-v1"),
            _ => ("native-cutover.experimental", "nmd-macos-manual-cutover"),
        };
        read_limited(&installed.with_file_name(name), 128)
            .is_ok_and(|value| value.trim() == expected)
    }

    fn manual_window(self, request: &Json, on_boot: bool) -> Result<Option<i64>, &'static str> {
        if on_boot && self == Self::ManualTrial {
            return Err("experimental_on_boot_unsupported");
        }
        let seconds = prepare::rollback_window(request)?;
        if seconds.is_none() && self != Self::Resident {
            return Err("experimental_timer_required");
        }
        Ok(seconds)
    }
}

fn installed_mode() -> Option<Mode> {
    let mode = Mode::selected()?;
    let installed = Path::new(plist::INSTALLED_DAEMON);
    (cfg!(target_os = "macos")
        && unsafe { libc::geteuid() } == 0
        && mihomo::trusted_root_executable(installed)
        && mode.authorized(installed))
    .then_some(mode)
}

pub(super) fn enabled() -> bool {
    installed_mode().is_some()
}

pub(super) fn boot_enabled() -> bool {
    matches!(installed_mode(), Some(Mode::BootTrial | Mode::Resident))
}

pub(super) fn resident_enabled() -> bool {
    installed_mode() == Some(Mode::Resident)
}

pub(super) enum Intent<'a> {
    Manual(&'a Json),
    #[cfg(target_os = "macos")]
    Acceptance(&'a Json),
    Boot {
        peer: std::net::SocketAddr,
        window: super::boot::Window,
    },
}

fn ticket() -> Result<String, &'static str> {
    let mut data = [0u8; 16];
    let entropy = std::fs::File::open("/dev/urandom").map_err(|_| "watch_entropy_unavailable")?;
    use std::io::Read;
    (&entropy)
        .read_exact(&mut data)
        .map_err(|_| "watch_entropy_unavailable")?;
    Ok(data.iter().map(|value| format!("{value:02x}")).collect())
}

fn snapshot_name(now: i64) -> Result<String, &'static str> {
    let stamp: libc::time_t = now;
    let mut calendar: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::gmtime_r(&stamp, &mut calendar) }.is_null() {
        return Err("snapshot_clock_unavailable");
    }
    Ok(format!(
        "pre-start-{:04}{:02}{:02}T{:02}{:02}{:02}Z.json",
        calendar.tm_year + 1900,
        calendar.tm_mon + 1,
        calendar.tm_mday,
        calendar.tm_hour,
        calendar.tm_min,
        calendar.tm_sec
    ))
}

fn existing_live_owner(state: &Path) -> Result<(), &'static str> {
    let path = state.join("owned-mihomo.json");
    match std::fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(meta) if owned_regular(&meta) => {
            // The fresh preflight found no Mihomo; forget the stale receipt
            // before launch so it cannot be mistaken for the new process.
            std::fs::remove_file(path).map_err(|_| "mihomo_owner_untrusted")
        }
        _ => Err("mihomo_owner_untrusted"),
    }
}

pub(super) enum StartEvent {
    Staged(Option<i64>),
    Restoring(&'static str),
}

pub(super) fn start(
    state: &Path,
    doc: &Json,
    intent: Intent<'_>,
    tailscale: &str,
    host: &mut dyn Host,
    mut report: impl FnMut(StartEvent),
    recovery: (
        impl Fn() -> Result<(), &'static str>,
        impl FnOnce(&str) -> super::rollback::Outcome,
    ),
) -> Result<Live, &'static str> {
    let (authorize_mutation, restore) = recovery;
    let takeover = object_get(doc, "takeover").ok_or("invalid_takeover")?;
    let on_boot = object_get(takeover, "on_boot") == Some(&Json::Bool(true));
    #[cfg(target_os = "macos")]
    if !matches!(intent, Intent::Acceptance(_)) && super::foreground_resources::trial_reserved() {
        return Err("foreground_trial_reserved");
    }
    let seconds = match intent {
        #[cfg(target_os = "macos")]
        Intent::Acceptance(request) => {
            let seconds = installed_mode()
                .ok_or("prepare_unavailable")?
                .manual_window(request, on_boot)?;
            if seconds != Some(120) || on_boot {
                return Err("invalid_accept_window");
            }
            seconds
        }
        Intent::Manual(request) => installed_mode()
            .ok_or("prepare_unavailable")?
            .manual_window(request, on_boot)?,
        Intent::Boot { peer, window } if on_boot && boot_enabled() => {
            window.check()?;
            if prepare::boot_endpoint(doc)? != peer {
                return Err("boot_endpoint_changed");
            }
            None
        }
        Intent::Boot { .. } => return Err("experimental_on_boot_unsupported"),
    };
    if let Some(path) = object_get(takeover, "state_dir").and_then(Json::as_str) {
        if Path::new(path) != state {
            return Err("daemon_state_path_changed");
        }
    }
    // No existing session may be live or pending before overwriting even
    // private staging artifacts. IPC serializes concurrent starts.
    const ROOT: u32 = 0;
    if phase::recoverable(&session::current(state, ROOT)?.phase) {
        return Err("rollback_pending");
    }
    let authority = super::authority::Authority::installed()?;
    authority.admit(state, false)?;
    let candidate = prepare::preflight(doc, host, tailscale)?;
    let staged = mihomo::stage(
        state,
        doc,
        candidate.config.clone(),
        super::installed::validate_mihomo,
    )?;
    // Capture fresh rollback material after validation, not before it.
    let fresh = prepare::preflight(doc, host, tailscale)?;
    if fresh.config != candidate.config {
        return Err("preflight_interface_changed");
    }
    if let Intent::Boot { peer, window } = intent {
        // The background observation predates validation and the fresh
        // snapshot. A disconnected client must not cross the mutation gate.
        super::boot::probe(host, tailscale)?;
        super::boot::Readiness::Ready.with_peer(
            peer,
            window.remaining(Instant::now()),
            super::boot::tcp_reachable,
        )?;
        window.check()?;
    }
    let expected_proxy = object_get(&fresh.snapshot, "proxy")
        .cloned()
        .ok_or("snapshot_proxy_unavailable")?;
    existing_live_owner(state)?;
    let now = watch::wall().ok_or("snapshot_clock_unavailable")?;
    let deadline = seconds
        .map(|seconds| now.checked_add(seconds).ok_or("watch_deadline_invalid"))
        .transpose()?;
    let ticket = ticket()?;
    let name = snapshot_name(now)?;
    // The foreground final legacy/signal checks must run after all
    // preflight observations and before arming mutation authority.
    authorize_mutation()?;
    #[cfg(target_os = "macos")]
    let acceptance = matches!(intent, Intent::Acceptance(_));
    #[cfg(not(target_os = "macos"))]
    let acceptance = false;
    session::stage_start_kind(
        state,
        ROOT,
        &ticket,
        &name,
        &fresh.snapshot,
        deadline,
        acceptance,
    )?;
    if let Err(error) = authority.arm(state, &ticket, &name) {
        session::abandon_uncommitted(state, ROOT, &ticket)?;
        return Err(error);
    }

    report(StartEvent::Staged(seconds));
    let helper = |watchdog_pid: Option<u32>| {
        let mut command = Command::new(plist::INSTALLED_DAEMON);
        command
            .args([
                "macos",
                "daemon",
                if acceptance { "accept-guard" } else { "watch" },
                "--state-dir",
            ])
            .arg(state)
            .arg("--ticket")
            .arg(&ticket)
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("LANG", "C");
        if acceptance {
            command.arg("--parent").arg(std::process::id().to_string());
            if let Some(pid) = watchdog_pid {
                command.arg("--sentinel").arg(pid.to_string());
            } else {
                command.arg("--watchdog");
            }
        }
        command
    };
    let (guard, launched) = guarded_start(
        state,
        ROOT,
        &ticket,
        (
            &mut helper(None),
            |pid| helper(Some(pid)),
            |watchdog, sentinel| {
                if acceptance {
                    super::accept_evidence::verify_ready(
                        state,
                        &ticket,
                        &name,
                        deadline.ok_or("invalid_accept_window")?,
                        i64::from(std::process::id()),
                        watchdog,
                        sentinel,
                    )
                } else {
                    Ok(())
                }
            },
        ),
        VALIDATION_WINDOW,
        || {
            // Signal/legacy conflict after readiness still cannot start a
            // new mutation. The durable eligible session is safely settled.
            authorize_mutation()?;
            let clear = [tailscale.to_owned(), "set".into(), "--exit-node=".into()];
            host.mutate(&clear).map_err(|_| "exit_node_clear_failed")?;
            let (mut child, mut gate) = staged.waiting_launcher(state, &ticket)?;
            let handoff = staged
                .record_owner(state, child.id(), &ticket, host)
                .and_then(|()| gate.write_all(b"X").map_err(|_| "mihomo_gate_closed"));
            drop(gate);
            if let Err(error) = handoff {
                // Child is an unreaped direct descendant, so its PID has not
                // been reused. Never leave an unrecorded TUN owner behind.
                let pid = child.id() as libc::pid_t;
                if pid > 1 && unsafe { libc::getpgid(pid) } == pid {
                    unsafe {
                        libc::kill(-pid, libc::SIGKILL);
                    }
                } else {
                    let _ = child.kill();
                }
                let _ = child.wait();
                return Err(error);
            }
            Ok(child)
        },
    )?;
    match launched {
        Ok(child) => {
            let now = Instant::now();
            let failure_limit = match object_get(takeover, "critical_failures") {
                Some(Json::Int(value)) => u32::try_from(*value).unwrap_or(1),
                _ => 1,
            };
            Ok(Live {
                ticket,
                child: Some(child),
                guard,
                https: StartupHttps::default(),
                start: now,
                deadline,
                next_health: now,
                next_pulse: now,
                failures: 0,
                health_failure: None,
                failure_limit,
                active_period: Duration::from_secs(
                    match object_get(takeover, "check_interval_seconds") {
                        Some(Json::Int(value)) => u64::try_from(*value).unwrap_or(5),
                        _ => 5,
                    },
                ),
                expected_proxy,
                previous_power: power::sample(),
            })
        }
        Err(error) => {
            report(StartEvent::Restoring(error));
            let _ = session::watch_restore(state, ROOT, &ticket, error, None, restore);
            drop(guard);
            Err(error)
        }
    }
}

fn read(host: &mut dyn Host, tokens: &[&str]) -> Option<String> {
    let argv = tokens
        .iter()
        .map(|item| (*item).to_owned())
        .collect::<Vec<_>>();
    match host.run(&argv) {
        Ok((0, text)) => Some(text),
        _ => None,
    }
}

fn native_dns(host: &mut dyn Host) -> bool {
    read(host, &["/usr/sbin/scutil", "--dns"])
        .is_some_and(|dns| parse_scutil_dns(0, &dns).has_198_18 == Some(true))
}

fn health(
    host: &mut dyn Host,
    tailscale: &str,
    expected_proxy: &Json,
    require_dns: bool,
) -> Result<(), &'static str> {
    super::boot::backend_ready(host, tailscale)?;
    let routes = prepare::route_table(host)?;
    let routes = prepare::usable_routes(&routes)?;
    if !routes
        .tailnet_interface
        .is_some_and(|name| name.starts_with("utun"))
    {
        return Err("tailnet_interface_unavailable");
    }
    let prefs = read(host, &[tailscale, "debug", "prefs"])
        .map(|text| super::rollback::parse_prefs(0, &text))
        .filter(|prefs| object_get(prefs, "status").and_then(Json::as_str) == Some("observed"))
        .ok_or("takeover_tailscale_prefs_unavailable")?;
    for key in ["ExitNodeID", "ExitNodeIP"] {
        match object_get(&prefs, key) {
            None | Some(Json::Null) => {}
            Some(Json::String(value)) if value.is_empty() => {}
            _ => return Err("takeover_exit_node_changed"),
        }
    }
    if require_dns && !native_dns(host) {
        return Err("takeover_dns_unavailable");
    }
    if !proxy_unchanged(host, expected_proxy) {
        return Err("takeover_proxy_changed_or_unavailable");
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct LiveStatus {
    pub pid: Option<i64>,
    pub failures: i64,
    pub health_failure: Option<&'static str>,
    pub deadline_remaining: Option<i64>,
}

// Poll without blocking IPC or watchdog heartbeats. The child writes only
// three bytes, so we can read the pipe after observing its exit.
#[derive(Default)]
struct StartupHttps(Option<(Child, Instant)>);

impl StartupHttps {
    fn cancel(&mut self) {
        if let Some((child, _)) = self.0.take() {
            super::installed::terminate_command(child);
        }
    }

    fn ready(
        &mut self,
        launch: impl FnOnce() -> std::io::Result<Child>,
    ) -> Result<bool, &'static str> {
        let failed = "takeover_ipv4_https_unavailable";
        let Some((mut child, started)) = self.0.take() else {
            self.0 = Some((launch().map_err(|_| failed)?, Instant::now()));
            return Ok(false);
        };
        match child.try_wait() {
            Ok(None) if started.elapsed() < Duration::from_secs(6) => {
                self.0 = Some((child, started));
                Ok(false)
            }
            Ok(Some(status)) => {
                if status.success()
                    && child
                        .wait_with_output()
                        .is_ok_and(|out| out.stdout == b"200")
                {
                    Ok(true)
                } else {
                    Err(failed)
                }
            }
            _ => {
                super::installed::terminate_command(child);
                Err(failed)
            }
        }
    }
}

impl Drop for StartupHttps {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        // Manual IPC stop bypasses finish(). Collect the direct child on
        // every exit path, without signalling it or blocking the watchdog.
        if let Some(child) = self.child.take() {
            super::watch_controller::reap(child);
        }
    }
}

impl Live {
    pub(super) fn status(&self) -> LiveStatus {
        LiveStatus {
            pid: self.child.as_ref().map(|child| i64::from(child.id())),
            failures: i64::from(self.failures),
            health_failure: self.health_failure,
            deadline_remaining: self
                .deadline
                .zip(watch::wall())
                .map(|(deadline, now)| deadline.saturating_sub(now).max(0)),
        }
    }

    pub(super) fn tick(
        &mut self,
        state: &Path,
        supervisor: &mut Supervisor,
        tailscale: &str,
        host: &mut dyn Host,
    ) -> Result<(), &'static str> {
        let now = Instant::now();
        // The watcher checks this same absolute deadline. Classify a normal
        // expiry before attempting a heartbeat (the watcher may already have
        // closed its pipe), not as an automatic fault rollback.
        if self
            .deadline
            .is_some_and(|until| watch::wall().is_none_or(|wall| wall >= until))
        {
            return Err("rollback_after");
        }
        if now >= self.next_pulse {
            self.guard
                .heartbeat()
                .map_err(|_| "watchdog_channel_lost")?;
            self.next_pulse = now + PULSE_PERIOD;
        }
        match self.child.as_mut().map(Child::try_wait) {
            Some(Ok(None)) => {}
            _ => return Err("mihomo_exited"),
        }
        let wake = match (self.previous_power, power::sample()) {
            (previous, Some(current)) => {
                self.previous_power = Some(current);
                previous.is_some_and(|previous| power::woke(previous, current))
            }
            _ => false,
        };
        if !wake && now < self.next_health {
            return Ok(());
        }
        let starting = supervisor.phase == phase::PHASE_STARTING;
        self.next_health = now
            + if starting {
                STARTING_POLL
            } else {
                self.active_period
            };
        let check = health(host, tailscale, &self.expected_proxy, !wake || !starting);
        self.health_failure = check.err();
        if wake && check.is_err() {
            // Preserve the existing immediate rollback rule on unsafe wake.
            return Err("wake_restore");
        }
        if starting {
            if self.start.elapsed() >= STARTUP_WINDOW {
                return Err("ready_timeout");
            }
            if wake || check.is_err() {
                // A response from before a network change cannot establish readiness.
                self.https.cancel();
            }
            if check.is_ok() && (!wake || native_dns(host)) {
                match self.https.ready(super::installed::start_ipv4_https) {
                    Ok(true) => *supervisor = session::mark_active(state, 0, &self.ticket)?,
                    Ok(false) => {}
                    Err(reason) => self.health_failure = Some(reason),
                }
            }
        } else if check.is_ok() {
            self.failures = 0;
        } else {
            self.failures += 1;
            if self.failures >= self.failure_limit {
                return Err("critical_failures");
            }
        }
        Ok(())
    }

    pub(super) fn finish(
        self,
        state: &Path,
        outcome: &str,
        restore: impl FnOnce(&str) -> super::rollback::Outcome,
    ) -> Result<Supervisor, &'static str> {
        let recovered = session::watch_restore(
            state,
            0,
            &self.ticket,
            outcome,
            self.health_failure,
            restore,
        );
        let saved = match recovered? {
            Some(supervisor) => Ok(supervisor),
            None => session::watch_outcome(state, 0, &self.ticket, None),
        }?;
        super::installed::release_authority(state, Some(&self.ticket))?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::write_fixture;

    const TS: &str = "/usr/local/bin/tailscale";

    #[test]
    fn resident_requires_its_own_trusted_marker_and_preserves_explicit_timers() {
        let directory = std::env::temp_dir().join(format!("nmd-mode-{}", std::process::id()));
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&directory)
            .unwrap();
        let binary = directory.join("nmd");
        let trial = directory.join("native-cutover.experimental");
        let marker = directory.join("native-cutover.enabled");
        write_fixture(&trial, "nmd-macos-manual-cutover").unwrap();
        assert!(Mode::BootTrial.authorized(&binary));
        assert!(!Mode::Resident.authorized(&binary));
        write_fixture(&marker, "nmd-macos-manual-cutover").unwrap();
        assert!(!Mode::Resident.authorized(&binary));
        write_fixture(&marker, "nmd-macos-resident-v1\n").unwrap();
        assert!(Mode::Resident.authorized(&binary));
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&marker, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(!Mode::Resident.authorized(&binary));
        std::fs::remove_dir_all(directory).unwrap();

        let request = |seconds| Json::object([("rollback_after_seconds", seconds)]);
        let untimed = request(Json::Null);
        for mode in [Mode::BootTrial, Mode::ManualTrial] {
            assert_eq!(
                mode.manual_window(&untimed, false),
                Err("experimental_timer_required")
            );
        }
        assert_eq!(
            Mode::ManualTrial.manual_window(&request(Json::Int(300)), true),
            Err("experimental_on_boot_unsupported")
        );
        for on_boot in [true, false] {
            assert_eq!(Mode::Resident.manual_window(&untimed, on_boot), Ok(None));
            assert_eq!(
                Mode::Resident.manual_window(&request(Json::Int(300)), on_boot),
                Ok(Some(300))
            );
            assert_eq!(
                Mode::Resident.manual_window(&request(Json::Int(0)), on_boot),
                Err("invalid_rollback_after")
            );
        }
        if cfg!(feature = "macos-resident") {
            assert_eq!(
                Mode::selected(),
                (!cfg!(feature = "isolated-cutover")).then_some(Mode::Resident)
            );
        } else {
            assert_ne!(Mode::selected(), Some(Mode::Resident));
        }
    }

    #[test]
    fn startup_https_requires_a_complete_success_and_allows_retry() {
        use std::process::Stdio;
        let mut probe = StartupHttps::default();
        for (reply, expected) in [
            ("printf 302", false),
            ("printf 503", false),
            ("printf 200; exit 28", false),
            ("printf 200", true),
        ] {
            assert_eq!(
                probe.ready(|| Command::new("/bin/sh")
                    .args(["-c", reply])
                    .stdout(Stdio::piped())
                    .spawn()),
                Ok(false)
            );
            let (child, _) = probe.0.as_mut().unwrap();
            child.wait().unwrap();
            assert_eq!(
                probe.ready(|| panic!("already running")),
                if expected {
                    Ok(true)
                } else {
                    Err("takeover_ipv4_https_unavailable")
                }
            );
        }
        assert!(probe
            .ready(|| Err(std::io::Error::other("missing curl")))
            .is_err());
    }

    #[test]
    fn interrupted_startup_discards_the_old_response() {
        let mut probe = StartupHttps::default();
        assert_eq!(
            probe.ready(|| Command::new("/bin/sleep").arg("30").spawn()),
            Ok(false)
        );
        assert_eq!(probe.ready(|| panic!("duplicate request")), Ok(false));
        probe.cancel();
        assert_eq!(
            probe.ready(|| Command::new("/usr/bin/printf")
                .arg("200")
                .stdout(std::process::Stdio::piped())
                .spawn()),
            Ok(false)
        );
    }

    #[test]
    fn expired_trial_is_not_reported_as_watchdog_fault() {
        let now = Instant::now();
        let mut live = Live {
            ticket: String::new(),
            child: None,
            guard: Guards::default(),
            https: StartupHttps::default(),
            start: now,
            deadline: Some(1),
            next_health: now,
            next_pulse: now,
            failures: 0,
            health_failure: None,
            failure_limit: 1,
            active_period: Duration::from_secs(1),
            expected_proxy: Json::Null,
            previous_power: None,
        };
        struct NoHost;
        impl Host for NoHost {
            fn run(
                &mut self,
                _: &[String],
            ) -> Result<(i32, String), super::super::trust::TakeoverError> {
                panic!("expired trial must not observe host")
            }
            fn mutate(&mut self, _: &[String]) -> Result<(), super::super::trust::TakeoverError> {
                panic!("expired trial must not mutate host")
            }
            fn sleep(&mut self, _: f64) {
                panic!("expired trial must not sleep")
            }
            fn now(&self) -> f64 {
                panic!("expired trial must not consult host clock")
            }
        }
        let mut supervisor = Supervisor::new(phase::PHASE_ACTIVE);
        assert_eq!(
            live.tick(
                Path::new("/not-a-real-state"),
                &mut supervisor,
                TS,
                &mut NoHost
            ),
            Err("rollback_after")
        );
    }

    #[test]
    fn discarding_a_manually_stopped_session_reaps_its_child() {
        let child = Command::new("/usr/bin/true").spawn().unwrap();
        let pid = child.id() as libc::pid_t;
        let now = Instant::now();
        let mut live = Some(Live {
            ticket: String::new(),
            child: Some(child),
            guard: Guards::default(),
            https: StartupHttps::default(),
            start: now,
            deadline: None,
            next_health: now,
            next_pulse: now,
            failures: 0,
            health_failure: None,
            failure_limit: 1,
            active_period: Duration::from_secs(1),
            expected_proxy: Json::Null,
            previous_power: None,
        });
        // A successful IPC stop leaves the event loop to discard Live.
        live.take();
        while unsafe { libc::kill(pid, 0) } == 0 && now.elapsed() < Duration::from_secs(3) {
            std::thread::sleep(Duration::from_millis(10));
        }
        // Reap a leaked child on the regression path. A correct drop has
        // already collected it, so this process no longer owns that PID.
        let rc = unsafe { libc::waitpid(pid, std::ptr::null_mut(), libc::WNOHANG) };
        assert_eq!(rc, -1, "unreaped child after manual stop");
        assert_eq!(
            std::io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
    }

    struct Mock {
        discovery: &'static str,
        proxy: &'static str,
        dns: &'static str,
        prefs: &'static str,
        backend: &'static str,
    }
    impl Host for Mock {
        fn run(
            &mut self,
            argv: &[String],
        ) -> Result<(i32, String), super::super::trust::TakeoverError> {
            let args: Vec<_> = argv.iter().map(String::as_str).collect();
            let text = match args.as_slice() {
                ["/usr/sbin/networksetup", "-listallnetworkservices"] => "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Disabled\nVPN\n",
                ["/usr/sbin/networksetup", "-getproxyautodiscovery", "VPN"] => self.discovery,
                ["/usr/sbin/networksetup", "-getproxyautodiscovery", "Wi-Fi"] => "Auto Proxy Discovery: Off\n",
                ["/usr/sbin/networksetup", "-getwebproxy" | "-getsecurewebproxy" | "-getsocksfirewallproxy" | "-getautoproxyurl", "Wi-Fi" | "VPN"] => "Enabled: No\nServer: \n",
                ["/usr/sbin/scutil", "--proxy"] => self.proxy,
                ["/usr/sbin/scutil", "--dns"] => self.dns,
                [TS, "debug", "prefs"] => self.prefs,
                [TS, "status", "--json"] => self.backend,
                ["/usr/sbin/netstat", "-rn", "-f", "inet"] =>
                    "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#9 UCS utun12\n",
                _ => panic!("unexpected health observation {argv:?}"),
            };
            Ok((0, text.into()))
        }
        fn mutate(&mut self, _: &[String]) -> Result<(), super::super::trust::TakeoverError> {
            panic!("health is read-only")
        }
        fn sleep(&mut self, _: f64) {}
        fn now(&self) -> f64 {
            0.0
        }
    }

    #[test]
    fn native_health_distinguishes_valid_live_state_from_proxy_drift_and_unknown_dns() {
        let mut host = Mock {
            discovery: "",
            proxy: "<dictionary> {\n HTTPEnable : 0\n ProxyAutoConfigEnable : 1\n }",
            dns: "DNS configuration\nresolver #1\n nameserver[0] : 198.18.0.2\n",
            backend: r#"{"BackendState":"Running","Self":{"Online":true}}"#,
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":""}"#,
        };
        let proxy = crate::macos::preflight_snapshot::proxy_snapshot(&mut host).unwrap();
        assert!(proxy_unchanged(&mut host, &proxy));
        assert!(native_dns(&mut host));
        assert_eq!(health(&mut host, TS, &proxy, true), Ok(()));
        host.backend = r#"{"BackendState":"Starting"}"#;
        assert_eq!(
            health(&mut host, TS, &proxy, true),
            Err("tailscale_not_ready")
        );
        host.backend = r#"{"BackendState":"Running","Self":{"Online":true}}"#;
        assert_eq!(health(&mut host, TS, &proxy, true), Ok(()));
        host.proxy = "<dictionary> {\n ProxyAutoConfigEnable : 1\n }";
        assert!(
            proxy_unchanged(&mut host, &proxy),
            "disabled and absent are equivalent"
        );
        host.proxy = "<dictionary> {\n HTTPEnable : 1\n ProxyAutoConfigEnable : 1\n }";
        assert!(!proxy_unchanged(&mut host, &proxy));
        host.proxy = "<dictionary> {\n }";
        assert!(!proxy_unchanged(&mut host, &proxy));
        host.dns = "not a resolver observation";
        assert!(!native_dns(&mut host));
        host.prefs = r#"{"ExitNodeID":"different"}"#;
        assert_eq!(
            health(&mut host, TS, &proxy, true),
            Err("takeover_exit_node_changed")
        );
    }

    #[test]
    fn passive_only_proxy_requires_disabled_services_and_a_complete_dictionary() {
        let mut host = Mock {
            proxy: "<dictionary> {\n  FTPPassive : 1\n}\n",
            discovery: "Auto Proxy Discovery: Off\n",
            dns: "",
            prefs: "",
            backend: "",
        };
        let snapshot = crate::macos::preflight_snapshot::proxy_snapshot(&mut host).unwrap();
        for discovery in [
            "Auto Proxy Discovery: On",
            "",
            "Auto Proxy Discovery: Off\nAuto Proxy Discovery: On",
        ] {
            host.discovery = discovery;
            assert!(!proxy_unchanged(&mut host, &snapshot));
        }
        host.discovery = "Auto Proxy Discovery: Off";
        for proxy in [
            "<dictionary> {\n}",
            "<dictionary> {\n FTPPassive : 1",
            "<dictionary> {\n FTPPassive : 1\n HTTPEnable : ?\n}",
        ] {
            host.proxy = proxy;
            assert!(!proxy_unchanged(&mut host, &snapshot));
        }
        host.proxy = "<dictionary> {\n HTTPEnable : 0\n}";
        assert!(proxy_unchanged(&mut host, &snapshot));
    }
}
