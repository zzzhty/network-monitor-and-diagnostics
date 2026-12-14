//! Closed set of mutations the macOS controller may perform.
//!
//! The lists match `mutating_allowlisted` in `scripts/macos_takeover.py`.
//! A StableNodeID, `auto:any`, and anything outside this set is rejected
//! before a process is spawned.

#![cfg_attr(not(unix), allow(dead_code))]

pub const TAILSCALE_CANDIDATES: &[&str] = &[
    "/Library/Application Support/nmd/tailscale",
    "/usr/bin/tailscale",
    "/usr/local/bin/tailscale",
    "/opt/homebrew/bin/tailscale",
    "/Applications/Tailscale.app/Contents/MacOS/Tailscale",
];

pub const MIHOMO_CANDIDATES: &[&str] = &[
    "/usr/local/bin/mihomo",
    "/opt/homebrew/bin/mihomo",
    "/usr/local/sbin/mihomo",
];

const LAN_FLAGS: &[&str] = &[
    "--exit-node-allow-lan-access",
    "--exit-node-allow-lan-access=true",
    "--exit-node-allow-lan-access=false",
];

const DNS_FLAGS: &[&str] = &["--accept-dns=true", "--accept-dns=false"];
pub(super) const FLUSH_CACHE: &[&str] = &["/usr/bin/dscacheutil", "-flushcache"];
pub(super) const RELOAD_MDNS: &[&str] = &["/usr/bin/killall", "-HUP", "mDNSResponder"];

pub fn cli_exit_token_allowed(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if value.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    exit_hostname_ok(value)
}

fn exit_hostname_ok(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    if bytes.len() == 1 {
        return true;
    }
    if !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
        return false;
    }
    bytes[1..bytes.len() - 1]
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
}

fn is_exit_flag(item: &str) -> bool {
    item == "--exit-node" || item.starts_with("--exit-node=")
}

fn safe_exit_value(item: &str) -> bool {
    if item == "--exit-node" {
        return true;
    }
    let Some(value) = item.strip_prefix("--exit-node=") else {
        return false;
    };
    cli_exit_token_allowed(value)
}

pub(crate) fn service_name_ok(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return false;
    }
    bytes[1..].iter().all(|byte| {
        byte.is_ascii_alphanumeric()
            || matches!(*byte, b' ' | b'.' | b'_' | b'/' | b'(' | b')' | b'-')
    })
}

