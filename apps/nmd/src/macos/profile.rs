//! Native runtime profile subset. Accept the Python profile's routing
//! customization without silently accepting changes to its safety envelope.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use crate::jsonutil::{object_get, parse_json, sort_keys, upsert, Json};

const BUILTIN: &str = include_str!("../../../../examples/macos-mihomo-coexist.experiment.json");
const PROTECTED: &[&str] = &[
    "chatgpt.com",
    "openai.com",
    "oaistatic.com",
    "oaiusercontent.com",
];
const TAILNET_DIRECT: &str = "Tailscale-Direct";

pub(super) struct Profile {
    pub group: String,
    pub rules: Vec<Json>,
}

fn normalized_envelope(mut profile: Json) -> Option<Json> {
    let Json::Object(pairs) = &mut profile else {
        return None;
    };
    let (_, egress) = pairs.iter_mut().find(|(key, _)| key == "egress")?;
    let Json::Object(egress) = egress else {
        return None;
    };
    upsert(egress, "group", Json::Null);
    upsert(egress, "server", Json::Null);
    upsert(pairs, "rules", Json::Null);
    Some(sort_keys(&profile))
}

fn group_ok(group: &str, proxy: &str) -> bool {
    !group.is_empty()
        && group.len() <= 32
        && group.as_bytes()[0].is_ascii_alphanumeric()
        && group
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        && !["DIRECT", "REJECT", TAILNET_DIRECT, proxy]
            .iter()
            .any(|name| name.eq_ignore_ascii_case(group))
}

fn documentation_ip(server: &str) -> bool {
    server.parse::<Ipv4Addr>().is_ok_and(|ip| {
        let octets = ip.octets();
        matches!(octets[..3], [192, 0, 2] | [198, 51, 100] | [203, 0, 113])
    })
}

fn contains_static_utun(value: &str) -> bool {
    value
        .as_bytes()
        .windows(5)
        .any(|sequence| sequence.starts_with(b"utun") && sequence[4].is_ascii_digit())
}

pub(super) fn load(profile: &Json, proxy: &str) -> Result<Profile, &'static str> {
    let builtin = parse_json(BUILTIN, true).map_err(|_| "invalid_builtin_profile")?;
    validate(profile, proxy, builtin)
}

pub(super) fn disabled(profile: &Json) -> bool {
    object_get(profile, "dns_mode")
        .and_then(|v| object_get(v, "selected"))
        .and_then(Json::as_str)
        == Some("disabled")
}

/// User tools may edit a legacy disabled-DNS profile. Never use this
/// relaxation for native resident readiness, rendering or takeover.
pub(super) fn for_settings(profile: &Json, proxy: &str) -> Result<Profile, &'static str> {
    if !disabled(profile) {
        return load(profile, proxy);
    }
    let mut expected = parse_json(BUILTIN, true).map_err(|_| "invalid_builtin_profile")?;
    let Json::Object(fields) = &mut expected else {
        return Err("invalid_builtin_profile");
    };
    let Some((_, Json::Object(dns))) = fields.iter_mut().find(|(key, _)| key == "dns_mode") else {
        return Err("invalid_builtin_profile");
    };
    upsert(dns, "selected", Json::String("disabled".into()));
    upsert(dns, "system_dns", Json::Null);
    validate(profile, proxy, expected)
}

