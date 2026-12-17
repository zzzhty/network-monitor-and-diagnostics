//! One boot claim allows bounded VPN retries and one live takeover.
//! Only the IPC loop may act on a completed read-only probe.
use std::net::{SocketAddr, TcpStream};
use std::process::Child;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use super::allow::BootVpn;
use super::preflight_snapshot::read;
use super::rollback::Host;
use crate::jsonutil::{object_get, parse_json, Json};

const LIMIT: Duration = Duration::from_secs(15 * 60);
const UP_TIMEOUT: Duration = Duration::from_secs(15);
const TCP_TIMEOUT: Duration = Duration::from_secs(3);
const PEER_UNAVAILABLE: &str = "boot_proxy_tcp_unavailable";
const CONNECT_INTERVAL: Duration = Duration::from_secs(30);
const REQUIRED_READY: u8 = 3;
const INTERVAL: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
pub(super) struct Window {
    deadline: Instant,
    wall_deadline: SystemTime,
}

impl Window {
    pub(super) fn remaining(self, now: Instant) -> Duration {
        self.deadline.saturating_duration_since(now).min(
            self.wall_deadline
                .duration_since(SystemTime::now())
                .unwrap_or_default(),
        )
    }

    pub(super) fn check(self) -> Result<(), &'static str> {
        if self.remaining(Instant::now()).is_zero() {
            return Err("boot_network_timeout");
        }
        Ok(())
    }
}

pub(super) fn tcp_reachable(peer: &SocketAddr, timeout: Duration) -> bool {
    TcpStream::connect_timeout(peer, timeout).is_ok()
}

pub(super) enum Readiness {
    Ready,
    Disconnected(BootVpn),
}
type Observation = Result<Readiness, &'static str>;

impl Readiness {
    pub(super) fn with_peer(
        self,
        peer: SocketAddr,
        remaining: Duration,
        connect: impl FnOnce(&SocketAddr, Duration) -> bool,
    ) -> Observation {
        if remaining.is_zero() {
            return Err("boot_network_timeout");
        }
        if matches!(self, Self::Ready) && !connect(&peer, remaining.min(TCP_TIMEOUT)) {
            return Err(PEER_UNAVAILABLE);
        }
        Ok(self)
    }

    // Optional hold in the private trial state. It can only delay handoff:
    // the observer releases it after sampling, then all three checks run.
    pub(super) fn after_baseline(self, state: &std::path::Path) -> Observation {
        if matches!(self, Self::Ready) {
            match std::fs::symlink_metadata(state.join("boot-baseline.pending")) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Ok(meta) if meta.is_file() => return Err("waiting_for_boot_baseline"),
                _ => return Err("boot_baseline_unavailable"),
            }
        }
        Ok(self)
    }
}

#[derive(PartialEq)]
enum Connect {
    NotRequested,
    Requested,
    Failed,
}

pub(super) fn probe(host: &mut dyn Host, tailscale: &str) -> Result<(), &'static str> {
    ready_interface(host, tailscale).map(|_| ())
}

pub(super) fn ready_interface(
    host: &mut dyn Host,
    tailscale: &str,
) -> Result<String, &'static str> {
    let text = super::prepare::route_table(host)?;
    let routes = super::prepare::usable_routes(&text)?;
    let interface = routes
        .tailnet_interface
        .filter(|name| name.starts_with("utun"))
        .ok_or("tailnet_interface_unavailable")?;
    backend_ready(host, tailscale)?;
    Ok(interface.into())
}

pub(super) fn backend_ready(host: &mut dyn Host, tailscale: &str) -> Result<(), &'static str> {
    const ERROR: &str = "tailscale_status_unavailable";
    let raw = read(host, &[tailscale, "status", "--json"], ERROR)?;
    let status = parse_json(&raw, true).map_err(|_| ERROR)?;
    let online = object_get(&status, "Self").and_then(|node| object_get(node, "Online"));
    match object_get(&status, "BackendState").and_then(Json::as_str) {
        Some("Running") if online == Some(&Json::Bool(true)) => Ok(()),
        Some("Stopped")
            if object_get(&status, "AuthURL").is_none_or(|v| v.as_str() == Some("")) =>
        {
            Err("tailscale_stopped")
        }
        _ => Err("tailscale_not_ready"),
    }
}

