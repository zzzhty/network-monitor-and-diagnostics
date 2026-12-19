//! Evidence observed before cutover. Nothing is written or armed here.

use std::net::IpAddr;

use crate::jsonutil::{object_get, parse_json, Json};

use super::dns::{DnsParse, SCOPE_CLASSIFICATION};
use super::rollback::{parse_prefs, Host};
use super::routes::Ipv4Routes;

fn str_value(value: &str) -> Json {
    Json::String(value.to_owned())
}

pub(super) fn read(
    host: &mut dyn Host,
    argv: &[&str],
    error: &'static str,
) -> Result<String, &'static str> {
    let argv = argv
        .iter()
        .map(|item| (*item).to_string())
        .collect::<Vec<_>>();
    match host.run(&argv) {
        Ok((0, text)) => Ok(text),
        _ => Err(error),
    }
}

pub(super) fn proxy_snapshot(host: &mut dyn Host) -> Result<Json, &'static str> {
    const ERROR: &str = "snapshot_proxy_unavailable";
    let text = read(host, &["/usr/sbin/scutil", "--proxy"], ERROR)?;
    if !text.trim_start().starts_with("<dictionary>") {
        return Err(ERROR);
    }
    let mut flags = std::collections::BTreeMap::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let Some(kind) = key.trim().strip_suffix("Enable") else {
            continue;
        };
        if kind.is_empty() || !kind.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err(ERROR);
        }
        let enabled = match value.trim() {
            "0" => false,
            "1" => true,
            _ => return Err(ERROR),
        };
        if flags.insert(kind, enabled).is_some() {
            return Err(ERROR);
        }
    }
    if flags.is_empty() {
        // With a VPN exit macOS can publish just FTPPassive. This is
        // not a proxy switch. Require independent, explicit negative
        // observations for all enabled services before accepting it.
        let mut lines = text.trim().lines().map(str::trim);
        if lines.next() != Some("<dictionary> {")
            || lines.next() != Some("FTPPassive : 1")
            || lines.next() != Some("}")
            || lines.next().is_some()
        {
            return Err(ERROR);
        }
        for service in enabled_services(host, ERROR)? {
            for verb in PROXY_READS {
                let output = read(host, &[NET, verb, &service], ERROR)?;
                let disabled = if verb == "-getproxyautodiscovery" {
                    output.trim() == "Auto Proxy Discovery: Off"
                } else {
                    let mut flags = output
                        .lines()
                        .filter_map(|line| line.trim().strip_prefix("Enabled:"));
                    flags.next().map(str::trim) == Some("No") && flags.next().is_none()
                };
                if !disabled {
                    return Err(ERROR);
                }
            }
        }
    }
    Ok(Json::object([
        ("status", str_value("observed")),
        (
            "protocols",
            Json::Object(
                flags
                    .into_iter()
                    .map(|(kind, enabled)| {
                        (
                            kind.to_owned(),
                            Json::object([("enabled", Json::Bool(enabled))]),
                        )
                    })
                    .collect(),
            ),
        ),
    ]))
}

