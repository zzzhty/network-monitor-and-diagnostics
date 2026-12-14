//! Opt-in macOS observations. Only IP literals may be dialled, and raw
//! peer documents, DNS addresses and non-local proxies stay out of SQLite.
use super::*;
use crate::jsonutil::Json::{Array, Bool, Int, Null};
use crate::jsonutil::{parse_json, upsert};
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

type Reading = Result<String, &'static str>;
trait Host {
    fn read(&self, args: &[&str]) -> Reading;
    fn tailscale(&self) -> Option<&'static str>;
    fn tcp(&self, addr: SocketAddr, seconds: u64) -> (&'static str, i64);
}

#[cfg(test)]
#[path = "readonly_tests.rs"]
mod tests;

mod proxy;
mod routes;

pub(crate) const TAILSCALE: [&str; 4] = [
    "/usr/bin/tailscale",
    "/usr/local/bin/tailscale",
    "/opt/homebrew/bin/tailscale",
    "/Applications/Tailscale.app/Contents/MacOS/Tailscale",
];
const SETUP: &str = "/usr/sbin/networksetup";
const PROTOCOLS: [(&str, &str); 3] = [
    ("http", "-getwebproxy"),
    ("https", "-getsecurewebproxy"),
    ("socks", "-getsocksfirewallproxy"),
];

struct System;
impl Host for System {
    fn tailscale(&self) -> Option<&'static str> {
        use std::os::unix::fs::PermissionsExt;
        TAILSCALE.into_iter().find(|path| {
            std::fs::metadata(path)
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
    }
    fn read(&self, args: &[&str]) -> Reading {
        let (seconds, limit) = match args {
            ["/usr/sbin/netstat", "-rn", "-f", "inet" | "inet6"]
            | ["/usr/sbin/scutil", "--dns" | "--proxy"]
            | [SETUP, "-listallnetworkservices"] => (2, 65536),
            [SETUP, flag, service]
                if PROTOCOLS.iter().any(|(_, f)| f == flag) && proxy::service_name(service) =>
            {
                (2, 65536)
            }
            [path, "status", "--json"] if TAILSCALE.contains(path) => (3, 1024 * 1024),
            _ => return Err("command_not_run"),
        };
        let argv = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        match crate::macos::bounded_output(&argv, Duration::from_secs(seconds), limit) {
            Ok((0, text)) => Ok(text),
            Ok(_) => Err("command_failed"),
            Err(error) => Err(match error.code.as_str() {
                "timeout" => "timeout",
                "tool_missing" => "tool_missing",
                "output_too_large" => "output_too_large",
                "invalid_text" => "invalid_text",
                "permission_denied" => "permission_denied",
                _ => "command_failed",
            }),
        }
    }
    fn tcp(&self, addr: SocketAddr, seconds: u64) -> (&'static str, i64) {
        use std::io::ErrorKind;
        let start = Instant::now();
        let status = match std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(seconds))
        {
            Ok(_) => "ok",
            Err(e) => match e.kind() {
                ErrorKind::ConnectionRefused => "refused",
                ErrorKind::TimedOut => "timeout",
                ErrorKind::AddrNotAvailable
                | ErrorKind::HostUnreachable
                | ErrorKind::NetworkUnreachable
                | ErrorKind::ConnectionReset => "unreachable",
                _ => "error",
            },
        };
        (status, start.elapsed().as_millis().min(120000) as i64)
    }
}
fn string(s: &str) -> Json {
    Json::String(s.into())
}
fn optional(s: Option<&str>) -> Json {
    s.map_or(Null, string)
}
fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> Json {
    Array(items.into_iter().map(string).collect())
}
fn field<'a>(j: &'a Json, key: &str) -> Option<&'a str> {
    object_get(j, key).and_then(Json::as_str)
}
fn set(doc: &mut Json, key: &str, value: Json) {
    let Json::Object(pairs) = doc else {
        unreachable!("report must be an object")
    };
    upsert(pairs, key, value);
}

