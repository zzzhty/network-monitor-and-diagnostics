//! Local, explicitly requested source operations. Public views use an allowlist
//! and never serialize the underlying registry or controller responses.
use super::controller::{Controller, UNKNOWN};
use super::policy::normalize;
use super::registry::{empty, identifier, inventory, validate_source, Registry, Result, FAILED};
use crate::snapshot::now_unix;
use serde_json::{json, Value};

pub(super) fn public_status(
    store: &Registry,
    online: bool,
    display: bool,
) -> Result<(Value, bool)> {
    let (file, legacy) = store.read(true)?;
    let mode = if file.is_some() { "sources" } else { "legacy" };
    let data = file.unwrap_or_else(empty);
    let nodes = inventory(&data)?;
    let mut sources = Vec::new();
    let mut rows = Vec::new();
    for (id, source) in data["sources"].as_object().ok_or(FAILED)? {
        let tail = source["kind"] == "tailnet";
        let cache = &data["cache"][id];
        sources.push(json!({
            "id":id,"kind":source["kind"],
            "url":(source["kind"]=="subscription").then_some("[redacted]"),
            "expected_ip_configured":!source["expected_egress_ip"].is_null(),
            "refreshed_at":cache["refreshed_at"].as_f64(),
            "node_count":nodes.values().filter(|s|**s==id).count(),
            "fallback":if tail{"manual_tailnet_selection_exit_node_not_assumed"}else{"manual_source_selection_no_tailnet_exit_node_rollback"},
            "connection":if tail{"tailnet"}else{"ordinary"},
            "display_name":source["display_name"].as_str().unwrap_or(id)
        }));
        if let Some(items) = cache["nodes"].as_array() {
            for node in items {
                let protocol = node["type"]
                    .as_str()
                    .filter(|s| super::provider::protocol(s));
                rows.push(json!({"id":node["name"],"source":id,"channel":id,"protocol":protocol,"display":node["display"]}));
            }
        }
    }
    if !display {
        for item in &mut sources {
            item.as_object_mut().ok_or(FAILED)?.remove("display_name");
        }
        for item in &mut rows {
            item.as_object_mut().ok_or(FAILED)?.remove("display");
        }
    }
    let desired = data["selected"].as_str().filter(|s| nodes.contains_key(*s));
    let mut result = json!({"schema_version":1,"mode":mode,"group":"NMD-EXIT","selection_mode":"manual",
        "sources":sources,"nodes":rows,"desired":desired,"active":null,"controller":"not_queried",
        "ai_business":"not_tested","health_check":"disabled","observed_at":now_unix()});
    if let Some(auto) = normalize(&data)? {
        if auto["enabled"] == true && auto["paused"] == false {
            result["selection_mode"] = json!("auto");
        }
        result["auto"] = auto;
    }
    if online && !sources.is_empty() {
        match Controller::new(&data).and_then(|c| c.current_node(&data)) {
            Ok(node) => {
                result["active"] = json!(node);
                result["controller"] = json!("observed");
            }
            Err(_) => result["controller"] = json!("unavailable_or_pending_apply"),
        }
    }
    Ok((result, legacy))
}

pub(super) fn select(store: &Registry, name: &str, defer: bool) -> Result<Value> {
    let mut uncertain = false;
    store.edit(true, |data| {
        if !inventory(data)?.contains_key(name) {
            return Err("node_not_found");
        }
        let enabled = data["auto"]["enabled"] == true;
        if defer {
            data["selected"] = json!(name);
        } else {
            match Controller::new(data)?.select(data, name) {
                Err(UNKNOWN) if enabled => uncertain = true,
                Err(code) => return Err(code),
                Ok(()) => data["selected"] = json!(name),
            }
        }
        if enabled {
            data["auto"]["paused"] = json!(true);
        }
        Ok(())
    })?;
    if uncertain {
        return Err(UNKNOWN);
    }
    Ok(json!({"result":"selected_and_observed","active":name}))
}

fn delay(store: &Registry, name: &str) -> Result<Value> {
    let data = store.load()?;
    let nodes = inventory(&data)?;
    let source = nodes.get(name).ok_or("node_not_found")?;
    let delay = Controller::new(&data)?
        .delay(source, name)
        .map_err(|_| FAILED)?
        .ok_or("delay_test_failed")?;
    Ok(json!({"node":name,"delay_ms":delay.round_ties_even() as u64}))
}