fn enabled_proxies(snapshot: &Json) -> Option<std::collections::BTreeSet<String>> {
    if object_get(snapshot, "status").and_then(Json::as_str) != Some("observed") {
        return None;
    }
    let fields = object_get(snapshot, "protocols")?.as_object()?;
    // Python can record an observed, empty protocols map. A fresh read
    // still has to pass the stricter proxy_snapshot checks above.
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

pub(super) fn proxy_unchanged(host: &mut dyn Host, expected: &Json) -> bool {
    let Some(expected) = enabled_proxies(expected) else {
        return false;
    };
    proxy_snapshot(host)
        .ok()
        .and_then(|live| enabled_proxies(&live))
        .as_ref()
        == Some(&expected)
}

const NET: &str = "/usr/sbin/networksetup";
pub(super) const PROXY_READS: [&str; 5] = [
    "-getwebproxy",
    "-getsecurewebproxy",
    "-getsocksfirewallproxy",
    "-getautoproxyurl",
    "-getproxyautodiscovery",
];

fn enabled_services(host: &mut dyn Host, error: &'static str) -> Result<Vec<String>, &'static str> {
    let list = read(host, &[NET, "-listallnetworkservices"], error)?;
    let mut services = Vec::new();
    let mut rows = list.lines().filter(|row| !row.trim().is_empty());
    if !rows
        .next()
        .is_some_and(|line| line.starts_with("An asterisk"))
    {
        return Err(error);
    }
    for name in rows {
        if name.starts_with('*') {
            continue;
        }
        if !super::allow::service_name_ok(name) || services.contains(&name) || services.len() >= 32
        {
            return Err(error);
        }
        services.push(name);
    }
    if services.is_empty() {
        return Err(error);
    }
    Ok(services.into_iter().map(str::to_owned).collect())
}

fn service_snapshot(host: &mut dyn Host) -> Result<Json, &'static str> {
    const ERROR: &str = "snapshot_service_dns_unavailable";
    let services = enabled_services(host, ERROR)?;
    let observations = services
        .into_iter()
        .map(|name| {
            let text = read(host, &[NET, "-getdnsservers", &name], ERROR)?;
            let servers = super::dns::parse_dnsservers(&text).ok_or(ERROR)?;
            Ok(Json::object([
                ("service", Json::String(name)),
                ("status", str_value("observed")),
                (
                    "dnsservers",
                    Json::Array(servers.into_iter().map(Json::String).collect()),
                ),
            ]))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json::Array(observations))
}

fn pinned_exit_token(
    host: &mut dyn Host,
    tailscale: &str,
    prefs: &Json,
) -> Result<Json, &'static str> {
    const ERROR: &str = "snapshot_exit_unrestorable";
    let id = object_get(prefs, "ExitNodeID")
        .and_then(Json::as_str)
        .filter(|value| !value.is_empty());
    let raw_ip = object_get(prefs, "ExitNodeIP")
        .and_then(Json::as_str)
        .filter(|value| !value.is_empty());
    if let Some(raw) = raw_ip {
        let ip = raw.parse::<IpAddr>().map_err(|_| ERROR)?;
        if ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() {
            return Err(ERROR);
        }
        return Ok(Json::String(ip.to_string()));
    }
    let Some(id) = id else {
        return Ok(Json::Null);
    };
    let status = read(host, &[tailscale, "status", "--json"], ERROR)?;
    let status = parse_json(&status, true).map_err(|_| ERROR)?;
    let peers = object_get(&status, "Peer")
        .and_then(Json::as_object)
        .ok_or(ERROR)?;
    let mut matching = peers.iter().filter(|(_, peer)| {
        object_get(peer, "ID").and_then(Json::as_str) == Some(id)
            && object_get(peer, "ExitNodeOption") == Some(&Json::Bool(true))
    });
    let (_, peer) = matching.next().ok_or(ERROR)?;
    if matching.next().is_some() {
        return Err(ERROR);
    }
    let ips = object_get(peer, "TailscaleIPs")
        .and_then(Json::as_array)
        .ok_or(ERROR)?;
    let usable = ips
        .iter()
        .filter_map(|item| item.as_str()?.parse::<IpAddr>().ok())
        .filter(|ip| !ip.is_unspecified() && !ip.is_loopback() && !ip.is_multicast());
    let ip = usable.min_by_key(|ip| !ip.is_ipv4()).ok_or(ERROR)?;
    Ok(Json::String(ip.to_string()))
}

fn prefs_observed(prefs: &Json) -> bool {
    object_get(prefs, "status").and_then(Json::as_str) == Some("observed")
        && ["ExitNodeID", "ExitNodeIP"].iter().all(|key| {
            matches!(
                object_get(prefs, key),
                None | Some(Json::Null | Json::String(_))
            )
        })
        && ["CorpDNS", "ExitNodeAllowLANAccess"]
            .iter()
            .all(|key| matches!(object_get(prefs, key), Some(Json::Bool(_))))
}

// A native rollback must have collected preferences and DNS for the
// enabled services. Keep the legacy recovery reader permissive.
pub(super) fn has_rearm_evidence(snapshot: &Json) -> bool {
    let Some(services) = object_get(snapshot, "dns")
        .and_then(|dns| object_get(dns, "services"))
        .and_then(Json::as_array)
    else {
        return false;
    };
    object_get(snapshot, "kind").and_then(Json::as_str) == Some("macos_pre_start_snapshot")
        && object_get(snapshot, "schema_version") == Some(&Json::Int(1))
        && object_get(snapshot, "tailscale")
            .and_then(|tail| object_get(tail, "prefs"))
            .is_some_and(prefs_observed)
        && !services.is_empty()
        && services.iter().all(|row| {
            object_get(row, "status").and_then(Json::as_str) == Some("observed")
                && object_get(row, "service")
                    .and_then(Json::as_str)
                    .is_some_and(super::allow::service_name_ok)
                && object_get(row, "dnsservers")
                    .and_then(Json::as_array)
                    .is_some_and(|servers| servers.iter().all(|item| item.as_str().is_some()))
        })
}

pub(super) fn collect(
    host: &mut dyn Host,
    tailscale: &str,
    routes: Ipv4Routes<'_>,
    dns: DnsParse,
) -> Result<Json, &'static str> {
    let iface = routes
        .tailnet_interface
        .ok_or("tailnet_interface_unavailable")?;
    let prefs = parse_prefs(
        0,
        &read(
            host,
            &[tailscale, "debug", "prefs"],
            "snapshot_prefs_unavailable",
        )?,
    );
    if !prefs_observed(&prefs) {
        return Err("snapshot_prefs_unavailable");
    }
    let exit_token = pinned_exit_token(host, tailscale, &prefs)?;
    let proxy = proxy_snapshot(host)?;
    let services = service_snapshot(host)?;
    let defaults = routes
        .defaults
        .into_iter()
        .map(|(gateway, interface)| {
            Json::object([
                ("family", Json::Int(4)),
                ("gateway", str_value(gateway)),
                ("interface", str_value(interface)),
            ])
        })
        .collect();
    let resolvers = dns
        .resolvers
        .into_iter()
        .map(|row| {
            Json::object([
                ("scope", Json::String(row.scope)),
                ("domain", row.domain.map_or(Json::Null, Json::String)),
                (
                    "nameservers",
                    Json::Array(row.nameservers.into_iter().map(Json::String).collect()),
                ),
                (
                    "if_index",
                    row.if_index
                        .map_or(Json::Null, |index| Json::Int(i64::from(index))),
                ),
            ])
        })
        .collect();
    Ok(Json::object([
        ("schema_version", Json::Int(1)),
        ("kind", str_value("macos_pre_start_snapshot")),
        (
            "tailscale",
            Json::object([("prefs", prefs), ("exit_node_cli", exit_token)]),
        ),
        ("proxy", proxy),
        (
            "routes",
            Json::object([(
                "inet",
                Json::object([
                    ("status", str_value("observed")),
                    ("default", Json::Array(defaults)),
                    (
                        "tailnet",
                        Json::object([
                            ("interface", str_value(iface)),
                            ("status", str_value("observed")),
                        ]),
                    ),
                ]),
            )]),
        ),
        (
            "dns",
            Json::object([
                ("status", str_value("observed")),
                ("scope_classification", str_value(SCOPE_CLASSIFICATION)),
                ("resolver_domains_observed", Json::Bool(true)),
                ("resolvers", Json::Array(resolvers)),
                ("services", services),
                ("has_198_18", Json::Bool(false)),
            ]),
        ),
    ]))
}