fn ipv4_token(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 4
        && parts.iter().all(|part| {
            (1..=3).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn ipv6_body(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b':')
}

pub(super) fn zone_ok(zone: &str) -> bool {
    let bytes = zone.as_bytes();
    if bytes.is_empty() || bytes.len() > 16 {
        return false;
    }
    bytes[0].is_ascii_alphabetic() && bytes[1..].iter().all(|byte| byte.is_ascii_alphanumeric())
}

fn ip_token_ok(value: &str) -> bool {
    if let Some((addr, zone)) = value.split_once('%') {
        return ipv6_body(addr) && zone_ok(zone);
    }
    ipv4_token(value) || ipv6_body(value)
}

fn config_inside_workdir(work: &str, flag: &str, config: &str) -> bool {
    if flag != "-f" {
        return false;
    }
    let work = std::path::Path::new(work);
    let config = std::path::Path::new(config);
    if !super::mac_absolute(work) || !super::mac_absolute(config) {
        return false;
    }
    let has_dot = |path: &std::path::Path| {
        path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
    };
    if has_dot(work) || has_dot(config) {
        return false;
    }
    let Some(name) = config.file_name().and_then(|item| item.to_str()) else {
        return false;
    };
    if name.is_empty() || name == "." || name == ".." {
        return false;
    }
    config.parent() == Some(work)
}

pub fn mutating_allowlisted(argv: &[&str], mihomo_path: Option<&str>) -> bool {
    if argv.is_empty() {
        return false;
    }
    if argv[0] == FLUSH_CACHE[0] || argv[0] == RELOAD_MDNS[0] {
        return argv == FLUSH_CACHE || argv == RELOAD_MDNS;
    }
    if TAILSCALE_CANDIDATES.contains(&argv[0]) && argv.get(1) == Some(&"set") {
        let rest = &argv[2..];
        if rest.is_empty() {
            return false;
        }
        return rest.iter().all(|item| {
            LAN_FLAGS.contains(item)
                || DNS_FLAGS.contains(item)
                || (is_exit_flag(item) && safe_exit_value(item))
        });
    }
    if argv.len() >= 2 && argv[0] == "/usr/sbin/networksetup" && argv[1] == "-setdnsservers" {
        let rest = &argv[2..];
        if rest.len() < 2 || !service_name_ok(rest[0]) {
            return false;
        }
        return rest[1..]
            .iter()
            .all(|item| *item == "Empty" || ip_token_ok(item));
    }
    let mihomo_ok =
        MIHOMO_CANDIDATES.contains(&argv[0]) || mihomo_path.is_some_and(|path| path == argv[0]);
    if !mihomo_ok || argv.get(1) != Some(&"-d") || argv.len() < 5 {
        return false;
    }
    let work = argv[2];
    let flag = argv[argv.len() - 2];
    let config = argv[argv.len() - 1];
    if !config_inside_workdir(work, flag, config) {
        return false;
    }
    let middle = &argv[3..argv.len() - 2];
    middle.is_empty() || middle == ["-t"]
}

#[cfg(test)]
mod tests {
    use super::*;

    const TS: &str = "/usr/local/bin/tailscale";
    const MIHOMO: &str = "/usr/local/bin/mihomo";
    const EXIT_IP: &str = "100.64.0.2";

    #[test]
    fn the_closed_mutation_set_is_allowed() {
        let allowed: &[&[&str]] = &[
            &["/usr/bin/dscacheutil", "-flushcache"],
            &["/usr/bin/killall", "-HUP", "mDNSResponder"],
            &[TS, "set", "--exit-node="],
            &[TS, "set", "--exit-node=100.64.0.2"],
            &[TS, "set", "--exit-node=pinned-exit"],
            &[TS, "set", "--exit-node=", "--accept-dns=true"],
            &[TS, "set", "--exit-node=x", "--exit-node-allow-lan-access"],
            &["/usr/sbin/networksetup", "-setdnsservers", "Wi-Fi", "Empty"],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "192.0.2.53",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "192.0.2.53",
                "192.0.2.54",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "fe80::1%en0",
            ],
            &[MIHOMO, "-d", "/tmp/work", "-f", "/tmp/work/config.yaml"],
            &[
                MIHOMO,
                "-d",
                "/tmp/work",
                "-t",
                "-f",
                "/tmp/work/config.yaml",
            ],
            &[TS, "set", "--exit-node-allow-lan-access=true"],
            &[TS, "set", "--exit-node-allow-lan-access=false"],
            &[TS, "set", "--accept-dns=false"],
        ];
        for argv in allowed {
            assert!(mutating_allowlisted(argv, None), "{argv:?}");
        }
        let _ = EXIT_IP;
    }

    #[test]
    fn everything_else_is_rejected() {
        let rejected: &[&[&str]] = &[
            &["/usr/bin/killall", "-TERM", "mDNSResponder"],
            &["/usr/bin/killall", "-HUP", "other"],
            &["/usr/bin/killall", "-HUP", "mDNSResponder", "other"],
            &["/usr/bin/dscacheutil", "-flushcache", "extra"],
            &[
                "/usr/sbin/networksetup",
                "-setwebproxy",
                "Wi-Fi",
                "127.0.0.1",
                "7897",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setwebproxystate",
                "Wi-Fi",
                "off",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setproxybypassdomains",
                "Wi-Fi",
                "x",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setnetworkserviceenabled",
                "Wi-Fi",
                "off",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "Empty",
                "extra",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi;rm",
                "Empty",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "vps.example.com",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "fe80::1%en0;rm",
            ],
            &[
                "/usr/sbin/networksetup",
                "-setdnsservers",
                "Wi-Fi",
                "fe80::1%",
            ],
            &[TS, "set", "--advertise-routes=10.0.0.0/8"],
            &[TS, "set", "--logout"],
            &[TS, "set"],
            &["/bin/sh", "-c", "true"],
            &["/usr/bin/sudo", TS, "set", "--exit-node="],
            &["/tmp/other/mihomo", "-f", "/tmp/config.yaml"],
            &[MIHOMO, "-t", "-f", "/tmp/config.yaml"],
            &[MIHOMO, "-f", "/tmp/config.yaml"],
            &[MIHOMO, "-d", "/tmp/work", "-f", "/tmp/config.yaml"],
            &[MIHOMO, "-d", "/tmp/work", "-f", "/tmp/work/../config.yaml"],
            &[MIHOMO, "-d", "/tmp/../work", "-f", "/tmp/work/config.yaml"],
            &[MIHOMO, "-d", "/tmp"],
            &[MIHOMO, "-t", "-f", "/tmp/config.yaml", "--ext-ui"],
            &[MIHOMO, "-d", "relative", "-f", "/tmp/config.yaml"],
            &[TS, "set", "--exit-node-allow-lan-access=maybe"],
            &[TS, "set", "--exit-node=bad node"],
            &[TS, "set", "--exit-node=nodekey:abc"],
            &[TS, "set", "--exit-node=auto:any"],
            &[TS, "set", "--exit-node=100.64.0.2/32"],
        ];
        for argv in rejected {
            assert!(!mutating_allowlisted(argv, None), "{argv:?}");
        }
    }

    #[test]
    fn explicit_mihomo_path_widens_only_that_binary() {
        let allowed = [
            "/opt/custom/mihomo",
            "-d",
            "/tmp/work",
            "-t",
            "-f",
            "/tmp/work/c.yaml",
        ];
        assert!(mutating_allowlisted(&allowed, Some("/opt/custom/mihomo")));
        assert!(!mutating_allowlisted(&allowed, Some("/opt/other/mihomo")));
        let outside = [
            "/opt/custom/mihomo",
            "-d",
            "/tmp/work",
            "-f",
            "/tmp/other/c.yaml",
        ];
        assert!(!mutating_allowlisted(&outside, Some("/opt/custom/mihomo")));
    }
}

/// Only the macOS standalone client's enabled VPN service is eligible.
/// No caller-supplied service name, credentials or settings are accepted.
#[cfg(unix)]
pub(super) struct BootVpn(BootAction);

#[cfg(unix)]
enum BootAction {
    Tunnel(String),
    Backend(&'static str),
}

#[cfg(unix)]
impl BootVpn {
    fn service<'a>(list: &'a str, state: &str) -> Option<&'a str> {
        let mut services = list
            .lines()
            .filter(|line| line.starts_with('*') && line.contains("(io.tailscale.ipn.macsys)"));
        let line = services.next()?;
        if services.next().is_some() || !line.trim_end().ends_with("[VPN:io.tailscale.ipn.macsys]")
        {
            return None;
        }
        let mut fields = line.split_whitespace();
        if fields.next()? != "*" || fields.next()? != state {
            return None;
        }
        let uuid = fields.next()?;
        if fields.next()? != "VPN"
            || fields.next()? != "(io.tailscale.ipn.macsys)"
            || uuid.len() != 36
            || !uuid.bytes().enumerate().all(|(i, c)| match i {
                8 | 13 | 18 | 23 => c == b'-',
                _ => c.is_ascii_hexdigit(),
            })
        {
            return None;
        }
        Some(uuid)
    }

    pub(super) fn disconnected(list: &str) -> Option<Self> {
        let uuid = Self::service(list, "(Disconnected)")?;
        Some(Self(BootAction::Tunnel(uuid.into())))
    }

    pub(super) fn stopped_backend(list: &str, cli: &str) -> Option<Self> {
        Self::service(list, "(Connected)")?;
        let trusted = TAILSCALE_CANDIDATES
            .iter()
            .copied()
            .find(|path| *path == cli)?;
        Some(Self(BootAction::Backend(trusted)))
    }

    pub(super) fn method(&self) -> &'static str {
        match self.0 {
            BootAction::Tunnel(_) => "vpn_start",
            BootAction::Backend(_) => "tailscale_up",
        }
    }

    pub(super) fn start_command(&self) -> Vec<&str> {
        match &self.0 {
            BootAction::Tunnel(uuid) => vec!["/usr/sbin/scutil", "--nc", "start", uuid],
            BootAction::Backend(path) => vec![path, "up"],
        }
    }
}

