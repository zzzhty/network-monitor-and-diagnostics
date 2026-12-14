//! Merge scutil and per-service readings conservatively. A saved address
//! does not enable a proxy. Never connect to a non-loopback proxy address.
use super::*;
use std::collections::HashMap;

pub(super) fn service_name(s: &str) -> bool {
    s.len() <= 64
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" ._/()-".contains(&b))
}
#[derive(Clone, Copy)]
struct Proxy {
    state: &'static str,
    endpoint: Option<SocketAddr>,
    other: bool,
}
impl Proxy {
    fn missing(state: &'static str) -> Self {
        Self {
            state,
            endpoint: None,
            other: false,
        }
    }
    fn parsed(enabled: bool, server: &str, port: &str) -> Self {
        let endpoint = server
            .parse::<IpAddr>()
            .ok()
            .filter(IpAddr::is_loopback)
            .and_then(|ip| {
                let p = port.parse::<u16>().ok()?;
                (!matches!(p, 0 | 22) && port.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| SocketAddr::new(ip, p))
            });
        Self {
            state: if enabled { "enabled" } else { "disabled" },
            endpoint,
            other: endpoint.is_none() && !matches!(server, "" | "(null)" | "none" | "None"),
        }
    }
}
struct Source {
    status: &'static str,
    reason: Option<&'static str>,
}
impl Source {
    fn new(status: &'static str, reason: &'static str) -> Self {
        Self {
            status,
            reason: (!reason.is_empty()).then_some(reason),
        }
    }
    fn json(&self) -> Json {
        Json::object([
            ("status", string(self.status)),
            ("reason", optional(self.reason)),
        ])
    }
}
fn scutil(raw: Reading) -> (Source, [Proxy; 3], Option<i64>) {
    let text = match raw {
        Ok(v) => v,
        Err(e) => {
            return (
                Source::new("unavailable", e),
                [Proxy::missing("unavailable"); 3],
                None,
            )
        }
    };
    let mut values = HashMap::new();
    let mut count = None;
    let mut bypass = false;
    let mut recognized = text.contains("<dictionary>");
    for line in text.lines().map(str::trim) {
        if line.contains("ExceptionsList") && line.contains("<array>") {
            count = Some(0);
            bypass = !line.ends_with('}');
            continue;
        }
        if bypass && line == "}" {
            bypass = false;
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if bypass {
            if key.parse::<usize>().is_ok() && value.split_whitespace().count() == 1 {
                *count.get_or_insert(0) += 1
            }
        } else if key.len() <= 41
            && key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ')
        {
            recognized = true;
            if value.split_whitespace().count() == 1 {
                values.insert(key, value);
            }
        }
    }
    if !recognized {
        return (
            Source::new("unknown", "invalid_proxy_output"),
            [Proxy::missing("unknown"); 3],
            None,
        );
    }
    let entries = ["HTTP", "HTTPS", "SOCKS"].map(|name| {
        let get = |key: &str| {
            values
                .get(format!("{name}{key}").as_str())
                .copied()
                .unwrap_or("")
        };
        match get("Enable") {
            flag @ ("0" | "1") => Proxy::parsed(flag == "1", get("Proxy"), get("Port")),
            _ => Proxy::missing("missing"),
        }
    });
    let source = match entries.iter().filter(|e| e.state == "missing").count() {
        0 => Source::new("observed", ""),
        3 => Source::new("missing_field", "missing_field"),
        _ => Source::new("partial", "missing_field"),
    };
    (source, entries, count)
}

fn parse_service(raw: Reading) -> Proxy {
    let Ok(text) = raw else {
        return Proxy::missing("unavailable");
    };
    let (mut enabled, mut server, mut port) = (None, "", "");
    for line in text.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "enabled" if value.eq_ignore_ascii_case("yes") => enabled = Some(true),
            "enabled" if value.eq_ignore_ascii_case("no") => enabled = Some(false),
            "server" => server = value,
            "port" => port = value,
            _ => {}
        }
    }
    enabled.map_or_else(
        || Proxy::missing("unknown"),
        |e| Proxy::parsed(e, server, port),
    )
}
#[derive(Default)]
struct Services {
    active: Vec<String>,
    inactive: i64,
    capped: bool,
    readings: [Vec<Proxy>; 3],
}
impl Services {
    fn query(&mut self, read: &mut impl FnMut(&[&str]) -> Reading) -> Source {
        let text = match read(&[SETUP, "-listallnetworkservices"]) {
            Ok(t) => t,
            Err(e) => return Source::new("unavailable", e),
        };
        let mut header = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with("An asterisk") {
                header = true;
                continue;
            }
            if let Some(name) = line.strip_prefix('*') {
                if service_name(name.trim()) {
                    self.inactive += 1
                }
            } else if service_name(line) {
                self.active.push(line.into())
            }
        }
        if self.active.is_empty() {
            return if !header && self.inactive == 0 {
                Source::new("unknown", "invalid_service_list")
            } else {
                Source::new("observed", "no_active_service")
            };
        }
        self.capped = self.active.len() > 8;
        if self.capped {
            self.active.sort_by_key(|s| s != "Wi-Fi");
            self.active.truncate(8);
        }
        for name in &self.active {
            for (i, (_, flag)) in PROTOCOLS.iter().enumerate() {
                self.readings[i].push(parse_service(read(&[SETUP, flag, name])));
            }
        }
        let has = |state: &str| self.readings.iter().flatten().any(|p| p.state == state);
        let failed = has("unavailable");
        let unknown = has("unknown");
        if (failed || unknown) && (has("enabled") || has("disabled")) {
            Source::new("partial", "partial_read")
        } else if self.capped {
            Source::new("partial", "service_cap")
        } else if failed {
            Source::new("unavailable", "command_failed")
        } else if unknown {
            Source::new("unknown", "missing_field")
        } else {
            Source::new("observed", "")
        }
    }
}

