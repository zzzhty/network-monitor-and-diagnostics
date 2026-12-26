//! Joint Wi-Fi route and resolver readback for a pinned native snapshot.

use super::{resolver_domain, resolver_readback, resolvers_from_json, verify_tailscale, Host};
use crate::jsonutil::{object_get, Json};
use crate::macos::{
    allow::service_name_ok,
    boot,
    dns::{self, Resolver},
    preflight_snapshot::read,
    prepare,
};
use std::collections::BTreeSet;
use std::net::Ipv4Addr;

const SETUP: &str = "/usr/sbin/networksetup";
const IP: &str = "/usr/sbin/ipconfig";

pub(in crate::macos) fn device_name(name: &str) -> bool {
    name.strip_prefix("en")
        .is_some_and(|n| !n.is_empty() && n.len() <= 8 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn wifi_service<'a>(order: &'a str, device: &str) -> Option<&'a str> {
    let port = format!("(Hardware Port: Wi-Fi, Device: {device})");
    let mut previous = "";
    let mut found = None;
    for line in order.lines() {
        if line.trim() == port {
            let (number, name) = previous.strip_prefix('(')?.split_once(") ")?;
            if found.is_some() || number.parse::<u32>().ok()? == 0 || !service_name_ok(name) {
                return None;
            }
            found = Some(name);
        }
        previous = line;
    }
    found
}

// Native pins identify a scoped resolver by index. A single resolver can
// list several automatic DNS servers, none of which need to be the router.
fn wifi_resolver(rows: &[Resolver], index: u32) -> Option<&Resolver> {
    let mut candidates = rows
        .iter()
        .filter(|r| r.scope == "scoped" && r.domain.is_none() && r.if_index == Some(index));
    let row = candidates.next()?;
    candidates.next().is_none().then_some(row)
}

fn verified_resolver(
    old: &[Resolver],
    current: &[Resolver],
    device: &str,
    to: &str,
) -> Option<u32> {
    let mut candidates = current.iter().filter(|r| {
        r.interface.as_deref() == Some(device) && r.scope == "scoped" && r.domain.is_none()
    });
    let now = candidates.next()?;
    let index = now.if_index.filter(|n| *n > 0)?;
    let previous = wifi_resolver(old, index)?;
    if previous.nameservers.is_empty()
        || !previous.nameservers.iter().all(|server| {
            dns::resolver_ip(server).is_some_and(|ip| {
                !dns::in_fake_ip(ip)
                    && !ip.is_unspecified()
                    && !ip.is_loopback()
                    && !ip.is_multicast()
            })
        })
        || now.nameservers != [to]
        || resolver_domain(previous) == resolver_domain(now)
        || candidates.next().is_some()
        || wifi_resolver(current, index).is_none()
    {
        return None;
    }
    // Preserve multiplicity and interface attribution for every other resolver.
    let others = |rows: &[Resolver]| {
        let mut mapping = rows
            .iter()
            .filter(|r| {
                !r.nameservers.is_empty()
                    && !(r.scope == "scoped" && r.domain.is_none() && r.if_index == Some(index))
            })
            .map(|r| (r.if_index, resolver_domain(r)))
            .collect::<Vec<_>>();
        mapping.sort();
        mapping
    };
    (others(old) == others(current)).then_some(index)
}

type Defaults<'a> = BTreeSet<(&'a str, &'a str)>;

