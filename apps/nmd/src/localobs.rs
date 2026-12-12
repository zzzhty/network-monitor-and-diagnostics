//! Passive local observation and the static macOS readonly report.
//!
//! Enabled macOS collection stays in `macos_readonly.py` behind the bridge.
//! Linux and the disabled/non-macOS report are native so a default config
//! never needs that module.

use crate::bridge::{self, BridgeError};
use crate::capabilities::host_platform;
use crate::jsonutil::{object_get, Json};
use crate::runner;
use crate::sha256::hex16;
use std::path::Path;

pub struct LocalObs {
    pub status: String,
    pub error: Json,
    pub platform: String,
    pub interfaces: Json,
    pub interface_states: Json,
    pub interface_observation_error: Json,
    pub route_fingerprint: Json,
    pub ipv4_default_routes: Json,
    pub route_observation_error: Json,
    pub services: Json,
    pub service_observation_error: Json,
}

pub fn sample_local() -> LocalObs {
    match host_platform() {
        "linux" => linux_sample(),
        "macos" => macos_sample(),
        "windows" => windows_sample(),
        other => {
            let mut local = empty(other);
            local.error = Json::String("unsupported_platform".into());
            local.interface_observation_error = Json::String("unsupported_platform".into());
            local.route_observation_error = Json::String("unsupported_platform".into());
            local
        }
    }
}

fn empty(platform: &str) -> LocalObs {
    LocalObs {
        status: "unknown".into(),
        error: Json::String("local_unavailable".into()),
        platform: platform.into(),
        interfaces: Json::Array(Vec::new()),
        interface_states: Json::Object(Vec::new()),
        interface_observation_error: Json::Null,
        route_fingerprint: Json::Null,
        ipv4_default_routes: Json::Null,
        route_observation_error: Json::Null,
        services: Json::Object(Vec::new()),
        service_observation_error: Json::String("unsupported_platform".into()),
    }
}

fn linux_sample() -> LocalObs {
    let mut local = empty("linux");
    local.error = Json::Null;
    local.service_observation_error = Json::Null;
    match std::fs::read_dir("/sys/class/net") {
        Ok(entries) => {
            let mut names = Vec::new();
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
            names.sort();
            names.truncate(64);
            let mut states = Vec::new();
            for name in &names {
                let state = std::fs::read_to_string(format!("/sys/class/net/{name}/operstate"))
                    .ok()
                    .map(|text| text.trim().to_string())
                    .filter(|state| {
                        matches!(
                            state.as_str(),
                            "up" | "down"
                                | "unknown"
                                | "dormant"
                                | "notpresent"
                                | "lowerlayerdown"
                                | "testing"
                        )
                    })
                    .unwrap_or_else(|| "unknown".into());
                states.push((name.clone(), Json::String(state)));
            }
            local.interfaces = Json::Array(names.into_iter().map(Json::String).collect());
            local.interface_states = Json::Object(states);
            local.status = "observed".into();
        }
        Err(_) => {
            local.error = Json::String("local_unavailable".into());
            local.interface_observation_error = Json::String("local_unavailable".into());
        }
    }
    match std::fs::File::open("/proc/net/route").and_then(|mut file| {
        use std::io::Read;
        let mut buf = vec![0_u8; 65536];
        let n = file.read(&mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }) {
        Ok(routes) => {
            local.route_fingerprint = Json::String(hex16(&routes));
            let defaults = routes
                .split(|byte| *byte == b'\n')
                .skip(1)
                .filter(|line| !line.is_empty())
                .filter(|line| {
                    let mut fields = line
                        .split(|byte| byte.is_ascii_whitespace())
                        .filter(|field| !field.is_empty());
                    let _dest = fields.next();
                    fields.next() == Some(b"00000000".as_ref())
                })
                .count();
            local.ipv4_default_routes = Json::Int(defaults as i64);
        }
        Err(_) => {
            local.route_fingerprint = Json::Null;
            local.route_observation_error = Json::String("route_unavailable".into());
        }
    }
    let captured = runner::run(
        &[
            "/usr/bin/systemctl".into(),
            "--no-pager".into(),
            "show".into(),
            "mihomo.service".into(),
            "tailscaled.service".into(),
            "systemd-resolved.service".into(),
            "--property=Id,ActiveState,SubState,LoadState".into(),
        ],
        2.0,
    );
    let mut services = Vec::new();
    if captured.code == Some(0) && captured.error.is_none() {
        let text = captured.output.trim();
        for block in text.split("\n\n") {
            let mut fields = Vec::new();
            for line in block.split('\n') {
                if let Some((key, value)) = line.split_once('=') {
                    fields.push((key.to_string(), value.to_string()));
                }
            }
            let name = fields
                .iter()
                .find(|(key, _)| key == "Id")
                .map(|(_, value)| value.as_str());
            if !matches!(
                name,
                Some("mihomo.service" | "tailscaled.service" | "systemd-resolved.service")
            ) {
                continue;
            }
            let mut kept = Vec::new();
            for (key, value) in &fields {
                if matches!(key.as_str(), "ActiveState" | "SubState" | "LoadState")
                    && service_value(value)
                {
                    kept.push((key.clone(), Json::String(value.clone())));
                }
            }
            if let Some(name) = name {
                services.push((name.to_string(), Json::Object(kept)));
            }
        }
    }
    local.services = Json::Object(services);
    if let Json::Object(items) = &local.services {
        if !items.is_empty() {
            local.status = "observed".into();
        }
    }
    local.service_observation_error = if let Some(error) = captured.error {
        Json::String(error.into())
    } else if captured.code == Some(0) {
        Json::Null
    } else {
        Json::String("service_query_unavailable".into())
    };
    local
}

fn service_value(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=32).contains(&bytes.len())
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || *byte == b'-')
}