#[cfg(all(test, unix))]
#[test]
fn boot_vpn_rejects_ambiguous_or_unverified_services() {
    let line = r#"* (Disconnected) 12345678-1234-1234-1234-123456789ABC VPN (io.tailscale.ipn.macsys) "Tailscale" [VPN:io.tailscale.ipn.macsys]"#;
    for bad in [
        format!("{line}\n{line}"),
        line.replace('*', " "),
        line.replace("Disconnected", "Connecting"),
        line.replace("Disconnected", "Connected"),
        line.replace("Disconnected", "Disconnecting"),
        line.replacen("io.tailscale.ipn.macsys", "other", 1),
        line.replace("[VPN:io.tailscale.ipn.macsys]", "[VPN:other]"),
        line.replace("12345678-", "--secret-"),
    ] {
        assert!(BootVpn::disconnected(&bad).is_none());
    }
    let connected = line.replace("Disconnected", "Connected");
    assert!(BootVpn::stopped_backend(&connected, "/tmp/tailscale").is_none());
    assert!(BootVpn::stopped_backend(line, TAILSCALE_CANDIDATES[0]).is_none());
    assert!(
        BootVpn::stopped_backend(&format!("{connected}\n{line}"), TAILSCALE_CANDIDATES[0])
            .is_none()
    );
    let cmd = BootVpn::disconnected(line).unwrap();
    assert!(!mutating_allowlisted(&cmd.start_command(), None));
}
