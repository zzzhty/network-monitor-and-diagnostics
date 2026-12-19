//! Linux local-setup staging and selector verification. Nothing here
//! installs files, starts services, or changes the selected node.
use super::{
    controller::Controller,
    provider,
    registry::{encode, inventory, write_private, Registry, Result, FAILED},
};
use crate::output;
use serde_json::{json, Value};
use std::{ffi::OsString, net::IpAddr, path::Path};

pub(crate) fn known_node(root: &Path, dir: &Path, name: &str) -> Result<bool> {
    let data = Registry::open(dir, &root.join("scripts"), false)?.load()?;
    Ok(inventory(&data)?.contains_key(name))
}

pub(crate) fn select_node(root: &Path, dir: &Path, name: &str) -> Result<()> {
    let store = Registry::open(dir, &root.join("scripts"), false)?;
    super::actions::select(&store, name, false).map(|_| ())
}

fn render(root: &Path, data: &Value, dest: &Path) -> Result<()> {
    let nodes = inventory(data)?;
    let selected = data["selected"].as_str().ok_or(FAILED)?;
    let first = *nodes.get(selected).ok_or(FAILED)?;
    Controller::new(data)?;
    let template = super::registry::input_file(&root.join("config.yaml"), false)?;
    let mut config = provider::parse(&template)?;
    if !config.is_object() || dest.file_name().is_none_or(|n| n != "config.yaml") {
        return Err(FAILED);
    }
    let parent = dest.parent().ok_or(FAILED)?;
    let scripts = root.join("scripts");
    let stage = Registry::open(parent, &scripts, false)?;
    let output = stage.dir()?.join("config.yaml");
    let providers = Registry::open(&parent.join("providers"), &scripts, true)?;
    let mut ids: Vec<_> = data["sources"].as_object().ok_or(FAILED)?.keys().collect();
    ids.sort_by_key(|id| (id.as_str() != first, *id));
    let mut order = Vec::new();
    let mut definitions = json!({});
    for id in ids {
        let mut items = data["cache"][id]["nodes"]
            .as_array()
            .filter(|a| !a.is_empty())
            .ok_or(FAILED)?
            .clone();
        for item in &mut items {
            item.as_object_mut().ok_or(FAILED)?.remove("display");
        }
        items.sort_by_key(|n| n["name"] != selected);
        let stripped = Value::Array(items);
        // Match the provider filenames used by the existing deployment.
        let digest = crate::sha256::sha256(encode(&stripped, None)?.as_bytes());
        let suffix: String = digest[..10].iter().map(|b| format!("{b:02x}")).collect();
        let filename = format!("{id}-{suffix}.json");
        write_private(
            &providers.dir()?.join(&filename),
            encode(&json!({"proxies":stripped}), None)?.as_bytes(),
        )?;
        let name = format!("nmd-{id}");
        definitions[&name] = json!({"type":"file","path":format!("./providers/{filename}"),"health-check":{"enable":false}});
        order.push(name);
    }
    config["proxies"] = json!([]);
    config["proxy-providers"] = definitions;
    config["proxy-groups"] = json!([{"name":"NMD-EXIT","type":"select","use":order}]);
    for rule in config["rules"].as_array_mut().ok_or(FAILED)? {
        if rule.as_str().ok_or(FAILED)?.starts_with("MATCH,") {
            *rule = json!("MATCH,NMD-EXIT");
        }
    }
    config["external-controller"] = json!(data["controller"]["url"]
        .as_str()
        .ok_or(FAILED)?
        .trim_start_matches("http://")
        .trim_end_matches('/'));
    config["secret"] = data["controller"]["secret"].clone();
    config["allow-lan"] = json!(false);
    config["profile"] = json!({"store-selected":false});
    write_private(&output, encode(&config, None)?.as_bytes())
}