// A disconnected Network Extension has no Tailnet route and may have no
// CLI socket. Ask macOS for the registered service, never infer disconnect
// from an absent interface alone. The final live preflight calls probe only.
pub(super) fn observe(host: &mut dyn Host, tailscale: &str, uid: Option<u32>) -> Observation {
    match probe(host, tailscale) {
        Ok(()) => Ok(Readiness::Ready),
        Err(
            reason @ ("tailnet_interface_unavailable"
            | "tailscale_stopped"
            | "tailscale_status_unavailable"),
        ) => {
            const LOGIN: &str = "waiting_for_tailscale_app";
            let uid = uid.filter(|id| *id != 0).ok_or(LOGIN)?;
            let processes = read(host, &["/bin/ps", "-axo", "uid=,comm="], LOGIN)?;
            if !processes.lines().any(|line| {
                let mut fields = line.split_whitespace();
                fields.next().and_then(|s| s.parse::<u32>().ok()) == Some(uid)
                    && fields.next() == Some("/Applications/Tailscale.app/Contents/MacOS/Tailscale")
                    && fields.next().is_none()
            }) {
                return Err(LOGIN);
            }
            let list = read(
                host,
                &["/usr/sbin/scutil", "--nc", "list"],
                "vpn_list_unavailable",
            )?;
            if let Some(vpn) = BootVpn::disconnected(&list) {
                return Ok(Readiness::Disconnected(vpn));
            }
            // On macOS, `tailscale down` can stop the backend while the
            // Network Extension remains Connected, even without a utun route.
            let action = BootVpn::stopped_backend(&list, tailscale).ok_or(reason)?;
            if reason != "tailscale_stopped"
                && !(reason == "tailnet_interface_unavailable"
                    && backend_ready(host, tailscale) == Err("tailscale_stopped"))
            {
                return Err(reason);
            }
            const PREFS: &str = "tailscale_resume_not_confirmed";
            let raw = read(host, &[tailscale, "debug", "prefs"], PREFS)?;
            let prefs = parse_json(&raw, true).map_err(|_| PREFS)?;
            if object_get(&prefs, "LoggedOut") != Some(&Json::Bool(false))
                || object_get(&prefs, "WantRunning") != Some(&Json::Bool(false))
            {
                return Err(PREFS);
            }
            Ok(Readiness::Disconnected(action))
        }
        Err(reason) => Err(reason),
    }
}

struct Pending {
    next: Instant,
    next_connect: Instant,
    up: Option<(Child, Instant)>,
    worker: Option<JoinHandle<Observation>>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some((child, _)) = self.up.take() {
            // Only an unreaped CLI launched by this boot attempt is ours.
            super::installed::terminate_command(child);
        }
    }
}

pub(super) struct Boot {
    pub window: Window,
    pub on_boot: bool,
    connect: Connect,
    pub connect_attempts: u32,
    pub connect_method: Option<&'static str>,
    pub ready_streak: u8,
    pub reason: Option<&'static str>,
    pending: Option<Pending>,
}

impl Boot {
    pub(super) fn new(on_boot: bool, claimed: bool, now: Instant) -> Self {
        let pending = (claimed && on_boot).then(|| Pending {
            next: now,
            next_connect: now,
            up: None,
            worker: None,
        });
        Self {
            window: Window {
                deadline: now + LIMIT,
                wall_deadline: SystemTime::now() + LIMIT,
            },
            on_boot,
            connect: Connect::NotRequested,
            connect_attempts: 0,
            connect_method: None,
            ready_streak: 0,
            reason: pending.as_ref().map(|_| "checking_network"),
            pending,
        }
    }