fn configure(store: &Registry, body: &Value) -> Result<Value> {
    let action = body["action"].as_str().unwrap_or("");
    let fields = body.as_object().ok_or("auto_invalid_parameters")?;
    if matches!(action, "swap" | "set-primary")
        || [
            "primary_node",
            "secondary_node",
            "primary",
            "tailnet_node",
            "subscription_node",
        ]
        .iter()
        .any(|key| fields.contains_key(*key))
    {
        return Err("auto_legacy_payload_removed");
    }
    let result = match action {
        "enable" => "auto_enabled",
        "set-candidates" => "auto_candidates_updated",
        "disable" => "auto_disabled",
        "resume" => "auto_resumed",
        _ => return Err("auto_invalid_action"),
    };
    let defaults = [("fail_after", 3), ("recover_after", 2), ("cooldown", 2)];
    let uses_nodes = matches!(action, "enable" | "set-candidates");
    for key in fields.keys() {
        if key == "action"
            || uses_nodes && key == "nodes"
            || action == "enable" && defaults.iter().any(|(k, _)| k == key)
        {
            continue;
        }
        return Err("auto_invalid_parameters");
    }
    store.edit(true, |data| {
        let nodes = inventory(data)?;
        let mut pins = Vec::new();
        if uses_nodes {
            let err = "auto_node_not_in_inventory";
            let names = body["nodes"]
                .as_array()
                .filter(|a| (2..=8).contains(&a.len()))
                .ok_or(err)?;
            let mut seen = std::collections::HashSet::new();
            for name in names {
                let node = name.as_str().ok_or(err)?;
                let source = nodes.get(node).ok_or(err)?;
                seen.insert(node);
                pins.push(json!({"node":node,"source":source}));
            }
            if seen.len() != names.len() {
                return Err("auto_candidates_must_differ");
            }
        }
        if action == "enable" {
            let mut auto = json!({"version":3,"enabled":true,"paused":false,"candidates":pins});
            for (key, default) in defaults {
                let n = body.get(key).cloned().unwrap_or(json!(default));
                if !matches!(n.as_u64(), Some(2..=10)) {
                    return Err("auto_invalid_parameters");
                }
                auto[key] = n;
            }
            data["auto"] = auto;
        } else if !data["auto"].is_object() {
            return Err("auto_not_configured");
        } else {
            match action {
                "disable" => data["auto"]["enabled"] = json!(false),
                "set-candidates" => data["auto"]["candidates"] = Value::Array(pins),
                _ => data["auto"]["paused"] = json!(false),
            }
        }
        Ok(())
    })?;
    Ok(json!({"result":result}))
}

fn source_id(body: &Value) -> Result<&str> {
    body["id"]
        .as_str()
        .filter(|id| identifier(id))
        .ok_or("invalid_source_id")
}

pub(super) fn put(store: &Registry, body: &Value, replace: bool) -> Result<Value> {
    let id = source_id(body)?;
    let definition = &body["definition"];
    validate_source(definition)?;
    store.edit(true, |data| {
        let previous = data["sources"].get(id).cloned();
        if previous.is_some() != replace {
            return Err(if replace {
                "source_not_found"
            } else {
                "source_already_exists"
            });
        }
        if !replace && data["sources"].as_object().ok_or(FAILED)?.len() >= 32 {
            return Err("too_many_sources");
        }
        let mut item = definition.clone();
        if let Some(mut previous) = previous {
            if previous["kind"] != item["kind"] {
                clear_pins(data, id);
            }
            if let Some(name) = previous
                .as_object_mut()
                .ok_or(FAILED)?
                .remove("display_name")
            {
                if item.get("display_name").is_none() {
                    item["display_name"] = name;
                }
            }
            let mut identity = item.clone();
            identity
                .as_object_mut()
                .ok_or(FAILED)?
                .remove("display_name");
            if identity == previous {
                data["sources"][id] = item;
                return Ok(());
            }
        }
        data["sources"][id] = item;
        data["cache"].as_object_mut().ok_or(FAILED)?.remove(id);
        if definition["kind"] != "subscription" {
            let mut node = json!({"type":"socks5","name":id});
            for key in ["server", "port", "username", "password", "udp"] {
                if let Some(v) = definition.get(key) {
                    node[key] = v.clone();
                }
            }
            let node = super::provider::node(id, definition, node)?;
            data["cache"][id] = json!({"nodes":[node],"refreshed_at":now_unix()});
        }
        Ok(())
    })?;
    Ok(json!({"result":"saved_pending_apply"}))
}

fn rename(store: &Registry, body: &Value) -> Result<Value> {
    let id = source_id(body)?;
    let name = &body["display_name"];
    super::registry::validate_display(name)?;
    store.edit(true, |data| {
        if data["sources"].get(id).is_none() {
            return Err("source_not_found");
        }
        data["sources"][id]["display_name"] = name.clone();
        Ok(())
    })?;
    Ok(json!({"result":"channel_renamed"}))
}

pub(super) fn execute(store: &Registry, op: &str, body: &Value) -> Result<Value> {
    match op {
        "/api/sources" => public_status(store, true, true).map(|(v, _)| v),
        "/api/egress/diagnose" => super::diagnose::report(store),
        "/api/channels" => put(store, body, false),
        "/api/channels/refresh" => super::provider::refresh(store, source_id(body)?, None),
        "/api/channels/rename" => rename(store, body),
        "/api/egress/select" => {
            select(store, body["node"].as_str().ok_or("node_not_found")?, false)
        }
        "/api/egress/delay" => delay(store, body["node"].as_str().ok_or("node_not_found")?),
        "/api/auto" => configure(store, body),
        _ => Err(FAILED),
    }
}

fn clear_pins(data: &mut Value, id: &str) {
    if data["auto"]["candidates"]
        .as_array()
        .is_some_and(|pins| pins.iter().any(|p| p["source"] == id))
    {
        if let Some(object) = data.as_object_mut() {
            object.remove("auto");
        }
    }
}

pub(super) fn remove(store: &Registry, id: &str) -> Result<Value> {
    if !identifier(id) {
        return Err("invalid_source_id");
    }
    store.edit(true, |data| {
        if data["sources"].get(id).is_none() {
            return Err("source_not_found");
        }
        if data["cache"][id]["nodes"]
            .as_array()
            .is_some_and(|items| items.iter().any(|n| n["name"] == data["selected"]))
        {
            return Err("selected_source_choose_another_first");
        }
        clear_pins(data, id);
        for key in ["sources", "cache"] {
            data[key].as_object_mut().ok_or(FAILED)?.remove(id);
        }
        Ok(())
    })?;
    Ok(json!({"result":"removed_pending_apply"}))
}
