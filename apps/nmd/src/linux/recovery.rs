//! Opt-in system service. Neither the monitor nor a user checkout can invoke
//! the privileged entry point. Probe output stays private to this process.
use crate::runner::{run as command, Captured};
use serde_json::Value;
use std::{
    ffi::OsStr,
    fs,
    net::TcpStream,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const SYSTEMCTL: &str = "/usr/bin/systemctl";
const SERVICE: &str = "tailscaled.service";
const TS: &str = "/usr/bin/tailscale";

fn probe(args: &[&str]) -> Captured {
    command(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 4.)
}

fn output(args: &[&str]) -> Option<String> {
    let result = probe(args);
    (result.code == Some(0) && result.error.is_none()).then_some(result.output)
}

fn instance() -> Option<String> {
    let info = output(&[
        SYSTEMCTL,
        "show",
        "-p",
        "ActiveState",
        "-p",
        "InvocationID",
        SERVICE,
    ])?;
    if !info.lines().any(|s| s == "ActiveState=active") {
        return None;
    }
    info.lines()
        .find_map(|s| s.strip_prefix("InvocationID="))
        .filter(|id| {
            id.len() == 32
                && id.bytes().all(|b| b.is_ascii_hexdigit())
                && id.bytes().any(|b| b != b'0')
        })
        .map(String::from)
}

fn routes(args: &[&str]) -> Option<Vec<Value>> {
    serde_json::from_str(&output(args)?).ok()
}

fn uplink() -> bool {
    routes(&[
        "/usr/bin/ip",
        "-j",
        "route",
        "show",
        "table",
        "main",
        "default",
    ])
    .is_some_and(|rows| {
        rows.iter().any(|row| {
            row["dev"].as_str().is_some_and(|dev| {
                !matches!(dev, "tailscale0" | "mihomo" | "lo")
                    && !dev.contains('/')
                    && fs::read_to_string(format!("/sys/class/net/{dev}/carrier"))
                        .is_ok_and(|s| s.trim() == "1")
            })
        })
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Health {
    Ready,
    Hung(String),
    Other(&'static str),
}

fn backend(status: &Value) -> Result<(), &'static str> {
    match status["BackendState"].as_str() {
        Some("Running") if status["Self"]["Online"] == true => Ok(()),
        Some("Running") => Err("offline"),
        Some("Stopped") => Err("stopped"),
        Some("NeedsLogin" | "NeedsMachineAuth") => Err("authentication_required"),
        _ => Err("backend_not_ready"),
    }
}

fn connectivity() -> Result<(), &'static str> {
    if output(&["/usr/bin/ip", "link", "show", "up", "dev", "tailscale0"])
        .is_none_or(|s| s.trim().is_empty())
    {
        return Err("interface_down");
    }
    if !routes(&["/usr/bin/ip", "-j", "route", "show", "table", "52"])
        .is_some_and(|rows| rows.iter().any(|r| r["dev"] == "tailscale0"))
    {
        return Err("tailnet_routes_missing");
    }
    if let Some(addr) = crate::egress::deployment::tailnet_target().map_err(|_| "target_unknown")? {
        if !routes(&["/usr/bin/ip", "-j", "route", "get", &addr.ip().to_string()])
            .is_some_and(|rows| rows.first().is_some_and(|r| r["dev"] == "tailscale0"))
        {
            return Err("target_route_missing");
        }
        TcpStream::connect_timeout(&addr, Duration::from_secs(3))
            .map_err(|_| "target_tcp_failed")?;
    }
    Ok(())
}

fn sample(
    instance: impl Fn() -> Option<String>,
    uplink: impl Fn() -> bool,
    probe: impl Fn(&[&str]) -> Captured,
    connectivity: impl FnOnce() -> Result<(), &'static str>,
) -> Health {
    let Some(id) = instance() else {
        return Health::Other("service_inactive_or_unknown");
    };
    if !uplink() {
        return Health::Other("uplink_unavailable");
    }
    let status = probe(&[TS, "status", "--json"]);
    if status.error == Some("timeout") {
        // A slow status listing alone is insufficient. Require a second local
        // RPC to time out and discard evidence across service transitions.
        return if probe(&[TS, "ip", "-4"]).error == Some("timeout")
            && uplink()
            && instance().as_ref() == Some(&id)
        {
            Health::Hung(id)
        } else {
            Health::Other("timeout_unconfirmed")
        };
    }
    if status.code != Some(0) {
        return Health::Other("status_failed");
    }
    let Ok(doc) = serde_json::from_str(&status.output) else {
        return Health::Other("status_invalid");
    };
    match backend(&doc).and_then(|_| connectivity()) {
        Ok(()) => Health::Ready,
        Err(reason) => Health::Other(reason),
    }
}

#[derive(Default)]
struct Watch {
    hung: Option<String>,
    failures: u8,
    verifying: bool,
    successes: u8,
}

impl Watch {
    fn tick(
        &mut self,
        health: Health,
        enabled: bool,
        restart: impl FnOnce() -> &'static str,
    ) -> &'static str {
        if !matches!(health, Health::Hung(_)) {
            self.hung = None;
            self.failures = 0;
        }
        if health != Health::Ready {
            self.successes = 0;
        }
        match health {
            Health::Other(reason) => reason,
            Health::Ready if self.verifying => {
                self.successes += 1;
                if self.successes < 3 {
                    return "verifying";
                }
                self.verifying = false;
                "recovered"
            }
            Health::Ready => "ready",
            Health::Hung(id) => {
                if self.hung.as_ref() != Some(&id) {
                    self.hung = Some(id);
                    self.failures = 0;
                }
                self.failures += 1;
                if self.failures < 3 {
                    return "rpc_timeout";
                }
                self.failures = 0;
                if !enabled {
                    return "hung_observe_only";
                }
                let result = restart();
                if result == "restart_requested" {
                    self.verifying = true;
                }
                result
            }
        }
    }
}

// Root-only systemd RuntimeDirectory, preserved across watcher restarts.
// Reserve before the request. An interrupted write consumes the slot safely.
fn reserve(dir: &Path, now: u64) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind, Write};
    let first = dir.join("first");
    match fs::File::create_new(&first) {
        Ok(mut file) => write!(file, "{now}"),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            let last = fs::read_to_string(first)?
                .parse::<u64>()
                .map_err(|_| ErrorKind::InvalidData)?;
            if now.saturating_sub(last) < 600 {
                return Err(Error::from(ErrorKind::WouldBlock));
            }
            fs::File::create_new(dir.join("second")).map(|_| ())
        }
        Err(e) => Err(e),
    }
}