fn validate(profile: &Json, proxy: &str, builtin: Json) -> Result<Profile, &'static str> {
    let actual = if profile == &Json::Null {
        &builtin
    } else {
        profile
    };
    let egress = object_get(actual, "egress").ok_or("invalid_profile")?;
    let group = object_get(egress, "group")
        .and_then(Json::as_str)
        .filter(|group| group_ok(group, proxy))
        .ok_or("invalid_exit_group")?;
    if !object_get(egress, "server")
        .and_then(Json::as_str)
        .is_some_and(documentation_ip)
    {
        return Err("invalid_profile_placeholder");
    }
    if normalized_envelope(actual.clone()).ok_or("invalid_profile")?
        != normalized_envelope(builtin.clone()).ok_or("invalid_builtin_profile")?
    {
        // In particular, dns_mode=disabled cannot satisfy the native
        // takeover readiness probe. Never silently convert it to native.
        return Err("native_profile_safety_envelope_unsupported");
    }
    let raw = object_get(actual, "rules")
        .and_then(Json::as_array)
        .ok_or("invalid_profile_rules")?;
    let match_rule = format!("MATCH,{group}");
    let mut protected = BTreeSet::new();
    let mut domestic_ip = false;
    let mut domestic_site = false;
    let mut inserted = false;
    let mut rules = vec![
        Json::String("DOMAIN-SUFFIX,tailscale.com,DIRECT".into()),
        Json::String("DOMAIN-SUFFIX,tailscale.io,DIRECT".into()),
        Json::String(format!("IP-CIDR,100.64.0.0/10,{TAILNET_DIRECT},no-resolve")),
        Json::String(format!(
            "IP-CIDR6,fd7a:115c:a1e0::/48,{TAILNET_DIRECT},no-resolve"
        )),
    ];
    for (idx, rule) in raw.iter().enumerate() {
        let item = rule
            .as_str()
            .filter(|rule| {
                *rule == rule.trim()
                    && !rule.contains(char::is_control)
                    && !contains_static_utun(rule)
            })
            .ok_or("invalid_profile_rules")?;
        let parts = item.split(',').collect::<Vec<_>>();
        if parts.len() < 2
            || parts
                .iter()
                .any(|part| part.is_empty() || part.trim() != *part)
        {
            return Err("invalid_profile_rules");
        }
        let kind = parts[0];
        if kind == "MATCH" && (idx + 1 != raw.len() || item != match_rule) {
            return Err("invalid_profile_match");
        }
        if kind == "DOMAIN-SUFFIX" && PROTECTED.contains(&parts[1]) {
            if inserted || parts.len() != 3 || parts[2] != group || !protected.insert(parts[1]) {
                return Err("invalid_protected_domain_order");
            }
            continue;
        }
        if kind == "GEOIP" || kind == "GEOSITE" {
            if parts.get(2) != Some(&"DIRECT") {
                return Err("invalid_profile_geo_route");
            }
            domestic_ip |= kind == "GEOIP" && parts[1] == "CN";
            domestic_site |= kind == "GEOSITE" && parts[1] == "cn";
            if !inserted && (domestic_ip || domestic_site) {
                if protected.len() != PROTECTED.len() {
                    return Err("invalid_protected_domain_order");
                }
                rules.extend(
                    PROTECTED
                        .iter()
                        .map(|domain| Json::String(format!("DOMAIN-SUFFIX,{domain},{group}"))),
                );
                inserted = true;
            }
        }
        if matches!(kind, "IP-CIDR" | "IP-CIDR6") {
            if parts.get(2) == Some(&group) {
                return Err("invalid_profile_ip_route");
            }
            if matches!(parts[1], "100.64.0.0/10" | "fd7a:115c:a1e0::/48") {
                return Err("duplicate_tailnet_rule");
            }
        }
        rules.push(rule.clone());
    }
    if raw.last().and_then(Json::as_str) != Some(&match_rule) {
        return Err("invalid_profile_match");
    }
    if !domestic_ip || !domestic_site {
        return Err("invalid_profile_geo_route");
    }
    Ok(Profile {
        group: group.into(),
        rules,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn custom_rule_set() -> Json {
        let json = BUILTIN
            .replace("NMD-EXIT", "My-VPS")
            .replace("203.0.113.20", "192.0.2.20")
            .replace(
                r#""GEOSITE,cn,DIRECT","#,
                r#""DOMAIN-SUFFIX,intranet.example,DIRECT","GEOSITE,cn,DIRECT","#,
            );
        parse_json(&json, true).unwrap()
    }

    #[test]
    fn custom_rules_keep_order_and_protected_dns_and_tailnet_invariants() {
        let checked = load(&custom_rule_set(), "VPS").unwrap();
        assert_eq!(checked.group, "My-VPS");
        let rules: Vec<_> = checked
            .rules
            .iter()
            .map(|row| row.as_str().unwrap())
            .collect();
        assert_eq!(
            &rules[2..5],
            &[
                "IP-CIDR,100.64.0.0/10,Tailscale-Direct,no-resolve",
                "IP-CIDR6,fd7a:115c:a1e0::/48,Tailscale-Direct,no-resolve",
                "DOMAIN-SUFFIX,intranet.example,DIRECT",
            ]
        );
        assert_eq!(rules[5], "DOMAIN-SUFFIX,chatgpt.com,My-VPS");
        assert_eq!(rules.last(), Some(&"MATCH,My-VPS"));
    }

    #[test]
    fn malformed_or_widened_profiles_fail_without_silent_fallback() {
        for (bad, error) in [
            (
                BUILTIN.replace("openai.com,NMD-EXIT", "openai.com,DIRECT"),
                "invalid_protected_domain_order",
            ),
            (
                BUILTIN.replace("GEOIP,CN,DIRECT", "GEOIP,CN,NMD-EXIT"),
                "invalid_profile_geo_route",
            ),
            (
                BUILTIN.replace("MATCH,NMD-EXIT", "MATCH,DIRECT"),
                "invalid_profile_match",
            ),
            (
                BUILTIN.replace("203.0.113.20", "8.8.8.8"),
                "invalid_profile_placeholder",
            ),
            (
                BUILTIN.replace("selected\": \"native", "selected\": \"disabled"),
                "native_profile_safety_envelope_unsupported",
            ),
            (
                BUILTIN.replace("10.0.0.0/8,DIRECT", "100.64.0.0/10,DIRECT"),
                "duplicate_tailnet_rule",
            ),
            (
                BUILTIN.replace("10.0.0.0/8,DIRECT", "10.0.0.0/8,NMD-EXIT"),
                "invalid_profile_ip_route",
            ),
            (
                BUILTIN.replace("MATCH,NMD-EXIT", "MATCH,NMD-EXIT,utun9"),
                "invalid_profile_rules",
            ),
        ] {
            assert_ne!(bad, BUILTIN);
            assert_eq!(
                load(&parse_json(&bad, true).unwrap(), "VPS").err(),
                Some(error)
            );
        }
        assert_eq!(
            load(&custom_rule_set(), "my-vps").err(),
            Some("invalid_exit_group")
        );
    }
}
