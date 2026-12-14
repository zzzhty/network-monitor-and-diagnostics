//! Tailscale bootstrap domains must never resolve to a fake IP.
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::process::Command;

pub(crate) const BOOTSTRAP: [&str; 4] = [
    "login.tailscale.com",
    "controlplane.tailscale.com",
    "log.tailscale.com",
    "derp1.tailscale.com",
];

pub(crate) fn real(addresses: &BTreeSet<Ipv4Addr>) -> bool {
    !addresses.is_empty()
        && addresses
            .iter()
            .all(|ip| u32::from(*ip) >> 17 != 0xc6120000 >> 17)
}

pub(crate) fn addresses(host: &str, port: Option<u16>) -> BTreeSet<Ipv4Addr> {
    if let Some(port) = port {
        // The live failure drill talks to a separate loopback resolver.
        // Ignore CNAMEs and never use output from a failed or timed-out dig.
        let result = Command::new("timeout")
            .args([
                "4",
                "dig",
                "@127.0.0.1",
                "-p",
                &port.to_string(),
                "+short",
                "+time=2",
                "+tries=1",
                host,
                "A",
            ])
            .output();
        return result
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.lines().filter_map(|line| line.parse().ok()).collect())
            .unwrap_or_default();
    }
    (host, 443)
        .to_socket_addrs()
        .into_iter()
        .flatten()
        .filter_map(|s| match s.ip() {
            IpAddr::V4(ip) => Some(ip),
            _ => None,
        })
        .collect()
}