fn verify(data: &Value, current: &str, before: &str, observed: &str, exit: i32) -> Result<Value> {
    if current != before {
        return Err("selection_changed_during_verification");
    }
    if exit != 0 {
        return Err("egress_probe_request_failed");
    }
    let observed = observed.trim();
    if observed.is_empty() {
        return Err("egress_probe_missing_ip");
    }
    let ip: IpAddr = observed.parse().map_err(|_| "egress_probe_invalid_ip")?;
    let source = *inventory(data)?.get(before).ok_or(FAILED)?;
    let expected = data["sources"][source]["expected_egress_ip"].as_str();
    if let Some(value) = expected {
        if value
            .parse::<IpAddr>()
            .map_err(|_| "invalid_expected_egress_ip")?
            != ip
        {
            return Err("selected_source_egress_ip_mismatch");
        }
    }
    Ok(
        json!({"source":source,"result":if expected.is_some(){"verified_expected_ip"}else{"https_observed_identity_unpinned"},"ai_business":"not_tested"}),
    )
}

fn public_error(code: &str, phase: Option<&str>, exit: i32) -> Value {
    let code = match code {
        "active_node_unknown_or_pending_apply"
        | "controller_request_failed"
        | "controller_requires_literal_loopback"
        | "controller_secret_required"
        | "controller_unavailable"
        | "egress_probe_invalid_ip"
        | "egress_probe_missing_ip"
        | "egress_probe_request_failed"
        | "invalid_cached_node"
        | "invalid_expected_egress_ip"
        | "invalid_source_registry"
        | "manual_selector_required"
        | "selected_source_egress_ip_mismatch"
        | "selection_changed_during_verification"
        | "source_directory_must_be_private"
        | "unsafe_private_file"
        | "unsafe_source_directory"
            if phase.is_some() =>
        {
            code
        }
        _ => "source_operation_failed_check_private_config_and_controller",
    };
    let mut report = json!({"error":code});
    if let Some(phase) = phase {
        report["phase"] = json!(phase);
    }
    if phase == Some("after_probe") && exit != 0 {
        report["probe_exit_code"] = json!(exit);
    }
    report
}

pub(crate) fn run(root: &Path, args: &[OsString]) -> i32 {
    let mut phase = None;
    let mut exit = 0;
    let result = (|| {
        let [args @ .., option, dir] = args else {
            return Err(FAILED);
        };
        if option != "--sources-dir" {
            return Err(FAILED);
        }
        let load = || Registry::deployment_data(Path::new(dir), root);
        match args {
            [op, template, input, output, dest]
                if op == "render"
                    && template == "--template"
                    && Path::new(input) == root.join("config.yaml")
                    && output == "--output" =>
            {
                render(root, &load()?, Path::new(dest))?;
                Ok(None)
            }
            [op] if op == "current" => {
                phase = Some("before_probe");
                let data = load()?;
                Controller::new(&data)?.current_node(&data).map(Some)
            }
            [op, before_key, before, observed, probe_key, code]
                if op == "verify"
                    && before_key == "--before"
                    && probe_key == "--probe-exit-code" =>
            {
                let observed = observed
                    .to_str()
                    .and_then(|s| s.strip_prefix("--observed="))
                    .ok_or(FAILED)?;
                exit = code.to_str().and_then(|s| s.parse().ok()).ok_or(FAILED)?;
                phase = Some("after_probe");
                let data = load()?;
                let current = Controller::new(&data)?.current_node(&data)?;
                encode(
                    &verify(
                        &data,
                        &current,
                        before.to_str().ok_or(FAILED)?,
                        observed,
                        exit,
                    )?,
                    None,
                )
                .map(Some)
            }
            _ => Err(FAILED),
        }
    })();
    match result {
        Ok(Some(text)) => output::print_line(&text),
        Ok(None) => 0,
        Err(code) => {
            if let Ok(text) = encode(&public_error(code, phase, exit), None) {
                let _ = output::write_stderr(&format!("{text}\n"));
            }
            1
        }
    }
}

