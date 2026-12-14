//! A Tailscale exit advertisement is only a candidate. It does not
//! advertise a SOCKS port and saving it never selects an exit node.
use super::{prepare, settings};
use crate::jsonutil::{
    object_get as get, parse_json, Json,
    Json::{Bool, Int, Null},
};
use crate::localobs::readonly::{address_class, tailscale_status};
use std::net::IpAddr;
use std::path::Path;

fn text(value: &str) -> Json {
    Json::String(value.into())
}
fn label(s: &str) -> bool {
    (1..=63).contains(&s.len())
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
fn name(value: Option<&Json>) -> Option<&str> {
    let raw = value?.as_str()?.trim();
    let s = raw.strip_suffix('.').unwrap_or(raw);
    (s.len() <= 253 && s.split('.').all(label)).then_some(s)
}
fn catalog(raw: Result<String, &'static str>) -> (&'static str, Json, Vec<Json>, i64) {
    let unavailable = |reason: &str| ("unavailable", text(reason), Vec::new(), 0);
    let raw = match raw {
        Ok(raw) if !raw.is_empty() => raw,
        Ok(_) => return unavailable("command_failed"),
        Err(e) => return unavailable(e),
    };
    let Ok(doc) = parse_json(&raw, false) else {
        return unavailable("invalid_json");
    };
    let Some(peers) = get(&doc, "Peer").and_then(Json::as_object) else {
        return unavailable("invalid_status");
    };
    let mut nodes = vec![];
    let mut skipped = 0;
    for (_, peer) in peers {
        if get(peer, "ExitNodeOption") != Some(&Bool(true)) {
            continue;
        }
        let ip = get(peer, "TailscaleIPs")
            .and_then(Json::as_array)
            .unwrap_or_default()
            .iter()
            .filter_map(|v| v.as_str()?.trim().parse::<IpAddr>().ok())
            .filter(|ip| address_class(*ip) != "other")
            .min_by_key(IpAddr::is_ipv6);
        let Some(ip) = ip else {
            skipped += 1;
            continue;
        };
        let server = ip.to_string();
        let hostname = name(get(peer, "HostName"));
        let dns = name(get(peer, "DNSName"));
        let magic = dns.and_then(|s| s.split('.').next());
        let online = get(peer, "Online") == Some(&Bool(true));
        let key = hostname
            .or(magic)
            .or(dns)
            .unwrap_or(&server)
            .to_ascii_lowercase();
        let node = Json::object([
            ("server", text(&server)),
            ("hostname", hostname.map_or(Null, text)),
            ("dns_name", dns.map_or(Null, text)),
            ("magic_dns", magic.map_or(Null, text)),
            ("online", Bool(online)),
            (
                "tailscale_exit_active",
                Bool(get(peer, "ExitNode") == Some(&Bool(true))),
            ),
            ("socks_port", Null),
        ]);
        nodes.push(((!online, key, server), node));
    }
    nodes.sort_by(|a, b| a.0.cmp(&b.0));
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<_> = nodes
        .into_iter()
        .filter_map(|((_, _, ip), node)| seen.insert(ip).then_some(node))
        .collect();
    skipped += out.len().saturating_sub(256) as i64;
    if skipped > 10000 {
        return unavailable("invalid_status");
    }
    out.truncate(256);
    if out.is_empty() {
        return (
            "empty",
            text(if skipped == 0 {
                "no_advertised_exits"
            } else {
                "no_usable_tailnet_address"
            }),
            out,
            skipped,
        );
    }
    ("ok", Null, out, skipped)
}

pub(crate) fn listing(path: &Path) -> Json {
    let (availability, reason, nodes, skipped) = catalog(tailscale_status());
    let config = settings::load(path).and_then(|doc| {
        let takeover = prepare::takeover_config(&doc)?;
        let inputs = prepare::inputs(get(takeover, "inputs").ok_or("invalid_inputs")?)?;
        Ok(inputs.normalized())
    });
    let (configured, error) = match config {
        Ok(value) => (value, Null),
        Err(e) => (Null, text(e)),
    };
    Json::object([
        ("schema_version", Int(1)),
        ("availability", text(availability)),
        ("reason", reason),
        ("nodes", Json::Array(nodes)),
        ("skipped", Int(skipped)),
        ("configured", configured),
        ("config_error", error),
    ])
}

pub(crate) fn save(path: &Path, body: &Json) -> Result<Json, &'static str> {
    let doc = settings::load(path)?;
    let takeover = prepare::takeover_config(&doc)?;
    let previous = prepare::inputs(get(takeover, "inputs").ok_or("invalid_inputs")?)?;
    let mut updated = body.clone();
    let Json::Object(pairs) = &mut updated else {
        return Err("invalid_body");
    };
    if !pairs.iter().any(|(key, _)| key == "proxy_name") {
        pairs.push(("proxy_name".into(), text(previous.name)))
    }
    let input = prepare::inputs(&updated)?;
    if input.server == prepare::PLACEHOLDER {
        return Err("placeholder_inputs");
    }
    if let Some(custom) = get(takeover, "profile").filter(|v| **v != Null) {
        super::profile::for_settings(custom, input.name).map_err(|_| "invalid_profile")?;
    }
    let inputs = input.normalized();
    settings::replace(path, &doc, "inputs", inputs.clone())?;
    Ok(Json::object([
        ("result", text("exit_saved")),
        ("on_boot", get(takeover, "on_boot").cloned().unwrap_or(Null)),
        ("takeover_started", Bool(false)),
        ("inputs", inputs),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exits_use_only_advertisements_and_prefer_online_ipv4_without_inventing_a_port() {
        let (availability,_,nodes,skipped)=catalog(Ok(r#"{"Peer":{
            "a":{"ExitNodeOption":true,"TailscaleIPs":["100.69.1.1"],"HostName":"old"},
            "b":{"ExitNodeOption":true,"Online":true,"TailscaleIPs":["fd7a:115c:a1e0::5","100.69.1.1"],"HostName":"new","Key":"secret"},
            "c":{"ExitNodeOption":true,"TailscaleIPs":["203.0.113.1"]},
            "d":{"TailscaleIPs":["100.69.1.2"]}}}"#.into()));
        assert_eq!((availability, nodes.len(), skipped), ("ok", 1, 1));
        assert_eq!(get(&nodes[0], "hostname"), Some(&text("new")));
        assert_eq!(get(&nodes[0], "socks_port"), Some(&Null));
        assert!(!crate::jsonutil::dumps(&nodes[0], None)
            .unwrap()
            .contains("secret"));
    }
}