pub(crate) fn collect(settings: &Json) -> Json {
    observe(settings, &System)
}

fn observe(settings: &Json, host: &dyn Host) -> Json {
    let mut commands = vec![];
    let mut read = |args: &[&str]| {
        commands.push(strings(args.iter().copied()));
        host.read(args)
    };
    let target = object_get(settings, "vps").and_then(|v| {
        let ip = field(v, "host")?.parse::<IpAddr>().ok()?;
        let Int(port) = object_get(v, "port")? else {
            return None;
        };
        let port = u16::try_from(*port).ok()?;
        (!matches!(port, 0 | 22)).then(|| SocketAddr::new(ip, port))
    });
    let ipv4 = read(&["/usr/sbin/netstat", "-rn", "-f", "inet"]);
    let ipv6 = target
        .filter(SocketAddr::is_ipv6)
        .map(|_| read(&["/usr/sbin/netstat", "-rn", "-f", "inet6"]));
    let dns = dns(read(&["/usr/sbin/scutil", "--dns"]));
    let proxy = proxy::observe(&mut read, host);
    let ts = summary(
        host.tailscale()
            .map_or(Err("tool_missing"), |p| read(&[p, "status", "--json"])),
    );
    let routes = routes::observe(ipv4, ipv6, target.map(|t| t.ip()));
    let complete = matches!(field(&ts, "availability"), Some("healthy" | "offline"))
        && [&dns, &proxy, &routes]
            .into_iter()
            .all(|s| field(s, "status") == Some("observed"));
    // Even a refused TCP connection (or no configured target) is an observation.
    let mut report = static_report(
        "macos",
        settings,
        if complete { "observed" } else { "partial" },
        "",
    );
    set(&mut report, "reason", Null);
    set(&mut report, "commands", Array(commands));
    set(
        &mut report,
        "dead_proxy_blocks_health_claim",
        Bool(field(&proxy, "effect") == Some("system_proxy_clients_blocked")),
    );
    for (key, value) in [
        ("tailscale", ts),
        ("dns", dns),
        ("routes", routes),
        ("system_proxy", proxy),
        ("vps_tcp", vps(host, target)),
    ] {
        set(&mut report, key, value);
    }
    report
}

pub(crate) fn tailscale_status() -> Reading {
    let path = System.tailscale().ok_or("tailscale_missing")?;
    System.read(&[path, "status", "--json"])
}

pub(crate) fn summary(text: Reading) -> Json {
    let doc = match text.and_then(|s| parse_json(&s, false).map_err(|_| "invalid_json")) {
        Ok(v) if v.as_object().is_some() => v,
        Ok(_) => return tailscale("invalid_shape", "unavailable"),
        Err(reason) => return tailscale(reason, "unavailable"),
    };
    let backend = field(&doc, "BackendState").filter(|s| {
        s.len() <= 32
            && s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    });
    let online = object_get(&doc, "Self")
        .and_then(|v| object_get(v, "Online"))
        .filter(|v| matches!(v, Bool(_)));
    let peers = object_get(&doc, "Peer").and_then(Json::as_object);
    let (state, reason) = match (backend, online) {
        (None, _) | (_, None) => ("unknown", Some("missing_field")),
        (Some("Running"), Some(Bool(true))) => ("healthy", None),
        _ => ("offline", Some("not_running")),
    };
    Json::object([
        ("availability", string(state)),
        ("reason", optional(reason)),
        ("backend_state", optional(backend)),
        ("self_online", online.cloned().unwrap_or(Null)),
        (
            "peer_summary",
            string(if peers.is_some() { "known" } else { "unknown" }),
        ),
        ("peer_count", peers.map_or(Null, |p| Int(p.len() as i64))),
        (
            "peers_online",
            peers.map_or(Null, |p| {
                Int(p
                    .iter()
                    .filter(|(_, peer)| object_get(peer, "Online") == Some(&Bool(true)))
                    .count() as i64)
            }),
        ),
    ])
}