fn macos_sample() -> LocalObs {
    let mut local = empty("macos");
    let interfaces = runner::run(&["/sbin/ifconfig".into(), "-a".into()], 2.0);
    if interfaces.code == Some(0) && interfaces.error.is_none() {
        let mut states = Vec::new();
        let mut current: Option<String> = None;
        for line in interfaces.output.split('\n') {
            if let Some(name) = ifconfig_name(line) {
                if states.len() < 64 {
                    states.push((name.clone(), Json::String("unknown".into())));
                    current = Some(name);
                } else {
                    current = None;
                }
            } else if let Some(name) = current.as_ref() {
                if let Some(status) = ifconfig_status(line) {
                    if let Some((_, slot)) = states.iter_mut().find(|(item, _)| item == name) {
                        *slot = Json::String(status.into());
                    }
                }
            }
        }
        if states.is_empty() {
            local.interface_observation_error = Json::String("invalid_interface_output".into());
        } else {
            let mut names: Vec<String> = states.iter().map(|(name, _)| name.clone()).collect();
            names.sort();
            local.interfaces = Json::Array(names.into_iter().map(Json::String).collect());
            local.interface_states = Json::Object(states);
            local.status = "observed".into();
            local.error = Json::Null;
        }
    } else {
        local.interface_observation_error = Json::String(
            interfaces
                .error
                .unwrap_or("interface_query_unavailable")
                .into(),
        );
    }
    let routes = runner::run(
        &[
            "/usr/sbin/netstat".into(),
            "-rn".into(),
            "-f".into(),
            "inet".into(),
        ],
        2.0,
    );
    if routes.code == Some(0) && routes.error.is_none() {
        let lines: Vec<Vec<&str>> = routes
            .output
            .split('\n')
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split_whitespace().collect())
            .collect();
        let header = lines.iter().position(|fields| {
            fields.len() >= 3
                && fields[0] == "Destination"
                && fields[1] == "Gateway"
                && fields[2] == "Flags"
                && fields.iter().any(|field| *field == "Netif")
        });
        let body = header.map(|index| &lines[index + 1..]).unwrap_or(&[]);
        if header.is_some() && body.iter().all(|row| row.len() >= 4) {
            let mut sorted: Vec<Vec<&str>> = body.to_vec();
            sorted.sort();
            local.route_fingerprint = Json::String(hex16(python_repr_rows(&sorted).as_bytes()));
            let defaults = body
                .iter()
                .filter(|row| row[0] == "default" || row[0] == "0.0.0.0")
                .count();
            local.ipv4_default_routes = Json::Int(defaults as i64);
            local.status = "observed".into();
            local.error = Json::Null;
        } else {
            local.route_observation_error = Json::String("invalid_route_output".into());
        }
    } else {
        local.route_observation_error =
            Json::String(routes.error.unwrap_or("route_query_unavailable").into());
    }
    local
}