/// Inspect only providers referenced by the deployed config. A user's desired
/// selection may differ from the live controller, particularly during apply.
pub(crate) fn tailnet_target() -> Result<Option<std::net::SocketAddr>> {
    let dir = Path::new("/etc/mihomo");
    let config: Value = serde_json::from_slice(&super::registry::input_file(
        &dir.join("config.yaml"),
        true,
    )?)
    .map_err(|_| FAILED)?;
    let settings = json!({"controller":{
        "url":format!("http://{}",config["external-controller"].as_str().ok_or(FAILED)?),
        "secret":config["secret"]
    }});
    let controller = Controller::new(&settings)?;
    let selector = controller.current()?;
    let active = selector["now"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(FAILED)?;
    let target = deployed_target(&config, active, |name| {
        let bytes = super::registry::input_file(&dir.join("providers").join(name), true)?;
        serde_json::from_slice(&bytes).map_err(|_| FAILED)
    })?;
    if controller.current()?["now"] != active {
        return Err(FAILED);
    }
    Ok(target)
}

fn deployed_target(
    config: &Value,
    active: &str,
    read: impl Fn(&str) -> Result<Value>,
) -> Result<Option<std::net::SocketAddr>> {
    let mut found = None;
    for (key, entry) in config["proxy-providers"].as_object().ok_or(FAILED)? {
        // The renderer prefixes the provider key, not the filename.
        let id = key
            .strip_prefix("nmd-")
            .filter(|id| super::registry::identifier(id))
            .ok_or(FAILED)?;
        let name = entry["path"]
            .as_str()
            .and_then(|p| p.strip_prefix("./providers/"))
            .filter(|name| {
                name.strip_suffix(".json")
                    .and_then(|stem| stem.rsplit_once('-'))
                    .is_some_and(|(source, suffix)| {
                        source == id
                            && suffix.len() == 20
                            && suffix
                                .bytes()
                                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    })
            })
            .ok_or(FAILED)?;
        let data = read(name)?;
        for node in data["proxies"].as_array().ok_or(FAILED)? {
            if node["name"] == active && found.replace(node.clone()).is_some() {
                return Err(FAILED);
            }
        }
    }
    let node = found.ok_or(FAILED)?;
    let server = node["server"].as_str().ok_or(FAILED)?;
    let Ok(ip) = server.parse::<IpAddr>() else {
        return Err(FAILED);
    };
    let tailnet = match ip {
        IpAddr::V4(v) => {
            u32::from(v) >> 22 == u32::from(std::net::Ipv4Addr::new(100, 64, 0, 0)) >> 22
        }
        IpAddr::V6(v) => v.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
    };
    let port = node["port"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or(FAILED)?;
    Ok(tailnet.then_some((ip, port).into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deployed_probe_reads_rendered_multi_source_providers() {
        let root = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir().unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(stage.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let dest = stage.path().join("config.yaml");
        std::fs::write(
            root.path().join("config.yaml"),
            "rules: [\"MATCH,DIRECT\"]\n",
        )
        .unwrap();
        let v4 = "nmd-tail-a-11111111111111111111";
        let v6 = "nmd-tail-b-22222222222222222222";
        let other = "nmd-tail-b-33333333333333333333";
        let data = json!({
            "controller": {"url": "http://127.0.0.1:9090", "secret": "x".repeat(32)},
            "sources": {"tail-a": {}, "tail-b": {}},
            "selected": v6,
            "cache": {
                "tail-a": {"nodes": [{"name": v4, "server": "100.64.1.2", "port": 1080}]},
                "tail-b": {"nodes": [
                    {"name": v6, "server": "fd7a:115c:a1e0::2", "port": 2080},
                    {"name": other, "server": "192.0.2.1", "port": 80}
                ]}
            }
        });
        render(root.path(), &data, &dest).unwrap();
        let config = serde_json::from_slice(&std::fs::read(dest).unwrap()).unwrap();
        let providers = stage.path().join("providers");
        let read = |name: &str| {
            let bytes = super::super::registry::input_file(&providers.join(name), true)?;
            serde_json::from_slice(&bytes).map_err(|_| FAILED)
        };
        assert_eq!(
            deployed_target(&config, v4, read).unwrap(),
            Some("100.64.1.2:1080".parse().unwrap())
        );
        assert_eq!(
            deployed_target(&config, v6, read).unwrap(),
            Some("[fd7a:115c:a1e0::2]:2080".parse().unwrap())
        );
        assert_eq!(deployed_target(&config, other, read).unwrap(), None);
        assert!(deployed_target(&config, "missing", read).is_err());

        // A duplicate active node across providers is ambiguous even with valid paths.
        let b = config["proxy-providers"]["nmd-tail-b"]["path"]
            .as_str()
            .unwrap()
            .strip_prefix("./providers/")
            .unwrap();
        let mut payload = read(b).unwrap();
        payload["proxies"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": v4, "server": "100.64.1.3", "port": 1080}));
        write_private(
            &providers.join(b),
            encode(&payload, None).unwrap().as_bytes(),
        )
        .unwrap();
        assert!(deployed_target(&config, v4, read).is_err());

        // A well-formed provider path still cannot follow a file symlink.
        let outside = root.path().join("outside.json");
        write_private(&outside, encode(&payload, None).unwrap().as_bytes()).unwrap();
        std::fs::remove_file(providers.join(b)).unwrap();
        std::os::unix::fs::symlink(outside, providers.join(b)).unwrap();
        assert!(deployed_target(&config, v6, read).is_err());
    }

    #[test]
    fn deployed_probe_rejects_non_renderer_paths_before_reading() {
        for path in [
            "/etc/mihomo/providers/tail-a-0123456789abcdef0123.json",
            "./providers/../tail-a-0123456789abcdef0123.json",
            "./providers/nested/tail-a-0123456789abcdef0123.json",
            "./providers/tail-a\\outside-0123456789abcdef0123.json",
            "./providers/nmd-tail-a-0123456789abcdef0123.json",
            "./providers/tail-b-0123456789abcdef0123.json",
            "./providers/tail-a-0123456789abcdef012G.json",
            "./providers/tail-a-0123456789abcdef012.json",
        ] {
            let config = json!({"proxy-providers":{"nmd-tail-a":{"type":"file","path":path}}});
            assert!(deployed_target(&config, "live", |_| panic!("read {path}")).is_err());
        }
    }

    #[test]
    fn selection_changes_take_precedence_and_only_configured_identity_is_verified() {
        let node = "nmd-a-11111111111111111111";
        let mut data = json!({"sources":{"a":{}},"cache":{"a":{"nodes":[{"name":node}]}}});
        assert_eq!(
            verify(&data, node, "old", "", 28),
            Err("selection_changed_during_verification")
        );
        assert_eq!(
            verify(&data, node, node, "", 28),
            Err("egress_probe_request_failed")
        );
        assert_eq!(
            verify(&data, node, node, "", 0),
            Err("egress_probe_missing_ip")
        );
        assert_eq!(
            verify(&data, node, node, "private", 0),
            Err("egress_probe_invalid_ip")
        );
        let unpinned = verify(&data, node, node, "192.0.2.1", 0).unwrap();
        assert_eq!(unpinned["result"], "https_observed_identity_unpinned");
        data["sources"]["a"]["expected_egress_ip"] = json!("192.0.2.2");
        assert_eq!(
            verify(&data, node, node, "192.0.2.1", 0),
            Err("selected_source_egress_ip_mismatch")
        );
        let verified = verify(&data, node, node, "192.0.2.2", 0).unwrap();
        assert_eq!(verified["ai_business"], "not_tested");
        assert_eq!(verified["result"], "verified_expected_ip");
        assert_eq!(
            public_error("secret", Some("after_probe"), 28),
            json!({"error":"source_operation_failed_check_private_config_and_controller","phase":"after_probe","probe_exit_code":28})
        );
    }
}
