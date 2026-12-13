//! Experimental manual cutover. The launcher will not reach this path unless
//! a root-owned installed opt-in explicitly selects it. On-boot stays closed.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::jsonutil::{object_get, Json};

use super::dns::parse_scutil_dns;
use super::mihomo;
use super::phase::{self, Supervisor};
use super::rollback::{owned_regular, read_limited, Host};
use super::routes::parse_ipv4_routes;
use super::watch_controller::{guarded_start, Guard};
use super::{plist, power, preflight_snapshot, prepare, session, watch};

// Keep real starts closed until the exec/owner handoff survives a
// controller crash and the isolated Mac acceptance run is recorded.
const EXPERIMENTAL_START_ACCEPTED: bool = cfg!(feature = "isolated-cutover");
const EXPERIMENTAL_BOOT_ACCEPTED: bool = cfg!(feature = "isolated-on-boot");

const VALIDATION_WINDOW: Duration = Duration::from_secs(15);
const STARTING_POLL: Duration = Duration::from_secs(2);
const PULSE_PERIOD: Duration = Duration::from_secs(1);
const STARTUP_WINDOW: Duration = Duration::from_secs(60);

pub(super) struct Live {
    ticket: String,
    child: Child,
    guard: Guard,
    start: Instant,
    deadline: Option<i64>,
    next_health: Instant,
    next_pulse: Instant,
    failures: u32,
    failure_limit: u32,
    active_period: Duration,
    expected_proxy: Json,
    previous_power: Option<power::Sample>,
}

pub(super) fn enabled() -> bool {
    if !EXPERIMENTAL_START_ACCEPTED || !cfg!(target_os = "macos") || unsafe { libc::geteuid() } != 0
    {
        return false;
    }
    let installed = Path::new(plist::INSTALLED_DAEMON);
    if !mihomo::trusted_root_executable(installed) {
        return false;
    }
    let marker = installed.with_file_name("native-cutover.experimental");
    read_limited(&marker, 128).is_ok_and(|value| value.trim() == "nmd-macos-manual-cutover")
}

pub(super) fn boot_enabled() -> bool {
    EXPERIMENTAL_BOOT_ACCEPTED && enabled()
}

