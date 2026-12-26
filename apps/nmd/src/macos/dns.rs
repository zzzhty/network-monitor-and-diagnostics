//! `scutil --dns` parsing for rollback.
//!
//! `DNS configuration` is global even when a resolver has `if_index`.
//! Only the scoped-queries header, or a flags list containing `Scoped`,
//! is scoped. Any other `DNS configuration (...)` header is `other` and
//! stays out of the global nameserver comparison.

#![cfg_attr(not(unix), allow(dead_code))]

use std::net::IpAddr;

pub const SCOPE_CLASSIFICATION: &str = "section_and_flag";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolver {
    pub scope: String,
    pub nameservers: Vec<String>,
    pub domain: Option<String>,
    pub if_index: Option<u32>,
    pub interface: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsParse {
    pub status: &'static str,
    pub resolvers: Vec<Resolver>,
    pub has_198_18: Option<bool>,
}

pub fn dns_configuration_section(header: &str) -> Option<&'static str> {
    if header == "DNS configuration" {
        return Some("global");
    }
    if header == "DNS configuration (for scoped queries)" {
        return Some("scoped");
    }
    if header.starts_with("DNS configuration (") && header.ends_with(')') {
        return Some("other");
    }
    None
}

pub fn parse_scutil_dns(code: i32, text: &str) -> DnsParse {
    if code != 0 {
        return DnsParse {
            status: "unavailable",
            resolvers: Vec::new(),
            has_198_18: None,
        };
    }
    let mut resolvers = Vec::new();
    let mut current: Option<Resolver> = None;
    let mut section = "global".to_string();
    for line in text.split('\n') {
        let stripped = line.trim();
        if let Some(classified) = dns_configuration_section(stripped) {
            section = classified.to_string();
            continue;
        }
        if let Some(rest) = stripped.strip_prefix("resolver #") {
            if rest.chars().all(|ch| ch.is_ascii_digit()) && !rest.is_empty() {
                if let Some(row) = current.take() {
                    resolvers.push(row);
                }
                current = Some(Resolver {
                    scope: section.clone(),
                    nameservers: Vec::new(),
                    domain: None,
                    if_index: None,
                    interface: None,
                });
                continue;
            }
        }
        let Some(row) = current.as_mut() else {
            continue;
        };
        if let Some(value) = field_token(stripped, "nameserver[") {
            if stripped.starts_with("nameserver[") {
                row.nameservers.push(value);
                continue;
            }
        }
        if let Some(value) = prefixed_value(stripped, "domain") {
            row.domain = Some(value.trim_end_matches('.').to_ascii_lowercase());
            continue;
        }
        if let Some(value) = prefixed_value(stripped, "flags") {
            let flags: Vec<&str> = value.split(',').map(str::trim).collect();
            if flags.contains(&"Scoped") {
                row.scope = "scoped".into();
            }
            continue;
        }
        if let Some(value) = prefixed_value(stripped, "if_index") {
            let mut fields = value.split_whitespace();
            row.if_index = fields.next().and_then(|s| s.parse().ok());
            row.interface = fields
                .next()
                .and_then(|s| s.strip_prefix('(')?.strip_suffix(')'))
                .filter(|_| fields.next().is_none())
                .map(str::to_owned);
        }
    }
    if let Some(row) = current {
        resolvers.push(row);
    }
    let seen: Vec<&str> = resolvers
        .iter()
        .flat_map(|row| row.nameservers.iter().map(String::as_str))
        .collect();
    let has_198_18 = if seen.is_empty() {
        None
    } else {
        let mut any = false;
        for item in &seen {
            match resolver_ip(item) {
                Some(addr) => {
                    if in_fake_ip(addr) {
                        any = true;
                    }
                }
                None => {
                    return DnsParse {
                        status: if resolvers.is_empty() {
                            "unavailable"
                        } else {
                            "observed"
                        },
                        resolvers,
                        has_198_18: None,
                    };
                }
            }
        }
        Some(any)
    };
    DnsParse {
        status: if resolvers.is_empty() {
            "unavailable"
        } else {
            "observed"
        },
        resolvers,
        has_198_18,
    }
}

