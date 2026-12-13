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
use super::{plist, prepare, session, watch};

// Keep real starts closed until the exec/owner handoff survives a
// controller crash and the isolated Mac acceptance run is recorded.
const EXPERIMENTAL_START_ACCEPTED: bool = false;

const VALIDATION_WINDOW: Duration = Duration::from_secs(15);
const HEALTH_PERIOD: Duration = Duration::from_secs(5);
const PULSE_PERIOD: Duration = Duration::from_secs(1);
const STARTUP_WINDOW: Duration = Duration::from_secs(60);

pub(super) struct Live {
    ticket: String,
    child: Child,
    guard: Guard,
    start: Instant,
    next_health: Instant,
    next_pulse: Instant,
    failures: u32,
    failure_limit: u32,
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
    request: &Json,
    tailscale: &str,
    host: &mut dyn Host,
    validate: impl FnOnce(&[String]) -> Result<(i32, String), &'static str>,
    restore: impl FnOnce(&str) -> String,
) -> Result<Live, &'static str> {
    let seconds = prepare::rollback_window(request)?.ok_or("experimental_timer_required")?;
    let takeover = object_get(doc, "takeover").ok_or("invalid_takeover")?;
    if object_get(takeover, "on_boot") != Some(&Json::Bool(false)) {
        return Err("experimental_on_boot_unsupported");
    }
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
    existing_live_owner(state)?;
    let now = watch::wall().ok_or("snapshot_clock_unavailable")?;
    let deadline = now.checked_add(seconds).ok_or("watch_deadline_invalid")?;
    let ticket = ticket()?;
    let name = snapshot_name(now)?;
    session::stage_start(state, ROOT, &ticket, &name, &fresh.snapshot, Some(deadline))?;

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
                next_health: now,
                next_pulse: now,
                failures: 0,
                failure_limit,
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

impl Live {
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
        if now < self.next_health {
            return Ok(());
        }
        self.next_health = now + HEALTH_PERIOD;
        if supervisor.phase == phase::PHASE_STARTING {
            if native_dns(host) && healthy(host, tailscale) {
                *supervisor = session::mark_active(state, 0, &self.ticket)?;
            } else if self.start.elapsed() >= STARTUP_WINDOW {
                return Err("ready_timeout");
            }
        } else if native_dns(host) && healthy(host, tailscale) {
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
