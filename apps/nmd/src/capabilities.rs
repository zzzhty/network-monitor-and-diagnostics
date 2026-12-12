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
    use std::path::Path;
    use std::process::Command;

    fn python_capabilities(platform: &str) -> String {
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let program = r#"
import json, sys
sys.path.insert(0, sys.argv[1])
import nmd_platform
nmd_platform.name = lambda: sys.argv[2]
print(json.dumps(nmd_platform.capabilities(), ensure_ascii=False, indent=2, allow_nan=False))
"#;
        let mut command = python_command();
        let output = command
            .arg("-c")
            .arg(program)
            .arg(&scripts)
            .arg(platform)
            .output()
            .expect("run python");
        assert!(
            output.status.success(),
            "python capabilities failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("python stdout is utf-8")
    }

    fn python_command() -> Command {
        for name in ["python3", "python"] {
            if let Ok(output) = Command::new(name).arg("--version").output() {
                if output.status.success() {
                    return Command::new(name);
                }
            }
        }
        panic!("python is required to lock capabilities JSON");
    }

    #[test]
    fn capabilities_match_python_for_every_platform_branch() {
        for platform in [
            "linux",
            "macos",
            "windows",
            "unsupported",
            "freebsd",
            "a\"b",
        ] {
            let python = python_capabilities(platform);
            // Unix Python `print` is LF, and that byte string is the contract.
            // Windows text-mode `print` emits CRLF; fold only that stdout
            // back to LF so this comparison does not accept CR on Unix.
            #[cfg(windows)]
            let python = python.replace("\r\n", "\n");
            assert_eq!(capabilities_json(platform), python, "{platform}");
        }
    }
}