fn ifconfig_name(line: &str) -> Option<String> {
    let (name, rest) = line.split_once(": flags=")?;
    if name.is_empty() || name.len() > 32 {
        return None;
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':' | b'-'))
    {
        return None;
    }
    let (flags, after) = rest.split_once('<')?;
    if flags.is_empty()
        || !flags.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !after.contains('>')
    {
        return None;
    }
    Some(name.to_string())
}

fn ifconfig_status(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_end_matches('\r');
    let rest = trimmed.strip_prefix("\tstatus: ").or_else(|| {
        let spaces = trimmed.find(|ch: char| ch != ' ')?;
        if spaces == 0 {
            return None;
        }
        trimmed[spaces..].strip_prefix("status: ")
    })?;
    match rest {
        "active" => Some("up"),
        "inactive" => Some("down"),
        _ => None,
    }
}

fn python_repr_rows(rows: &[Vec<&str>]) -> String {
    let mut out = String::from("[");
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push('[');
        for (cell_index, cell) in row.iter().enumerate() {
            if cell_index > 0 {
                out.push_str(", ");
            }
            out.push('\'');
            for ch in cell.chars() {
                match ch {
                    '\\' => out.push_str("\\\\"),
                    '\'' => out.push_str("\\'"),
                    '\n' => out.push_str("\\n"),
                    other => out.push(other),
                }
            }
            out.push('\'');
        }
        out.push(']');
    }
    out.push(']');
    out
}

fn windows_sample() -> LocalObs {
    let mut local = empty("windows");
    let root = std::env::var("SystemRoot")
        .or_else(|_| std::env::var("SYSTEMROOT"))
        .unwrap_or_else(|_| r"C:\Windows".into());
    let powershell = format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe");
    let script = "$OutputEncoding = New-Object System.Text.UTF8Encoding $false; [Console]::OutputEncoding = $OutputEncoding; $ErrorActionPreference = 'Stop'; Get-NetAdapter | Select-Object -First 64 | ForEach-Object { 'IF|' + ($_.Name -replace '\\|','/') + '|' + [string]$_.Status }; Get-NetRoute -AddressFamily IPv4 | Select-Object -First 256 | ForEach-Object { 'RT|' + [string]$_.DestinationPrefix }";
    let captured = runner::run(
        &[
            powershell,
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            script.into(),
        ],
        5.0,
    );
    if captured.code != Some(0) || captured.error.is_some() {
        let reason = captured.error.unwrap_or("interface_query_unavailable");
        local.interface_observation_error = Json::String(reason.into());
        local.route_observation_error =
            Json::String(captured.error.unwrap_or("route_query_unavailable").into());
        return local;
    }
    let parsed = parse_windows(&captured.output);
    if !parsed.states.is_empty() && !parsed.foreign {
        let mut names: Vec<String> = parsed.states.iter().map(|(name, _)| name.clone()).collect();
        names.sort();
        local.interfaces = Json::Array(names.into_iter().map(Json::String).collect());
        local.interface_states = Json::Object(
            parsed
                .states
                .into_iter()
                .map(|(name, state)| (name, Json::String(state)))
                .collect(),
        );
        local.status = "observed".into();
        local.error = Json::Null;
    } else {
        local.interface_observation_error = Json::String("invalid_interface_output".into());
    }
    if parsed.recognized && !parsed.foreign {
        let mut routes = parsed.routes.clone();
        routes.sort();
        local.route_fingerprint = Json::String(hex16(routes.join("\n").as_bytes()));
        local.ipv4_default_routes = Json::Int(
            parsed
                .routes
                .iter()
                .filter(|item| item.as_str() == "0.0.0.0/0")
                .count() as i64,
        );
        local.status = "observed".into();
        local.error = Json::Null;
    } else {
        local.route_observation_error = Json::String("invalid_route_output".into());
    }
    local
}