pub(super) enum Intent<'a> {
    Manual(&'a Json),
    Boot,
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

pub(super) fn start(
    state: &Path,
    doc: &Json,
    intent: Intent<'_>,
    tailscale: &str,
    host: &mut dyn Host,
    validate: impl FnOnce(&[String]) -> Result<(i32, String), &'static str>,
    restore: impl FnOnce(&str) -> String,
) -> Result<Live, &'static str> {
    let takeover = object_get(doc, "takeover").ok_or("invalid_takeover")?;
    let on_boot = object_get(takeover, "on_boot") == Some(&Json::Bool(true));
    let seconds = match intent {
        Intent::Manual(request) => {
            if on_boot && !boot_enabled() {
                return Err("experimental_on_boot_unsupported");
            }
            Some(prepare::rollback_window(request)?.ok_or("experimental_timer_required")?)
        }
        Intent::Boot if on_boot && boot_enabled() => None,
        Intent::Boot => return Err("experimental_on_boot_unsupported"),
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
    let candidate = prepare::preflight(doc, host, tailscale)?;
    let staged = mihomo::stage(state, doc, candidate.config.clone(), validate)?;
    // Capture fresh rollback material after validation, not before it.
    let fresh = prepare::preflight(doc, host, tailscale)?;
    if fresh.config != candidate.config {
        return Err("preflight_interface_changed");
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
    session::stage_start(state, ROOT, &ticket, &name, &fresh.snapshot, deadline)?;

    let mut helper = Command::new(plist::INSTALLED_DAEMON);
    helper
        .args(["macos", "daemon", "watch", "--state-dir"])
        .arg(state)
        .arg("--ticket")
        .arg(&ticket)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("LANG", "C");
    let (guard, launched) =
        guarded_start(state, ROOT, &ticket, &mut helper, VALIDATION_WINDOW, || {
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
        })?;
    match launched {
        Ok(child) => {
            let now = Instant::now();
            let failure_limit = match object_get(takeover, "critical_failures") {
                Some(Json::Int(value)) => u32::try_from(*value).unwrap_or(1),
                _ => 1,
            };
            Ok(Live {
                ticket,
                child,
                guard,
                start: now,
                deadline,
                next_health: now,
                next_pulse: now,
                failures: 0,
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
            let _ = session::watch_restore(state, ROOT, &ticket, error, restore);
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

fn enabled_proxies(snapshot: &Json) -> Option<std::collections::BTreeSet<String>> {
    if object_get(snapshot, "status").and_then(Json::as_str) != Some("observed") {
        return None;
    }
    let fields = object_get(snapshot, "protocols")?.as_object()?;
    if fields.is_empty() {
        return None;
    }
    let mut enabled = std::collections::BTreeSet::new();
    for (name, config) in fields {
        match object_get(config, "enabled") {
            Some(Json::Bool(true)) => {
                enabled.insert(name.to_ascii_lowercase());
            }
            Some(Json::Bool(false)) => {}
            _ => return None,
        }
    }
    Some(enabled)
}

fn proxy_unchanged(host: &mut dyn Host, expected: &Json) -> bool {
    let Some(expected) = enabled_proxies(expected) else {
        return false;
    };
    preflight_snapshot::proxy_snapshot(host)
        .ok()
        .and_then(|live| enabled_proxies(&live))
        .as_ref()
        == Some(&expected)
}

fn healthy(host: &mut dyn Host, tailscale: &str) -> bool {
    let prefs = read(host, &[tailscale, "debug", "prefs"])
        .map(|text| super::rollback::parse_prefs(0, &text));
    let clear = prefs.is_some_and(|prefs| {
        object_get(&prefs, "status").and_then(Json::as_str) == Some("observed")
            && ["ExitNodeID", "ExitNodeIP"]
                .iter()
                .all(|key| match object_get(&prefs, key) {
                    None | Some(Json::Null) => true,
                    Some(Json::String(value)) => value.is_empty(),
                    _ => false,
                })
    });
    clear
        && read(host, &["/usr/sbin/netstat", "-rn", "-f", "inet"]).is_some_and(|text| {
            parse_ipv4_routes(&text).is_some_and(|routes| {
                routes.tailnet_interface.is_some() && !routes.defaults.is_empty()
            })
        })
}

#[derive(Default)]
pub(super) struct LiveStatus {
    pub pid: Option<i64>,
    pub failures: i64,
    pub deadline_remaining: Option<i64>,
}

impl Live {
    pub(super) fn status(&self) -> LiveStatus {
        LiveStatus {
            pid: Some(i64::from(self.child.id())),
            failures: i64::from(self.failures),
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
        if now >= self.next_pulse {
            self.guard
                .heartbeat()
                .map_err(|_| "watchdog_channel_lost")?;
            self.next_pulse = now + PULSE_PERIOD;
        }
        match self.child.try_wait() {
            Ok(None) => {}
            _ => return Err("mihomo_exited"),
        }
        let wake = match (self.previous_power, power::sample()) {
            (previous, Some(current)) => {
                self.previous_power = Some(current);
                previous.is_some_and(|previous| power::woke(previous, current))
            }
            _ => false,
        };
        if wake {
            // On wake don't wait several failure intervals before restoring.
            // Starting can still be waiting for the native resolver, but its
            // exit route and proxy must already be consistent.
            let routes_ok = healthy(host, tailscale) && proxy_unchanged(host, &self.expected_proxy);
            if !routes_ok || (supervisor.phase == phase::PHASE_ACTIVE && !native_dns(host)) {
                return Err("wake_restore");
            }
        }
        if now < self.next_health {
            return Ok(());
        }
        self.next_health = now
            + if supervisor.phase == phase::PHASE_STARTING {
                STARTING_POLL
            } else {
                self.active_period
            };
        if supervisor.phase == phase::PHASE_STARTING {
            if self.start.elapsed() >= STARTUP_WINDOW {
                return Err("ready_timeout");
            }
            if native_dns(host)
                && healthy(host, tailscale)
                && proxy_unchanged(host, &self.expected_proxy)
            {
                *supervisor = session::mark_active(state, 0, &self.ticket)?;
            }
        } else if native_dns(host)
            && healthy(host, tailscale)
            && proxy_unchanged(host, &self.expected_proxy)
        {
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
        mut self,
        state: &Path,
        outcome: &str,
        restore: impl FnOnce(&str) -> String,
    ) -> Result<Supervisor, &'static str> {
        let recovered = session::watch_restore(state, 0, &self.ticket, outcome, restore);
        let _ = self.child.try_wait();
        match recovered? {
            Some(supervisor) => Ok(supervisor),
            None => session::current(state, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TS: &str = "/usr/local/bin/tailscale";

    struct Mock {
        proxy: &'static str,
        dns: &'static str,
        prefs: &'static str,
    }
    impl Host for Mock {
        fn run(
            &mut self,
            argv: &[String],
        ) -> Result<(i32, String), super::super::trust::TakeoverError> {
            let args: Vec<_> = argv.iter().map(String::as_str).collect();
            let text = match args.as_slice() {
                ["/usr/sbin/scutil", "--proxy"] => self.proxy,
                ["/usr/sbin/scutil", "--dns"] => self.dns,
                [TS, "debug", "prefs"] => self.prefs,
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
            proxy: "<dictionary> {\n HTTPEnable : 0\n ProxyAutoConfigEnable : 1\n }",
            dns: "DNS configuration\nresolver #1\n nameserver[0] : 198.18.0.2\n",
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":""}"#,
        };
        let proxy = preflight_snapshot::proxy_snapshot(&mut host).unwrap();
        assert!(proxy_unchanged(&mut host, &proxy));
        assert!(native_dns(&mut host));
        assert!(healthy(&mut host, TS));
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
        assert!(!healthy(&mut host, TS));
    }
}