pub(super) fn verified(
    snapshot: &Json,
    host: &mut dyn Host,
    ts: &str,
    tunnel: &str,
    old: &Defaults,
    live: &Defaults,
) -> bool {
    let mut missing = old.difference(live);
    let mut added = live.difference(old);
    let (Some(&(from, device)), Some(&(to, new_device))) = (missing.next(), added.next()) else {
        return false;
    };
    if missing.next().is_some()
        || added.next().is_some()
        || device != new_device
        || !device_name(device)
        || live.iter().filter(|(_, i)| *i == device).count() != 1
        || live.iter().filter(|(_, i)| *i == tunnel).count() != 1
        || ![from, to]
            .iter()
            .all(|g| g.parse::<Ipv4Addr>().is_ok_and(|ip| ip.is_private()))
    {
        return false;
    }
    let Some(dns) = object_get(snapshot, "dns") else {
        return false;
    };
    let Some(rows) = object_get(dns, "resolvers").and_then(Json::as_array) else {
        return false;
    };
    // The compatibility reader also accepts snapshots with no domain field.
    // Missing evidence must not be confused with a recorded default resolver.
    if rows.iter().any(|row| {
        !matches!(
            object_get(row, "domain"),
            Some(Json::Null | Json::String(_))
        )
    }) {
        return false;
    }
    let original = resolvers_from_json(rows);
    let Some(prefs) = object_get(snapshot, "tailscale").and_then(|ts| object_get(ts, "prefs"))
    else {
        return false;
    };
    // Reject a slow/incoherent read rather than combining separate leases.
    let deadline = host.now() + 5.0;
    let sample = |host: &mut dyn Host| -> Option<(String, u32)> {
        if host.now() >= deadline {
            return None;
        }
        let order = read(
            host,
            &[SETUP, "-listnetworkserviceorder"],
            "wifi_unavailable",
        )
        .ok()?;
        let service = wifi_service(&order, device)?;
        let mut saved = object_get(dns, "services")?
            .as_array()?
            .iter()
            .filter(|row| object_get(row, "service").and_then(Json::as_str) == Some(service));
        if !object_get(saved.next()?, "dnsservers")?
            .as_array()?
            .is_empty()
            || saved.next().is_some()
            || read(
                host,
                &[SETUP, "-getdnsservers", service],
                "wifi_dns_unavailable",
            )
            .ok()?
            .trim()
                != format!("There aren't any DNS Servers set on {service}.")
        {
            return None;
        }
        for option in ["router", "domain_name_server"] {
            if read(host, &[IP, "getoption", device, option], "dhcp_unavailable")
                .ok()?
                .trim()
                != to
            {
                return None;
            }
        }
        let current = resolver_readback(host)?;
        let index = verified_resolver(&original, &current.resolvers, device, to)?;
        let table = prepare::route_table(host).ok()?;
        let routes = prepare::usable_routes(&table).ok()?;
        if routes.duplicate_defaults
            || routes.defaults != *live
            || routes.tailnet_interface != Some(tunnel)
        {
            return None;
        }
        Some((service.to_owned(), index))
    };
    let Some(first) = sample(host) else {
        return false;
    };
    host.sleep(1.0);
    sample(host) == Some(first)
        && boot::backend_ready(host, ts).is_ok()
        && verify_tailscale(ts, prefs, host)
        && host.now() <= deadline
}

#[cfg(test)]
mod tests {
    use crate::jsonutil::dumps;
    use crate::macos::write_fixture;
    use crate::macos::{dns, preflight_snapshot, rollback::*, routes, trust::TakeoverError};
    use std::path::Path;

    const AUTO: &str = "There aren't any DNS Servers set on Office Wireless.";
    const TS: &str = "/Library/Application Support/nmd/tailscale";
    const PIN: &str = "pre-start-20261226T000000Z.json";
    const ROUTES: &str = "Destination Gateway Flags Netif\ndefault link#9 UCSg utun4\ndefault 192.168.1.1 UGScIg en3\n100.64/10 link#9 UCS utun4\n";
    const DNS: &str = "DNS configuration
resolver #1
 nameserver[0] : 100.100.100.100
resolver #2
 domain : example.test
 nameserver[0] : 100.100.100.100
DNS configuration (for scoped queries)
resolver #1
 nameserver[0] : 192.168.1.1
 if_index : 7 (en3)
resolver #2
 nameserver[0] : 100.100.100.100
 if_index : 9 (utun4)";
    const PREFS: &str = r#"{"ExitNodeID":"exit","ExitNodeIP":"100.64.0.8","CorpDNS":true,"ExitNodeAllowLANAccess":true,"RouteAll":true,"WantRunning":true}"#;

    struct Network {
        routes: String,
        dns: String,
        prefs: &'static str,
        order: &'static str,
        router: &'static str,
        nameserver: &'static str,
        next_router: Option<&'static str>,
        service_dns: &'static str,
        proxy: &'static str,
        clock: f64,
        writes: Vec<Vec<String>>,
    }

