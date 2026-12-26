//! Read the interface column from Darwin netstat, not from a gateway or a
//! fixed utun number. Shared by rollback readback and takeover preflight.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Ipv4Routes<'a> {
    pub defaults: BTreeSet<(&'a str, &'a str)>,
    pub duplicate_defaults: bool,
    pub tailnet_interface: Option<&'a str>,
}

fn interface_ok(name: &str) -> bool {
    let split = name.find(|c: char| c.is_ascii_digit());
    split.is_some_and(|n| {
        n > 0
            && name.len() <= 32
            && name[..n].bytes().all(|c| c.is_ascii_alphabetic())
            && name[n..].bytes().all(|c| c.is_ascii_digit())
    })
}

fn tailnet_prefix(destination: &str) -> Option<u8> {
    let mut fields = destination.split('/');
    let mut address = [0u8; 4];
    let mut size = 0;
    for part in fields.next()?.split('.') {
        *address.get_mut(size)? = part.parse().ok()?;
        size += 1;
    }
    let prefix = match fields.next() {
        Some(mask) => mask.parse::<u8>().ok()?,
        None if size == 4 => 32,
        _ => return None,
    };
    let [first, second, _, _] = address;
    if fields.next().is_some()
        || !(10..=32).contains(&prefix)
        || first != 100
        || !(64..=127).contains(&second)
    {
        return None;
    }
    let bits = u32::from(Ipv4Addr::from(address));
    if bits & (u32::MAX.checked_shr(u32::from(prefix)).unwrap_or(0)) != 0 {
        return None;
    }
    Some(prefix)
}

pub(super) fn parse_ipv4_routes(text: &str) -> Option<Ipv4Routes<'_>> {
    let mut lines = text
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>());
    let interface_col = loop {
        let fields = lines.next()?;
        if fields.starts_with(&["Destination", "Gateway", "Flags"]) {
            break fields.iter().position(|field| *field == "Netif")?;
        }
    };
    let mut defaults = BTreeSet::new();
    let mut duplicate_defaults = false;
    let mut aggregate = BTreeSet::new();
    let mut specific = BTreeSet::new();
    for fields in lines {
        if fields.is_empty() {
            continue;
        }
        let [destination, gateway, flags, ..] = fields[..] else {
            return None;
        };
        let iface = *fields.get(interface_col)?;
        if !interface_ok(iface) {
            return None;
        }
        // An unusable route is not evidence of recovery or tailnet ownership.
        if !flags.contains('U') || flags.contains('R') || flags.contains('B') {
            continue;
        }
        if matches!(destination, "default" | "0.0.0.0" | "0.0.0.0/0") {
            duplicate_defaults |= !defaults.insert((gateway, iface));
        }
        match tailnet_prefix(destination) {
            Some(10) => {
                aggregate.insert(iface);
            }
            Some(_) => {
                specific.insert(iface);
            }
            None => {}
        }
    }
    let candidates = if aggregate.is_empty() {
        specific
    } else {
        aggregate
    };
    let tailnet_interface = (candidates.len() == 1)
        .then(|| candidates.into_iter().next())
        .flatten();
    Some(Ipv4Routes {
        defaults,
        duplicate_defaults,
        tailnet_interface,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Routing tables\n\nInternet:\nDestination Gateway Flags Netif Expire\n";

    #[test]
    fn aggregate_beats_specific_but_ambiguity_and_broad_routes_do_not_choose() {
        let table = |rows: &str| format!("{HEADER}{rows}");
        let one = table("default 192.0.2.1 UGScg en0\n100/8 link#3 UCS utun2\n100.70.1.2 link#4 UH utun3\n100.64/10 link#5 UCS utun12\n");
        let parsed = parse_ipv4_routes(&one).unwrap();
        assert_eq!(parsed.tailnet_interface, Some("utun12"));
        assert_eq!(parsed.defaults, BTreeSet::from([("192.0.2.1", "en0")]));
        let many = one + "100.64/10 link#9 UCS utun24\n";
        assert_eq!(parse_ipv4_routes(&many).unwrap().tailnet_interface, None);
        let broad = table("100/8 link#3 UCS utun2\n");
        assert_eq!(parse_ipv4_routes(&broad).unwrap().tailnet_interface, None);
    }

    #[test]
    fn only_usable_default_counts_and_a_malformed_table_is_unknown() {
        assert!(parse_ipv4_routes("default 192.0.2.1 UGScg en0").is_none());
        assert!(parse_ipv4_routes(&format!("{HEADER}default broken\n")).is_none());
        let unusable = format!("{HEADER}default 192.0.2.1 UGRg en0\n");
        assert!(parse_ipv4_routes(&unusable).unwrap().defaults.is_empty());
    }
}