fn restart() -> &'static str {
    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_once('.')?.0.parse().ok());
    let Some(now) = uptime else {
        return "budget_unavailable";
    };
    if reserve(Path::new("/run/nmd-tailscale-watch"), now).is_err() {
        return "restart_suppressed";
    }
    if output(&[
        SYSTEMCTL,
        "--no-block",
        "--job-mode=fail",
        "try-restart",
        SERVICE,
    ])
    .is_some()
    {
        "restart_requested"
    } else {
        "restart_request_failed"
    }
}

pub(crate) fn run(mode: &OsStr) -> i32 {
    let enabled = match mode.to_str() {
        Some("observe") => false,
        Some("recover") => true,
        _ => return 2,
    };
    let mut watch = Watch::default();
    let mut previous = "";
    loop {
        let start = Instant::now();
        let event = watch.tick(
            sample(instance, uplink, probe, connectivity),
            enabled,
            restart,
        );
        if event != previous {
            println!("tailscale_watch={event}");
            previous = event;
        }
        thread::sleep(Duration::from_secs(20).saturating_sub(start.elapsed()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn forbidden() -> &'static str {
        panic!("unexpected restart")
    }

    #[test]
    fn restart_evidence_requires_two_timeouts_and_stable_service_and_uplink() {
        use std::cell::Cell;
        for (second, same, carrier, expected) in [
            ("timeout", true, true, Health::Hung("a".into())),
            (
                "launch_error",
                true,
                true,
                Health::Other("timeout_unconfirmed"),
            ),
            ("timeout", false, true, Health::Other("timeout_unconfirmed")),
            ("timeout", true, false, Health::Other("timeout_unconfirmed")),
        ] {
            let first = Cell::new(true);
            let link = Cell::new(true);
            let result = sample(
                || {
                    Some(
                        if first.replace(false) || same {
                            "a"
                        } else {
                            "b"
                        }
                        .into(),
                    )
                },
                || link.replace(false) || carrier,
                |args| Captured {
                    code: None,
                    output: String::new(),
                    error: Some(match args {
                        [TS, "status", "--json"] => "timeout",
                        [TS, "ip", "-4"] => second,
                        _ => panic!(),
                    }),
                },
                || panic!(),
            );
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn running_alone_cannot_confirm_recovery() {
        let health = sample(
            || Some("a".into()),
            || true,
            |_| Captured {
                code: Some(0),
                error: None,
                output: json!({"BackendState":"Running","Self":{"Online":true}}).to_string(),
            },
            || Err("target_tcp_failed"),
        );
        assert_eq!(health, Health::Other("target_tcp_failed"));
    }

    #[test]
    fn observation_and_nonlocal_faults_never_restart() {
        let mut w = Watch::default();
        for _ in 0..6 {
            w.tick(Health::Hung("a".into()), false, forbidden);
        }
        for (state, reason) in [
            ("Stopped", "stopped"),
            ("NeedsLogin", "authentication_required"),
            ("Running", "offline"),
            ("Starting", "backend_not_ready"),
        ] {
            assert_eq!(
                backend(&json!({"BackendState":state,"Self":{"Online":false}})),
                Err(reason)
            );
            for _ in 0..4 {
                w.tick(Health::Other(reason), true, forbidden);
            }
        }
        for reason in [
            "target_tcp_failed",
            "target_route_missing",
            "uplink_unavailable",
            "timeout_unconfirmed",
            "service_inactive_or_unknown",
        ] {
            for _ in 0..2 {
                w.tick(Health::Hung("a".into()), true, forbidden);
            }
            w.tick(Health::Other(reason), true, forbidden);
        }
    }

    #[test]
    fn require_same_instance_then_verify_three_consecutive_full_samples() {
        let mut w = Watch::default();
        for id in ["a", "a", "b", "b"] {
            w.tick(Health::Hung(id.into()), true, forbidden);
        }
        assert_eq!(
            w.tick(Health::Hung("b".into()), true, || "restart_requested"),
            "restart_requested"
        );
        for _ in 0..2 {
            assert_eq!(w.tick(Health::Ready, true, forbidden), "verifying");
        }
        w.tick(Health::Other("target_tcp_failed"), true, forbidden);
        for _ in 0..2 {
            assert_eq!(w.tick(Health::Ready, true, forbidden), "verifying");
        }
        assert_eq!(w.tick(Health::Ready, true, forbidden), "recovered");
        assert_eq!(w.tick(Health::Ready, true, forbidden), "ready");
    }

    #[test]
    fn budget_survives_watcher_restarts_and_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        reserve(p, 100).unwrap();
        assert!(reserve(p, 699).is_err());
        assert!(reserve(p, 0).is_err());
        reserve(p, 700).unwrap();
        assert!(reserve(p, 2000).is_err());
        let corrupt = tempfile::tempdir().unwrap();
        fs::write(corrupt.path().join("first"), "").unwrap();
        assert!(reserve(corrupt.path(), 3000).is_err());
    }
}