fn dns(text: Reading) -> Json {
    let text = match text {
        Ok(t) if t.contains("resolver #") || t.contains("nameserver[") => t,
        Ok(_) => return blank_dns("unknown", "invalid_dns_output"),
        Err(e) => return blank_dns("unavailable", e),
    };
    let (mut count, mut fake, mut native, mut magic, mut bad) = (0, false, false, false, false);
    for line in text.lines() {
        let Some((name, value)) = line.trim().split_once(':') else {
            continue;
        };
        let Some(idx) = name
            .trim()
            .strip_prefix("nameserver[")
            .and_then(|s| s.strip_suffix(']'))
        else {
            continue;
        };
        if idx.is_empty()
            || !idx.bytes().all(|b| b.is_ascii_digit())
            || value.split_whitespace().count() != 1
        {
            continue;
        }
        // scutil includes the scope ID on link-local IPv6 resolvers.
        // Only the address family and counts are retained.
        let address = match value.trim().split_once('%') {
            Some((ip, zone))
                if !zone.is_empty()
                    && !zone.contains('%')
                    && zone.bytes().all(|b| b.is_ascii_graphic()) =>
            {
                ip.parse::<std::net::Ipv6Addr>().ok().map(IpAddr::V6)
            }
            Some(_) => None,
            None => value.trim().parse::<IpAddr>().ok(),
        };
        match address {
            Some(ip) => {
                count += 1;
                fake |= matches!(ip,IpAddr::V4(addr) if addr.octets()[..2]==[198,18]);
                native |= ip == IpAddr::from([198, 18, 0, 2]);
                magic |= ip == IpAddr::from([100, 100, 100, 100]);
            }
            None => bad = true,
        }
    }
    Json::object([
        ("status", string(if bad { "unknown" } else { "observed" })),
        ("reason", optional(bad.then_some("non_ip_nameserver"))),
        ("nameserver_count", Int(count)),
        ("fake_ip_resolver_present", Bool(fake)),
        ("native_tun_resolver_present", Bool(native)),
        ("magic_dns_present", Bool(magic)),
    ])
}

pub(crate) fn address_class(ip: IpAddr) -> &'static str {
    match ip {
        IpAddr::V4(a) if a.octets()[0] == 100 && (64..=127).contains(&a.octets()[1]) => {
            "tailnet_ipv4"
        }
        IpAddr::V6(a) if a.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0] => "tailnet_ipv6",
        _ => "other",
    }
}

fn vps(host: &dyn Host, target: Option<SocketAddr>) -> Json {
    let mut result = blank_vps("not_configured", "");
    set(&mut result, "reason", Null);
    if let Some(addr) = target {
        let (status, ms) = host.tcp(addr, 2);
        set(&mut result, "status", string(status));
        set(&mut result, "port", Int(addr.port().into()));
        set(
            &mut result,
            "address_class",
            string(address_class(addr.ip())),
        );
        set(
            &mut result,
            "host_fingerprint",
            Json::String(hex16(addr.ip().to_string().as_bytes())),
        );
        set(&mut result, "elapsed_ms", Int(ms));
    }
    result
}

#[cfg(test)]
#[test]
fn collector_stdout_noise_stays_out_of_the_json() {
    // The observer captures a command and its descendants through one pipe.
    // A protocol consumer must never see unparsed command output.
    let argv = [
        "/bin/sh".to_owned(),
        "-c".to_owned(),
        "echo PRIVATE_PARENT; /bin/sh -c 'echo PRIVATE_CHILD'".to_owned(),
    ];
    let (code, stdout) =
        crate::macos::bounded_output(&argv, Duration::from_secs(3), 65536).unwrap();
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), "PRIVATE_PARENT\nPRIVATE_CHILD");
    let report = summary(Ok(stdout));
    assert_eq!(field(&report, "reason"), Some("invalid_json"));
    let json = crate::jsonutil::dumps(&report, None).unwrap();
    assert!(!json.contains("PRIVATE_"));
    assert!(parse_json(&json, false).is_ok());
}