    impl Host for Network {
        fn run(&mut self, args: &[String]) -> Result<(i32, String), TakeoverError> {
            let words = args.iter().map(String::as_str).collect::<Vec<_>>();
            let text = match words.as_slice() {
                [TS, "debug", "prefs"] => self.prefs,
                [TS, "status", "--json"] => r#"{"BackendState":"Running","Self":{"Online":true}}"#,
                ["/usr/sbin/netstat", "-rn", "-f", "inet"] => &self.routes,
                ["/usr/sbin/scutil", "--dns"] => &self.dns,
                ["/usr/sbin/scutil", "--proxy"] => self.proxy,
                ["/usr/sbin/networksetup", "-listallnetworkservices"] => {
                    "An asterisk (*) denotes a disabled service.\nOffice Wireless\n"
                }
                ["/usr/sbin/networksetup", "-getdnsservers", "Office Wireless"] => self.service_dns,
                ["/usr/sbin/networksetup", "-listnetworkserviceorder"] => self.order,
                ["/usr/sbin/ipconfig", "getoption", "en3", "router"] => {
                    let value = self.router;
                    if let Some(next) = self.next_router.take() {
                        self.router = next;
                    }
                    value
                }
                ["/usr/sbin/ipconfig", "getoption", "en3", "domain_name_server"] => self.nameserver,
                _ => panic!("unexpected read: {args:?}"),
            };
            Ok((0, text.into()))
        }
        fn mutate(&mut self, args: &[String]) -> Result<(), TakeoverError> {
            self.writes.push(args.to_vec());
            Ok(())
        }
        fn now(&self) -> f64 {
            self.clock
        }
        fn sleep(&mut self, seconds: f64) {
            self.clock += seconds;
        }
    }

    fn moved(state: &Path, service_dns: &'static str) -> Network {
        moved_from(state, service_dns, DNS)
    }

