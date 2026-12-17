//! Byte-compatible `nmd machine capabilities` JSON.
//!
//! This is `scripts/nmd_platform.py` `capabilities()`, not the dashboard
//! object's extra fields. `native_desktop` stays false: the Tauri shell is a
//! separate binary. Phase 3 serves the loopback panel from this process, and
//! that does not make the desktop shell native.

/// OS names `nmd_platform.name()` can return. Any other Rust `consts::OS`
/// collapses to `unsupported`, matching that function.
pub fn host_platform() -> &'static str {
    match std::env::consts::OS {
        "linux" => "linux",
        "macos" => "macos",
        "windows" => "windows",
        _ => "unsupported",
    }
}

fn json_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                out.push_str(&format!("\\u{code:04x}", code = control as u32));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// JSON text including the trailing newline `print()` adds.
pub fn capabilities_json(platform: &str) -> String {
    let read_only = json_bool(platform != "linux");
    let egress = json_bool(platform == "linux");
    let observed = json_bool(matches!(platform, "linux" | "macos" | "windows"));
    let systemd = json_bool(platform == "linux");
    let mechanism = match platform {
        "linux" => "\"systemd\"",
        "macos" => "\"launchd_daemon\"",
        "windows" => "\"scheduled_task\"",
        _ => "null",
    };
    let limitations = match platform {
        "macos" | "windows" => {
            "[\n    \"systemd_services_unsupported\",\n    \"network_management_unsupported\",\n    \"egress_sources_disabled\"\n  ]"
        }
        "unsupported" => "[\n    \"unsupported_platform\"\n  ]",
        _ => "[]",
    };
    let platform_json = json_string(platform);
    format!(
        "{{\n  \"schema_version\": 1,\n  \"component\": \"nmd-observability\",\n  \"read_only_gui\": {read_only},\n  \"local_egress_control\": {egress},\n  \"commands\": [\n    \"monitor run\",\n    \"monitor status\",\n    \"monitor config-check\",\n    \"gui\"\n  ],\n  \"platform\": {platform_json},\n  \"supported_platforms\": [\n    \"linux\",\n    \"macos\",\n    \"windows\"\n  ],\n  \"network_mutations\": false,\n  \"native_desktop\": false,\n  \"local_observations\": {{\n    \"interfaces\": {observed},\n    \"ipv4_routes\": {observed},\n    \"systemd_services\": {systemd}\n  }},\n  \"background_service\": {observed},\n  \"background_mechanism\": {mechanism},\n  \"limitations\": {limitations}\n}}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::capabilities_json;
    #[test]
    fn capabilities_preserve_wire_contract_for_every_platform_branch() {
        for (platform, expected) in [
            (
                "linux",
                include_str!("../testdata/contracts/capabilities-linux.json"),
            ),
            (
                "macos",
                include_str!("../testdata/contracts/capabilities-macos.json"),
            ),
            (
                "windows",
                include_str!("../testdata/contracts/capabilities-windows.json"),
            ),
            (
                "unsupported",
                include_str!("../testdata/contracts/capabilities-unsupported.json"),
            ),
            (
                "freebsd",
                include_str!("../testdata/contracts/capabilities-freebsd.json"),
            ),
            (
                "a\"b",
                include_str!("../testdata/contracts/capabilities-escaped.json"),
            ),
        ] {
            assert_eq!(
                capabilities_json(platform),
                expected.replace("\r\n", "\n"),
                "{platform}"
            );
        }
    }
}