fn endpoint(addr: SocketAddr) -> Json {
    Json::String(format!("{}:{}", addr.ip(), addr.port()))
}
fn merge(
    name: &str,
    global: Proxy,
    services: &[Proxy],
    result: &mut Merged,
    host: &dyn Host,
) -> Json {
    let has = |state: &str| services.iter().any(|p| p.state == state);
    let label = match (has("enabled"), has("disabled")) {
        (true, true) => "mixed",
        (true, false) => "enabled",
        (false, true) => "disabled",
        _ if services.is_empty() => "not_read",
        _ if has("unknown") => "unknown",
        _ => "unavailable",
    };
    let enabled = has("enabled") || global.state == "enabled";
    let disabled = has("disabled") || global.state == "disabled";
    let state = if enabled {
        "enabled"
    } else if disabled {
        "disabled"
    } else {
        "unknown"
    };
    let mut sources = vec![];
    if matches!(label, "enabled" | "disabled" | "mixed") {
        sources.push("networksetup")
    }
    if matches!(global.state, "enabled" | "disabled") {
        sources.push("scutil")
    }
    let mut addresses = vec![];
    let mut other = false;
    for item in services
        .iter()
        .chain([&global])
        .filter(|p| p.state == state)
    {
        other |= item.other;
        if let Some(addr) = item.endpoint {
            if !addresses.contains(&addr) {
                addresses.push(addr)
            }
        }
    }
    let first = addresses.first().copied().map_or(Null, endpoint);
    if enabled {
        result.enabled = true;
        for addr in &addresses {
            let live = result
                .listeners
                .entry(*addr)
                .or_insert_with(|| host.tcp(*addr, 1).0 == "ok");
            if !*live {
                result.dead.push(Json::object([
                    ("code", string("dead_proxy")),
                    ("protocol", string(name)),
                    ("endpoint", endpoint(*addr)),
                    ("read_only", Bool(true)),
                    ("priority", string("high")),
                    ("affects_system_proxy_clients", Bool(true)),
                    ("tailscale_success_does_not_clear", Bool(true)),
                ]));
                break;
            }
        }
        if other || addresses.is_empty() {
            result.extra.push(Json::object([
                (
                    "code",
                    string(if other {
                        "proxy_enabled_unchecked"
                    } else {
                        "proxy_target_unparsed"
                    }),
                ),
                ("protocol", string(name)),
                ("endpoint", Null),
                ("read_only", Bool(true)),
            ]));
        }
    } else if disabled {
        result.hidden += i64::from(other);
        for addr in addresses {
            result.saved.push(Json::object([
                ("protocol", string(name)),
                ("endpoint", endpoint(addr)),
            ]));
        }
    } else {
        result.missing.push(string(name))
    }
    Json::object([
        ("state", string(state)),
        (
            "saved_loopback",
            if state == "disabled" {
                first.clone()
            } else {
                Null
            },
        ),
        ("enabled_loopback", if enabled { first } else { Null }),
        ("saved_address_is_fault", Bool(false)),
        ("scutil", string(global.state)),
        ("networksetup", string(label)),
        ("established_by", strings(sources)),
        (
            "sources_agree",
            if !enabled && !disabled {
                Null
            } else {
                Bool(enabled != disabled)
            },
        ),
    ])
}