    fn moved_from(state: &Path, service_dns: &'static str, old_dns: &str) -> Network {
        let mut network = Network {
            routes: ROUTES.replace("192.168.1.1", "192.168.2.1"),
            dns: DNS.replace("192.168.1.1", "192.168.2.1"),
            prefs: PREFS,
            order: "(1) Office Wireless\n(Hardware Port: Wi-Fi, Device: en3)\n",
            router: "192.168.2.1",
            nameserver: "192.168.2.1",
            next_router: None,
            service_dns,
            proxy: "<dictionary> {\n HTTPEnable : 0\n}",
            clock: 0.,
            writes: Vec::new(),
        };
        let snapshot = preflight_snapshot::collect(
            &mut network,
            TS,
            routes::parse_ipv4_routes(ROUTES).unwrap(),
            dns::parse_scutil_dns(0, old_dns),
        )
        .unwrap();
        write_fixture(state.join(PIN), dumps(&snapshot, None).unwrap()).unwrap();
        write_fixture(
            state.join("rollback-pin.json"),
            format!(r#"{{"schema_version":1,"snapshot":"{PIN}"}}"#),
        )
        .unwrap();
        network
    }

    #[test]
    fn wifi_dhcp_change_restores_on_the_same_pin_without_rewriting_network_settings() {
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().canonicalize().unwrap();
        let mut host = moved(&state, AUTO);
        let report = rollback_snapshot(&state, &mut host, TS, Some(PIN), true).unwrap();
        assert_eq!(report.result, "rollback_restored", "{:?}", report.failures);
        assert!(report
            .steps
            .iter()
            .any(|s| s == "wifi_dhcp_change_verified"));
        assert_eq!(
            rollback(&state, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        assert_eq!(
            host.writes,
            [
                crate::macos::allow::FLUSH_CACHE,
                crate::macos::allow::RELOAD_MDNS
            ]
        );
    }

    #[test]
    fn previous_automatic_wifi_dns_can_have_multiple_servers_distinct_from_the_router() {
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().canonicalize().unwrap();
        let previous = DNS.replace("192.168.1.1", "192.0.2.53\n nameserver[1] : 192.0.2.54");
        let mut host = moved_from(&state, AUTO, &previous);
        let report = rollback_snapshot(&state, &mut host, TS, Some(PIN), true).unwrap();
        assert_eq!(report.result, "rollback_restored", "{:?}", report.failures);
        assert!(report
            .steps
            .iter()
            .any(|s| s == "wifi_dhcp_change_verified"));
    }

    #[test]
    fn previous_wifi_dns_requires_a_valid_scoped_baseline() {
        for old in [
            DNS.replace("192.168.1.1", "198.18.0.2"),
            DNS.replace("192.168.1.1", "invalid"),
            DNS.replace(" nameserver[0] : 192.168.1.1", ""),
            DNS.replace(" if_index : 7 (en3)", ""),
            DNS.replace(
                " if_index : 7 (en3)",
                " domain : private.test\n if_index : 7 (en3)",
            ),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let state = temp.path().canonicalize().unwrap();
            let mut host = moved_from(&state, AUTO, &old);
            assert_eq!(
                rollback(&state, &mut host, TS).unwrap().result,
                "rollback_incomplete"
            );
            assert!(host.writes.is_empty());
        }
    }

    #[test]
    fn a_static_dns_service_cannot_qualify_for_dhcp_recovery() {
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().canonicalize().unwrap();
        let mut host = moved(&state, "192.168.1.1");
        let report = rollback(&state, &mut host, TS).unwrap();
        assert_eq!(report.result, "rollback_incomplete");
        assert!(host.writes.is_empty());
    }

    #[test]
    fn other_changes_or_uncertain_dhcp_keep_rollback_pending() {
        type Scenario = (&'static str, fn(&mut Network));
        let cases: &[Scenario] = &[
            ("wrong router", |h| h.router = "192.168.3.1"),
            ("missing DNS option", |h| h.nameserver = ""),
            ("changing lease", |h| h.next_router = Some("192.168.3.1")),
            ("wrong device", |h| {
                h.order = "(1) Office Wireless\n(Hardware Port: Wi-Fi, Device: en4)"
            }),
            ("duplicate device", |h| {
                h.order = "(1) Office Wireless\n(Hardware Port: Wi-Fi, Device: en3)\n(2) Another\n(Hardware Port: Wi-Fi, Device: en3)"
            }),
            ("DNS service unreadable", |h| h.service_dns = ""),
            ("other domain", |h| {
                h.dns = h.dns.replace("example.test", "elsewhere.test")
            }),
            ("wrong index", |h| {
                h.dns = h.dns.replace("7 (en3)", "8 (en3)")
            }),
            ("wrong resolver device", |h| {
                h.dns = h.dns.replace("(en3)", "(en4)")
            }),
            ("extra default", |h| {
                h.routes.push_str("default 192.168.4.1 UGScIg en4\n")
            }),
            ("duplicate default", |h| {
                h.routes.push_str("default 192.168.2.1 UGScIg en3\n")
            }),
            ("changed tailnet", |h| {
                h.routes = h.routes.replace("utun4", "utun9")
            }),
            ("ethernet", |h| {
                h.order = "(1) Office Wireless\n(Hardware Port: Ethernet, Device: en3)"
            }),
            ("DNS only", |h| h.routes = ROUTES.into()),
            ("gateway only", |h| h.dns = DNS.into()),
            ("proxy", |h| h.proxy = "<dictionary> {\n HTTPEnable : 1\n}"),
            (
                "changed preferences",
                |h| h.prefs = r#"{"ExitNodeID":"exit","CorpDNS":true,"ExitNodeAllowLANAccess":true,"RouteAll":false,"WantRunning":true}"#,
            ),
        ];
        for (case, change) in cases {
            let temp = tempfile::tempdir().unwrap();
            let state = temp.path().canonicalize().unwrap();
            let mut host = moved(&state, AUTO);
            change(&mut host);
            let report = rollback(&state, &mut host, TS).unwrap();
            assert_eq!(
                report.result, "rollback_incomplete",
                "{case}: {:?}",
                report.steps
            );
            assert!(!report.failures.is_empty(), "{case}");
            assert!(host.writes.is_empty(), "{case}");
        }
    }
}
