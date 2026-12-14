//! Diagnostic route lookup includes defaults and host routes. Takeover uses
//! a separate, stricter check for ownership of the Tailnet interface.
use super::*;
use std::collections::BTreeSet;

fn network(token: &str, v6: bool) -> Option<(u128, u8)> {
    if token == "default" || (!v6 && token == "0.0.0.0") {
        return Some((0, 0));
    }
    let (addr, mask) = match token.split_once('/') {
        Some((addr, p)) => (addr, Some(p.parse::<u8>().ok()?)),
        None => (token, None),
    };
    if v6 {
        let prefix = mask.unwrap_or(128);
        return (prefix <= 128)
            .then_some((u128::from(addr.parse::<std::net::Ipv6Addr>().ok()?), prefix));
    }
    let mut bytes = [0u8; 4];
    let mut size = 0;
    for octet in addr.split('.') {
        if !octet.bytes().all(|b| b.is_ascii_digit()) || (octet.len() > 1 && octet.starts_with('0'))
        {
            return None;
        }
        *bytes.get_mut(size)? = octet.parse().ok()?;
        size += 1;
    }
    let prefix = mask.unwrap_or(size as u8 * 8);
    (prefix <= 32).then_some((u128::from(u32::from_be_bytes(bytes)) << 96, prefix))
}

#[derive(Default)]
struct Table<'a> {
    defaults: Vec<&'a str>,
    best: BTreeSet<&'a str>,
    prefix: u8,
}
fn parse(text: &str, v6: bool, target: Option<IpAddr>) -> Option<Table<'_>> {
    let mut lines = text
        .lines()
        .map(|s| s.split_whitespace().collect::<Vec<_>>())
        .filter(|v| !v.is_empty());
    let col = lines.find_map(|cols| {
        if cols.starts_with(&["Destination", "Gateway", "Flags"]) {
            cols.iter().position(|s| *s == "Netif")
        } else {
            None
        }
    })?;
    let address = match target {
        Some(IpAddr::V4(ip)) => u128::from(u32::from(ip)) << 96,
        Some(IpAddr::V6(ip)) => u128::from(ip),
        None => 0,
    };
    let mut table = Table::default();
    let mut valid = false;
    for cols in lines {
        let name = *cols.get(col)?;
        if name.len() > 16
            || !name.as_bytes()[0].is_ascii_alphabetic()
            || !name.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            continue;
        }
        let Some((bits, prefix)) = network(cols[0], v6) else {
            continue;
        };
        valid = true;
        if prefix == 0 {
            table.defaults.push(name)
        }
        if (address ^ bits).leading_zeros() >= u32::from(prefix) && prefix >= table.prefix {
            if prefix > table.prefix {
                table.best.clear();
                table.prefix = prefix;
            }
            table.best.insert(name);
        }
    }
    valid.then_some(table)
}

pub(super) fn observe(ipv4: Reading, ipv6: Option<Reading>, target: Option<IpAddr>) -> Json {
    let text = match ipv4 {
        Ok(text) => text,
        Err(e) => return blank_routes("unavailable", e),
    };
    let Some(v4) = parse(&text, false, target) else {
        return blank_routes("unknown", "invalid_route_output");
    };
    let mut v6_status = "not_applicable";
    let family = match &ipv6 {
        None => Ok(&v4.best),
        Some(Err(e)) => {
            v6_status = "unavailable";
            Err(("unavailable", *e))
        }
        Some(Ok(text)) => {
            let v6 = parse(text, true, target);
            v6_status = if v6.is_some() { "observed" } else { "unknown" };
            return finish(
                v4.defaults,
                v6.as_ref()
                    .map(|t| &t.best)
                    .ok_or(("unknown", "invalid_route_output")),
                true,
                v6_status,
            );
        }
    };
    finish(v4.defaults, family, target.is_some(), v6_status)
}

fn finish(
    defaults: Vec<&str>,
    best: Result<&BTreeSet<&str>, (&str, &str)>,
    configured: bool,
    ipv6: &str,
) -> Json {
    let (mut status, mut reason, tailnet, interface) = match best {
        _ if !configured => ("observed", None, "not_configured", None),
        Err((s, e)) => (s, Some(e), s, None),
        Ok(set) if set.len() == 1 => ("observed", None, "observed", set.first().copied()),
        Ok(set) => (
            "unknown",
            Some(if set.is_empty() {
                "no_route"
            } else {
                "ambiguous_route"
            }),
            "unknown",
            None,
        ),
    };
    let mut count = defaults.len();
    let names = if count > 32 {
        status = "unknown";
        reason = Some("too_many_defaults");
        count = 0;
        Array(vec![])
    } else {
        strings(defaults.into_iter().collect::<BTreeSet<_>>())
    };
    Json::object([
        ("status", string(status)),
        ("reason", optional(reason)),
        ("default_interfaces", names),
        ("default_route_count", Int(count as i64)),
        ("tailnet_interface", optional(interface)),
        ("tailnet_route_status", string(tailnet)),
        ("interface_discovery", string("dynamic")),
        ("ipv6_default_status", string(ipv6)),
    ])
}