struct WindowsParsed {
    states: Vec<(String, String)>,
    routes: Vec<String>,
    recognized: bool,
    foreign: bool,
}

fn parse_windows(output: &str) -> WindowsParsed {
    let mut parsed = WindowsParsed {
        states: Vec::new(),
        routes: Vec::new(),
        recognized: false,
        foreign: false,
    };
    for line in output.split('\n') {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("IF|") {
            parsed.recognized = true;
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() != 3
                || parts[1].is_empty()
                || parts[1].len() > 128
                || parts[1].chars().any(|ch| (ch as u32) < 32)
            {
                parsed.foreign = true;
                continue;
            }
            if parsed.states.len() < 64 {
                parsed
                    .states
                    .push((parts[1].to_string(), windows_status(parts[2].trim())));
            }
            let _ = rest;
            continue;
        }
        if let Some(prefix) = line.strip_prefix("RT|") {
            parsed.recognized = true;
            let prefix = prefix.trim();
            if !prefix_ok(prefix) {
                parsed.foreign = true;
                continue;
            }
            parsed.routes.push(prefix.to_string());
            continue;
        }
        parsed.foreign = true;
    }
    parsed
}

fn windows_status(value: &str) -> String {
    match value {
        "Up" => "up",
        "Down" | "Disconnected" => "down",
        _ => "unknown",
    }
    .into()
}

fn prefix_ok(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=64).contains(&bytes.len())
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_hexdigit() || matches!(byte, b':' | b'.' | b'/'))
}

pub fn macos_report(platform: &str, settings: &Json, scripts: &Path) -> Result<Json, BridgeError> {
    let enabled = matches!(object_get(settings, "enabled"), Some(Json::Bool(true)));
    if platform != "macos" {
        return Ok(static_report(
            platform,
            settings,
            "not_applicable",
            "not_applicable",
        ));
    }
    if !enabled {
        return Ok(static_report(
            platform,
            settings,
            "not_enabled",
            "not_enabled",
        ));
    }
    bridge::call(
        scripts,
        "macos_collect",
        &Json::object([
            ("platform", Json::String(platform.into())),
            ("settings", settings.clone()),
        ]),
    )
}

fn static_report(platform: &str, settings: &Json, status: &str, reason: &str) -> Json {
    let child = if status == "not_applicable" {
        "not_applicable"
    } else {
        "not_enabled"
    };
    let enabled = object_get(settings, "enabled")
        .cloned()
        .unwrap_or(Json::Bool(false));
    Json::object([
        ("schema_version", Json::Int(1)),
        ("kind", Json::String("macos_readonly".into())),
        ("platform", Json::String(platform.into())),
        ("invocation", Json::String("collector".into())),
        ("enabled", enabled),
        ("status", Json::String(status.into())),
        ("reason", Json::String(reason.into())),
        ("mutates_network", Json::Bool(false)),
        ("uses_sudo", Json::Bool(false)),
        ("report_is_health", Json::Bool(false)),
        ("business_stable", Json::Bool(false)),
        ("real_machine_verified", Json::Bool(false)),
        ("overnight_23s_root_cause_fixed", Json::Bool(false)),
        ("phase_2_implemented", Json::Bool(false)),
        ("actions", Json::Array(Vec::new())),
        ("commands", Json::Array(Vec::new())),
        ("tailscale_reachable_means_apps_ok", Json::Bool(false)),
        ("dead_proxy_blocks_health_claim", Json::Bool(false)),
        ("tailscale", tailscale(child, child)),
        ("routes", blank_routes(child, child)),
        ("dns", blank_dns(child, child)),
        ("system_proxy", blank_proxy(child, child)),
        ("vps_tcp", blank_vps(child, child)),
    ])
}