// Darwin prints a link-local resolver as e.g. fe80::1%en0. Preserve the
// original token in the snapshot and only split the zone for IP inspection.
pub(super) fn resolver_ip(value: &str) -> Option<IpAddr> {
    match value.split_once('%') {
        Some((addr, zone)) if super::allow::zone_ok(zone) => addr.parse().ok().map(IpAddr::V6),
        Some(_) => None,
        None => value.parse().ok(),
    }
}

fn field_token(line: &str, prefix: &str) -> Option<String> {
    if !line.starts_with(prefix) {
        return None;
    }
    let after = line[prefix.len()..].split_once(']')?;
    let rest = after.1.trim_start();
    let rest = rest.strip_prefix(':')?.trim();
    let token = rest.split_whitespace().next().unwrap_or("");
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn prefixed_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(key)?;
    let rest = rest.trim_start();
    rest.strip_prefix(':').map(str::trim)
}

pub fn in_fake_ip(addr: IpAddr) -> bool {
    match addr {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            octets[0] == 198 && octets[1] == 18
        }
        IpAddr::V6(_) => false,
    }
}

pub fn normalize_nameserver(value: &str) -> Option<String> {
    let host = value.split('%').next().unwrap_or("").trim();
    if host.is_empty() {
        return None;
    }
    match host.parse::<IpAddr>() {
        Ok(addr) => Some(addr.to_string()),
        Err(_) => Some(value.to_string()),
    }
}

pub fn global_nameserver_set(resolvers: &[Resolver]) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    for row in resolvers {
        if row.scope != "global" {
            continue;
        }
        for item in &row.nameservers {
            if let Some(normalized) = normalize_nameserver(item) {
                found.insert(normalized);
            }
        }
    }
    found
}

pub fn parse_dnsservers(text: &str) -> Option<Vec<String>> {
    let mut servers = Vec::new();
    for line in text.split('\n') {
        let entry = line.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.starts_with("There aren't any") {
            return Some(Vec::new());
        }
        if entry.parse::<IpAddr>().is_err() {
            return None;
        }
        servers.push(entry.to_string());
    }
    Some(servers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_index_stays_global_and_scoped_flag_does_not() {
        let text = "\
DNS configuration\n\
resolver #1\n\
  nameserver[0] : 100.100.100.100\n\
  if_index : 14 (utun7)\n\
  flags : Request A records, Request AAAA records\n\
DNS configuration (for scoped queries)\n\
resolver #1\n\
  nameserver[0] : 198.18.0.2\n\
  flags : Scoped, Request A records\n\
";
        let parsed = parse_scutil_dns(0, text);
        assert_eq!(parsed.resolvers[0].scope, "global");
        assert_eq!(parsed.resolvers[0].if_index, Some(14));
        assert_eq!(parsed.resolvers[1].scope, "scoped");
        assert_eq!(parsed.has_198_18, Some(true));
        let global = global_nameserver_set(&parsed.resolvers);
        assert!(global.contains("100.100.100.100"));
        assert!(!global.iter().any(|item| item.starts_with("198.18")));
    }

    #[test]
    fn scoped_ipv6_nameserver_preserves_the_native_dns_verdict() {
        let parse = |server: &str, extra: &str| {
            parse_scutil_dns(
                0,
                &format!("DNS configuration\nresolver #1\n nameserver[0] : {server}\n{extra}"),
            )
        };
        let clean = parse("fe80::1%en0", "");
        assert_eq!(clean.has_198_18, Some(false));
        assert_eq!(clean.resolvers[0].nameservers, ["fe80::1%en0"]);
        assert!(global_nameserver_set(&clean.resolvers).contains("fe80::1"));
        assert_eq!(
            parse("fe80::1%en0", " nameserver[1] : 198.18.0.2\n").has_198_18,
            Some(true)
        );
        for invalid in ["fe80::1%", "fe80::1%en0%en1", "192.0.2.1%en0", "bad%en0"] {
            assert_eq!(parse(invalid, "").has_198_18, None, "{invalid}");
        }
    }

    #[test]
    fn other_dns_configuration_headers_are_not_global() {
        let text = "\
DNS configuration (service-specific)\n\
resolver #1\n\
  nameserver[0] : 192.0.2.1\n\
";
        let parsed = parse_scutil_dns(0, text);
        assert_eq!(parsed.resolvers[0].scope, "other");
        assert!(global_nameserver_set(&parsed.resolvers).is_empty());
    }
}