    pub(super) fn connect_status(&self) -> &'static str {
        match self.connect {
            Connect::NotRequested => "not_requested",
            Connect::Requested => "requested",
            Connect::Failed => "failed",
        }
    }

    pub(super) fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn cancel(&mut self) {
        if self.pending.take().is_some() {
            self.reason = Some("boot_cancelled");
        }
    }

    // Only a failed proxy probe *before* session staging can retry the
    // handoff. Keep the original deadline and the VPN retry cooldown.
    pub(super) fn finish_handoff(&mut self, error: Option<&'static str>) {
        self.reason = error;
        if error == Some(PEER_UNAVAILABLE) {
            self.ready_streak = 0;
        } else {
            self.pending = None;
        }
    }

    // Never join a running CLI command on the IPC thread. A cancelled or
    // expired probe may finish reading, but cannot schedule a takeover.
    pub(super) fn poll(
        &mut self,
        now: Instant,
        probe: impl FnOnce() -> Observation + Send + 'static,
        connect: impl FnOnce(&BootVpn) -> Result<Option<Child>, &'static str>,
    ) -> bool {
        let Some(wait) = &mut self.pending else {
            return false;
        };
        if self.window.remaining(now).is_zero() {
            self.pending = None;
            self.reason = Some("boot_network_timeout");
            return false;
        }
        if let Some((mut child, started)) = wait.up.take() {
            match child.try_wait() {
                Ok(None) if now.duration_since(started) < UP_TIMEOUT => {
                    wait.up = Some((child, started));
                    return false;
                }
                Ok(Some(status)) if status.success() => {}
                result => {
                    self.connect = Connect::Failed;
                    self.reason = Some(if matches!(result, Ok(None)) {
                        "tailscale_up_timeout"
                    } else {
                        "tailscale_connect_failed"
                    });
                    if !matches!(result, Ok(Some(_))) {
                        super::installed::terminate_command(child);
                    }
                }
            }
        }
        if let Some(worker) = wait.worker.take() {
            if !worker.is_finished() {
                wait.worker = Some(worker);
                return false;
            }
            match worker.join().unwrap_or(Err("boot_probe_failed")) {
                Ok(Readiness::Disconnected(vpn)) => {
                    self.ready_streak = 0;
                    // A command result never confirms connectivity. Require a
                    // fresh observation of a stopped tunnel or backend for every retry.
                    if now >= wait.next_connect {
                        wait.next_connect = now + CONNECT_INTERVAL;
                        match connect(&vpn) {
                            Ok(child) => {
                                wait.up = child.map(|child| (child, now));
                                self.connect = Connect::Requested;
                            }
                            Err("tailscale_connect_failed") => self.connect = Connect::Failed,
                            Err(reason) => {
                                self.connect = Connect::Failed;
                                self.reason = Some(reason);
                                self.pending = None;
                                return false;
                            }
                        }
                        self.connect_attempts += 1;
                        self.connect_method = Some(vpn.method());
                    }
                    self.reason = Some(if self.connect == Connect::Failed {
                        "tailscale_connect_failed"
                    } else {
                        "waiting_for_tailscale_connection"
                    });
                }
                Ok(Readiness::Ready) => {
                    self.ready_streak += 1;
                    if self.ready_streak >= REQUIRED_READY {
                        self.reason = None;
                        wait.next = now + INTERVAL;
                        return true;
                    }
                    self.reason = Some("confirming_network_stability");
                    wait.next = now + INTERVAL;
                }
                Err(reason) => {
                    self.ready_streak = 0;
                    self.reason = Some(reason);
                }
            }
        }
        if wait.up.is_none() && now >= wait.next {
            wait.next = now + INTERVAL;
            match thread::Builder::new().spawn(probe) {
                Ok(worker) => wait.worker = Some(worker),
                Err(_) => {
                    self.ready_streak = 0;
                    self.reason = Some("boot_probe_failed");
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_connect(_: &BootVpn) -> Result<Option<Child>, &'static str> {
        panic!("unexpected connect")
    }

    fn finish_probe(boot: &Boot) {
        let until = Instant::now() + Duration::from_secs(3);
        while boot
            .pending
            .as_ref()
            .and_then(|p| p.worker.as_ref())
            .is_some_and(|task| !task.is_finished())
        {
            assert!(Instant::now() < until);
            thread::yield_now();
        }
    }

    #[test]
    fn acceptance_baseline_blocks_only_the_handoff_and_never_follows_a_symlink() {
        let dir = std::env::temp_dir().join(format!("nmd-baseline-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("boot-baseline.pending");
        std::fs::write(&path, "").unwrap();
        assert!(matches!(
            Readiness::Ready.after_baseline(&dir),
            Err("waiting_for_boot_baseline")
        ));
        assert!(matches!(
            disconnected().unwrap().after_baseline(&dir),
            Ok(Readiness::Disconnected(_))
        ));
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(dir.join("missing"), &path).unwrap();
        assert!(Readiness::Ready.after_baseline(&dir).is_err());
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(
            Readiness::Ready.after_baseline(&dir),
            Ok(Readiness::Ready)
        ));
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn boot_waits_for_reconnection_then_allows_exactly_one_start() {
        let start = Instant::now();
        let mut boot = Boot::new(true, true, start);
        let mut attempts = Vec::new();
        for second in [0, 20, 99, 111, 113, 115, 120] {
            let now = start + Duration::from_secs(second);
            let result = match second {
                0 => Err("preflight_default_route_missing"),
                20 => Err("tailnet_interface_unavailable"),
                99 => Err("tailscale_not_ready"),
                _ => Ok(()),
            };
            assert!(!boot.poll(now, move || result.map(|_| Readiness::Ready), no_connect));
            finish_probe(&boot);
            if boot.poll(now, || panic!("probe repeated without delay"), no_connect) {
                attempts.push(second);
                boot.finish_handoff(None);
            }
            if let Err(reason) = result {
                assert_eq!(boot.reason, Some(reason));
            }
        }
        assert_eq!(attempts, [115]);
        assert!(!boot.waiting());
    }

    fn disconnected() -> Observation {
        Ok(Readiness::Disconnected(BootVpn::disconnected(r#"* (Disconnected) 12345678-1234-1234-1234-123456789ABC VPN (io.tailscale.ipn.macsys) "Tailscale" [VPN:io.tailscale.ipn.macsys]"#).unwrap()))
    }

    fn sample(
        boot: &mut Boot,
        now: Instant,
        probe: fn() -> Observation,
        connect: impl FnOnce(&BootVpn) -> Result<Option<Child>, &'static str>,
    ) -> bool {
        assert!(!boot.poll(now, probe, no_connect));
        finish_probe(boot);
        boot.poll(now, || panic!("overlapping probe"), connect)
    }

    fn stopped_backend() -> Observation {
        let line = r#"* (Connected) 12345678-1234-1234-1234-123456789ABC VPN (io.tailscale.ipn.macsys) "Tailscale" [VPN:io.tailscale.ipn.macsys]"#;
        Ok(Readiness::Disconnected(
            BootVpn::stopped_backend(line, super::super::allow::TAILSCALE_CANDIDATES[0]).unwrap(),
        ))
    }

    #[test]
    fn slow_up_remains_cancellable_and_cannot_confirm_readiness_or_extend_the_window() {
        let now = Instant::now();
        for (start, cancel) in [(0, false), (0, true), (895, false)] {
            let mut boot = Boot::new(true, true, now);
            let requested = now + Duration::from_secs(start);
            assert!(!sample(&mut boot, requested, stopped_backend, |_| {
                Ok(Some(
                    std::process::Command::new("/bin/sleep")
                        .arg("30")
                        .spawn()
                        .unwrap(),
                ))
            }));
            assert_eq!(boot.connect_method, Some("tailscale_up"));
            let never = || panic!("overlapping probe");
            assert!(!boot.poll(requested + Duration::from_secs(3), never, no_connect));
            assert_eq!(boot.connect_status(), "requested");
            assert_eq!(boot.ready_streak, 0);
            if cancel {
                boot.cancel();
                assert!(!boot.poll(requested + UP_TIMEOUT, never, no_connect));
                assert_eq!(boot.reason, Some("boot_cancelled"));
                assert!(!boot.waiting());
            } else if start == 895 {
                assert!(!boot.poll(now + LIMIT, never, no_connect));
                assert_eq!(boot.reason, Some("boot_network_timeout"));
                assert!(!boot.waiting());
            } else {
                assert!(!boot.poll(requested + Duration::from_secs(14), never, no_connect));
                let after = requested + Duration::from_secs(15);
                assert!(!boot.poll(after, || Ok(Readiness::Ready), no_connect));
                assert_eq!(boot.reason, Some("tailscale_up_timeout"));
                assert_eq!(boot.connect_status(), "failed");
                finish_probe(&boot);
                assert!(!boot.poll(after, never, no_connect));
                assert_eq!(boot.ready_streak, 1);
            }
            assert_eq!(boot.connect_attempts, 1);
        }
    }

    #[test]
    fn tcp_check_only_runs_online_and_uses_the_remaining_budget() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let peer = listener.local_addr().unwrap();
        let never = |_: &SocketAddr, _: Duration| panic!("unexpected TCP connection");
        assert!(matches!(
            disconnected().unwrap().with_peer(peer, LIMIT, never),
            Ok(Readiness::Disconnected(_))
        ));
        assert!(matches!(
            Readiness::Ready.with_peer(peer, Duration::ZERO, never),
            Err("boot_network_timeout")
        ));
        for remaining in [LIMIT, Duration::from_millis(500)] {
            assert!(Readiness::Ready
                .with_peer(peer, remaining, |addr, timeout| {
                    assert_eq!(timeout, remaining.min(Duration::from_secs(3)));
                    tcp_reachable(addr, timeout)
                })
                .is_ok());
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            assert_eq!(std::io::Read::read(&mut socket, &mut [0u8]).unwrap(), 0);
        }
    }

    #[test]
    fn peer_failure_cannot_restart_the_fifteen_minute_window() {
        let start = Instant::now();
        let mut boot = Boot::new(true, true, start);
        for second in [0, 300, 600, 898] {
            assert!(!sample(
                &mut boot,
                start + Duration::from_secs(second),
                || Err(PEER_UNAVAILABLE),
                no_connect
            ));
            assert_eq!(boot.ready_streak, 0);
            assert!(boot.waiting());
        }
        assert!(!boot.poll(start + LIMIT, || Ok(Readiness::Ready), no_connect));
        assert_eq!(boot.reason, Some("boot_network_timeout"));
        assert!(!boot.waiting());
    }

    #[test]
    fn a_peer_timeout_before_baseline_and_during_confirmation_retries_without_another_up() {
        let start = Instant::now();
        let mut boot = Boot::new(true, true, start);
        let peer = "[fd7a:115c:a1e0::42]:3128".parse().unwrap();
        let mut handoffs = Vec::new();
        for second in [0, 10, 12, 14, 850, 852, 854, 862, 864, 866] {
            let now = start + Duration::from_secs(second);
            let probe = move || {
                let online = Readiness::Ready;
                online.with_peer(peer, Duration::from_secs(3), |addr, timeout| {
                    assert_eq!(*addr, peer);
                    assert!(timeout <= Duration::from_secs(3));
                    !matches!(second, 0 | 14)
                })
            };
            assert!(!boot.poll(now, probe, no_connect));
            finish_probe(&boot);
            if boot.poll(now, || panic!("extra probe"), no_connect) {
                handoffs.push(second);
                boot.finish_handoff((second == 854).then_some(PEER_UNAVAILABLE));
            }
            if matches!(second, 0 | 14 | 854) {
                assert_eq!(boot.reason, Some(PEER_UNAVAILABLE));
                assert_eq!(boot.ready_streak, 0);
                assert!(boot.waiting());
            }
        }
        assert_eq!(handoffs, [854, 866]);
        assert!(!boot.waiting());
    }

    #[test]
    fn transient_connect_failure_and_late_recovery_need_three_stable_observations() {
        let start = Instant::now();
        let mut boot = Boot::new(true, true, start);
        let at = |second| start + Duration::from_secs(second);
        let mut requests = 0;
        for second in [0, 2, 28, 30, 58, 60] {
            assert!(!sample(&mut boot, at(second), disconnected, |_| {
                requests += 1;
                if second == 0 {
                    Err("tailscale_connect_failed")
                } else {
                    Ok(None)
                }
            }));
            assert!(boot.waiting());
            assert_eq!(requests, 1 + second / 30);
        }
        assert_eq!(boot.connect_status(), "requested");
        assert!(!sample(
            &mut boot,
            at(90),
            || Err("tailnet_interface_unavailable"),
            no_connect
        ));
        let ready = || Ok(Readiness::Ready);
        for second in [600, 602] {
            assert!(!sample(&mut boot, at(second), ready, no_connect));
        }
        assert!(!sample(
            &mut boot,
            at(604),
            || Err("tailscale_not_ready"),
            no_connect
        ));
        for second in [606, 608] {
            assert!(!sample(&mut boot, at(second), ready, no_connect));
        }
        assert!(sample(&mut boot, at(610), ready, no_connect));
        boot.finish_handoff(None);
        assert_eq!(boot.ready_streak, 3);
        assert_eq!(boot.connect_attempts, 3);
        assert!(!boot.waiting());
        assert!(!boot.poll(at(650), disconnected, no_connect));
    }

    #[test]
    fn repeated_command_failures_stop_at_the_original_fifteen_minute_deadline() {
        let start = Instant::now();
        let mut boot = Boot::new(true, true, start);
        let mut requests = 0;
        for second in (0..900).step_by(30) {
            assert!(!sample(
                &mut boot,
                start + Duration::from_secs(second),
                disconnected,
                |_| {
                    requests += 1;
                    Err("tailscale_connect_failed")
                }
            ));
            assert!(boot.waiting());
        }
        assert_eq!(requests, 30);
        assert_eq!(boot.connect_attempts, requests);
        assert_eq!(boot.connect_status(), "failed");
        assert!(!boot.poll(start + Duration::from_secs(900), disconnected, no_connect));
        assert_eq!(boot.reason, Some("boot_network_timeout"));
        assert!(!boot.waiting());
    }

    #[test]
    fn disabled_cancelled_expired_or_failed_boot_cannot_send_another_request() {
        let now = Instant::now();
        for (enabled, claimed, cancel, delay) in [
            (false, true, false, INTERVAL),
            (true, false, false, INTERVAL),
            (true, true, true, INTERVAL),
            (true, true, false, LIMIT),
        ] {
            let mut boot = Boot::new(enabled, claimed, now);
            assert!(!boot.poll(now, disconnected, no_connect));
            finish_probe(&boot);
            if cancel {
                boot.cancel();
            }
            assert!(!boot.poll(now + delay, disconnected, no_connect));
            assert!(!boot.waiting());
        }
        let mut boot = Boot::new(true, true, now);
        assert!(!boot.poll(now, disconnected, no_connect));
        finish_probe(&boot);
        assert!(!boot.poll(now, disconnected, |_| Err("native_tailscale_untrusted")));
        assert_eq!(boot.connect_status(), "failed");
        assert_eq!(boot.reason, Some("native_tailscale_untrusted"));
        assert!(!boot.waiting());
        assert!(!boot.poll(now + INTERVAL, || Ok(Readiness::Ready), no_connect));
    }

    #[test]
    fn late_success_cannot_revive_an_expired_or_cancelled_boot() {
        let now = Instant::now();
        for cancel in [true, false] {
            let mut boot = Boot::new(true, true, now);
            let (send, recv) = std::sync::mpsc::channel();
            assert!(!boot.poll(
                now,
                move || {
                    recv.recv().unwrap();
                    Ok(Readiness::Ready)
                },
                no_connect
            ));
            assert!(!boot.poll(now + INTERVAL, || panic!("overlapping probe"), no_connect));
            if cancel {
                boot.cancel()
            }
            send.send(()).unwrap();
            finish_probe(&boot);
            assert!(!boot.poll(
                if cancel { now + INTERVAL } else { now + LIMIT },
                || Ok(Readiness::Ready),
                no_connect
            ));
            assert!(!boot.waiting());
            assert_eq!(
                boot.reason,
                Some(if cancel {
                    "boot_cancelled"
                } else {
                    "boot_network_timeout"
                })
            );
        }
    }
}