fn tailscale(reason: &str, availability: &str) -> Json {
    Json::object([
        ("availability", Json::String(availability.into())),
        ("reason", Json::String(reason.into())),
        ("backend_state", Json::Null),
        ("self_online", Json::Null),
        ("peer_summary", Json::Null),
        ("peer_count", Json::Null),
        ("peers_online", Json::Null),
    ])
}

fn blank_routes(status: &str, reason: &str) -> Json {
    Json::object([
        ("status", Json::String(status.into())),
        ("reason", Json::String(reason.into())),
        ("default_interfaces", Json::Array(Vec::new())),
        ("default_route_count", Json::Null),
        ("tailnet_interface", Json::Null),
        ("tailnet_route_status", Json::String(status.into())),
        ("interface_discovery", Json::String("dynamic".into())),
        ("ipv6_default_status", Json::String("not_applicable".into())),
    ])
}

fn blank_dns(status: &str, reason: &str) -> Json {
    Json::object([
        ("status", Json::String(status.into())),
        ("reason", Json::String(reason.into())),
        ("nameserver_count", Json::Null),
        ("fake_ip_resolver_present", Json::Null),
        ("native_tun_resolver_present", Json::Null),
        ("magic_dns_present", Json::Null),
    ])
}

fn blank_protocol(status: &str) -> Json {
    Json::object([
        ("state", Json::String(status.into())),
        ("saved_loopback", Json::Null),
        ("enabled_loopback", Json::Null),
        ("saved_address_is_fault", Json::Bool(false)),
        ("scutil", Json::String(status.into())),
        ("networksetup", Json::String(status.into())),
        ("established_by", Json::Array(Vec::new())),
        ("sources_agree", Json::Null),
    ])
}

fn blank_proxy(status: &str, reason: &str) -> Json {
    let effect = if status == "not_applicable" {
        "not_applicable"
    } else {
        "unknown"
    };
    Json::object([
        ("status", Json::String(status.into())),
        ("reason", Json::String(reason.into())),
        ("warnings", Json::Array(Vec::new())),
        ("actions", Json::Array(Vec::new())),
        ("disabled_saved_address_is_fault", Json::Bool(false)),
        ("disabled_saved", Json::Array(Vec::new())),
        ("disabled_non_loopback_count", Json::Null),
        ("bypass_count", Json::Null),
        ("bypass_known", Json::Bool(false)),
        ("bypass_reset", Json::Bool(false)),
        ("auto_disable", Json::Bool(false)),
        ("mutates_network", Json::Bool(false)),
        ("missing_protocols", Json::Array(Vec::new())),
        (
            "sources",
            Json::object([
                (
                    "scutil",
                    Json::object([
                        ("status", Json::String(status.into())),
                        ("reason", Json::String(reason.into())),
                    ]),
                ),
                (
                    "networksetup",
                    Json::object([
                        ("status", Json::String(status.into())),
                        ("reason", Json::String(reason.into())),
                    ]),
                ),
            ]),
        ),
        (
            "protocols",
            Json::object([
                ("http", blank_protocol(status)),
                ("https", blank_protocol(status)),
                ("socks", blank_protocol(status)),
            ]),
        ),
        ("services_read", Json::Array(Vec::new())),
        ("inactive_service_count", Json::Null),
        ("services_capped", Json::Bool(false)),
        ("effect", Json::String(effect.into())),
        ("dead_proxy_priority", Json::Null),
        ("curl_reads_system_proxy", Json::Bool(false)),
        ("tailscale_reachable_means_apps_ok", Json::Bool(false)),
        ("monitoring_prevents_reenable", Json::Bool(false)),
    ])
}

fn blank_vps(status: &str, reason: &str) -> Json {
    Json::object([
        ("status", Json::String(status.into())),
        ("reason", Json::String(reason.into())),
        ("port", Json::Null),
        ("address_class", Json::Null),
        ("host_fingerprint", Json::Null),
        ("elapsed_ms", Json::Null),
        ("business_stable", Json::Bool(false)),
        ("means_tailnet_online", Json::Bool(false)),
        ("means_route_ok", Json::Bool(false)),
        ("means_dns_ok", Json::Bool(false)),
        ("means_app_ok", Json::Bool(false)),
    ])
}