#[derive(Default)]
struct Merged {
    enabled: bool,
    hidden: i64,
    missing: Vec<Json>,
    saved: Vec<Json>,
    dead: Vec<Json>,
    extra: Vec<Json>,
    listeners: HashMap<SocketAddr, bool>,
}

pub(super) fn observe(read: &mut impl FnMut(&[&str]) -> Reading, host: &dyn Host) -> Json {
    let (sc, global, bypass) = scutil(read(&["/usr/sbin/scutil", "--proxy"]));
    let mut services = Services::default();
    let setup = services.query(read);
    let mut merged = Merged::default();
    let protocols = Json::Object(
        PROTOCOLS
            .iter()
            .enumerate()
            .map(|(i, (name, _))| {
                (
                    name.to_string(),
                    merge(name, global[i], &services.readings[i], &mut merged, host),
                )
            })
            .collect(),
    );
    let (status, reason) = match merged.missing.len() {
        0 if services.capped => ("partial", "service_cap"),
        0 => ("observed", ""),
        3 => match (sc.status, setup.status) {
            ("unavailable", "unavailable") if sc.reason != setup.reason => {
                ("unavailable", "command_failed")
            }
            ("unavailable", _) => ("unavailable", sc.reason.unwrap_or("command_failed")),
            (_, "unavailable") => ("unavailable", setup.reason.unwrap_or("command_failed")),
            _ => ("unknown", "missing_field"),
        },
        _ => ("partial", "missing_field"),
    };
    let dead = !merged.dead.is_empty();
    let effect = if dead {
        "system_proxy_clients_blocked"
    } else if !merged.extra.is_empty() {
        "enabled_unchecked"
    } else if merged.enabled {
        "enabled_and_reachable"
    } else {
        match merged.missing.len() {
            0 => "not_a_fault",
            3 => "unknown",
            _ => "incomplete",
        }
    };
    let mut result = blank_proxy(status, reason);
    merged.dead.extend(merged.extra);
    for (key, value) in [
        ("reason", optional((!reason.is_empty()).then_some(reason))),
        ("effect", string(effect)),
        ("dead_proxy_priority", optional(dead.then_some("high"))),
        ("warnings", Array(merged.dead)),
        ("disabled_saved", Array(merged.saved)),
        ("disabled_non_loopback_count", Int(merged.hidden)),
        ("bypass_known", Bool(bypass.is_some())),
        ("bypass_count", bypass.map_or(Null, Int)),
        ("missing_protocols", Array(merged.missing)),
        ("protocols", protocols),
        (
            "sources",
            Json::object([("scutil", sc.json()), ("networksetup", setup.json())]),
        ),
        (
            "services_read",
            Array(services.active.into_iter().map(Json::String).collect()),
        ),
        ("services_capped", Bool(services.capped)),
        ("inactive_service_count", Int(services.inactive)),
    ] {
        set(&mut result, key, value);
    }
    result
}
