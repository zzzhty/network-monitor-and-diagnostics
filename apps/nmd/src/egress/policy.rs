//! A single collector cycle. Probe outside the lock and revalidate the exact
//! desired selection and policy inside it immediately before any write.
use super::controller::{Controller, UNKNOWN};
use super::registry::{encode, inventory, node_name, Registry, Result, BUSY, FAILED, STALE};
use serde_json::{json, Value};

type Events = Vec<(&'static str, Value)>;
const INVALID: &str = "invalid_auto";

pub(super) fn normalize(data: &Value) -> Result<Option<Value>> {
    let Some(auto) = data.get("auto") else {
        return Ok(None);
    };
    let fields = auto.as_object().ok_or(INVALID)?;
    if !auto["enabled"].is_boolean()
        || !auto["paused"].is_boolean()
        || ["fail_after", "recover_after", "cooldown"]
            .iter()
            .any(|k| !matches!(auto[k].as_u64(), Some(2..=10)))
    {
        return Err(INVALID);
    }
    let mut policy = auto.clone();
    let legacy = !fields.contains_key("version");
    let pins = match (legacy, auto["version"].as_u64(), fields.len()) {
        (true, None, 8) => {
            let first = auto["primary"].as_str().ok_or(INVALID)?;
            let other = match first {
                "tailnet" => "subscription",
                "subscription" => "tailnet",
                _ => return Err(INVALID),
            };
            for role in [first, other] {
                let source = auto[role]["source"].as_str().ok_or(INVALID)?;
                if data["sources"][source]["kind"] != role {
                    return Err(INVALID);
                }
            }
            vec![auto[first].clone(), auto[other].clone()]
        }
        (false, Some(2), 8) => vec![auto["primary"].clone(), auto["secondary"].clone()],
        (false, Some(3), 7) => auto["candidates"].as_array().ok_or(INVALID)?.clone(),
        _ => return Err(INVALID),
    };
    if !(2..=8).contains(&pins.len()) {
        return Err(INVALID);
    }
    let mut seen = std::collections::HashSet::new();
    for pin in &pins {
        let id = pin["source"].as_str().ok_or(INVALID)?;
        let node = pin["node"].as_str().ok_or(INVALID)?;
        if pin.as_object().is_none_or(|o| o.len() != 2)
            || data["sources"].get(id).is_none()
            || !node_name(id, node)
            || !seen.insert(node)
        {
            return Err(INVALID);
        }
    }
    for key in ["primary", "secondary", "tailnet", "subscription"] {
        policy.as_object_mut().ok_or(INVALID)?.remove(key);
    }
    policy["version"] = json!(3);
    policy["candidates"] = Value::Array(pins);
    Ok(Some(policy))
}

fn signature(auto: &Value, mut fields: Value) -> Result<String> {
    for key in ["fail_after", "recover_after", "cooldown"] {
        fields[key] = auto[key].clone();
    }
    let digest = crate::sha256::sha256(encode(&fields, None)?.as_bytes());
    Ok(digest[..10]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn restore(data: &Value, auto: &Value, mut runtime: Value, events: &mut Events) -> Result<Value> {
    let pins = auto["candidates"].as_array().ok_or(INVALID)?;
    let sig = signature(auto, json!({"candidates":pins}))?;
    if runtime["signature"] != sig && pins.len() == 2 && runtime.get("primary_fail").is_some() {
        let kind = |i: usize| {
            data["sources"][pins[i]["source"].as_str().unwrap_or("")]["kind"]
                .as_str()
                .unwrap_or("")
        };
        let (a, b) = (kind(0), kind(1));
        let v2 = signature(auto, json!({"primary":pins[0],"secondary":pins[1]}))?;
        let legacy = matches!(
            (a, b),
            ("tailnet", "subscription") | ("subscription", "tailnet")
        ) && runtime["signature"]
            == signature(auto, json!({"primary":a,(a):pins[0],(b):pins[1]}))?;
        if legacy || runtime["signature"] == v2 {
            runtime["target"] = match runtime["target"].as_str() {
                Some("primary") => json!(0),
                Some("secondary") => json!(1),
                _ => Value::Null,
            };
            let old = runtime.as_object_mut().ok_or(FAILED)?;
            let fails = [
                old.remove("primary_fail").unwrap_or(json!(0)),
                old.remove("secondary_fail").unwrap_or(json!(0)),
            ];
            let recover = old.remove("primary_recover").unwrap_or(json!(0));
            let unhealthy = old.remove("both_unhealthy").unwrap_or(json!(false));
            runtime["fails"] = json!(fails);
            runtime["recover_rank"] = if recover == 0 { Value::Null } else { json!(0) };
            runtime["recover_count"] = recover;
            runtime["all_unhealthy"] = unhealthy;
            runtime["signature"] = json!(sig);
        }
    }
    if runtime["signature"] != sig {
        if runtime.as_object().is_some_and(|o| !o.is_empty()) {
            events.push(("candidate_changed", json!({})));
        }
        runtime = json!({"signature":sig,"target":null,"fails":vec![0;pins.len()],"recover_rank":null,
            "recover_count":0,"cycles_since_switch":0,"pending_verify":null,"suspended":false,"all_unhealthy":false});
    }
    if runtime["fails"]
        .as_array()
        .is_none_or(|f| f.len() != pins.len() || f.iter().any(|n| !n.is_u64()))
    {
        return Err(FAILED);
    }
    Ok(runtime)
}

fn reset(runtime: &mut Value, count: usize) {
    runtime["fails"] = json!(vec![0; count]);
    runtime["recover_rank"] = Value::Null;
    runtime["recover_count"] = json!(0);
}

fn number(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

fn state(auto: &Value, r: &Value) -> &'static str {
    if auto["paused"] == true {
        "paused"
    } else if r["suspended"] == true {
        "suspended"
    } else if r["pending_verify"].is_string() {
        "pending_verify"
    } else if r["all_unhealthy"] == true {
        "all_unhealthy"
    } else if let Some(rank) = r["target"]
        .as_u64()
        .filter(|&i| i < number_of_pins(auto) as u64)
    {
        if number(&r["fails"][rank as usize]) > 0 {
            "failing"
        } else if number(&r["recover_count"]) > 0 {
            "recovering"
        } else {
            "active"
        }
    } else {
        "engaging"
    }
}
fn number_of_pins(auto: &Value) -> usize {
    auto["candidates"].as_array().map_or(0, Vec::len)
}

fn check(current: &Value, auto: &Value, selected: &Value) -> Result<()> {
    if normalize(current)?.as_ref() != Some(auto) || &current["selected"] != selected {
        return Err(STALE);
    }
    let nodes = inventory(current)?;
    for p in auto["candidates"].as_array().ok_or(INVALID)? {
        if nodes.get(p["node"].as_str().ok_or(INVALID)?).copied() != p["source"].as_str() {
            return Err(STALE);
        }
    }
    Ok(())
}

pub(super) fn evaluate(store: &Registry, previous: Value, events: &mut Events) -> Result<Value> {
    let data = store.load()?;
    let Some(auto) = normalize(&data)?.filter(|a| a["enabled"] == true) else {
        return Ok(json!({}));
    };
    let mut r = restore(&data, &auto, previous, events)?;
    if auto["paused"] != true {
        match cycle(store, data, &auto, &mut r, events) {
            Err(STALE) => return Ok(json!({})),
            other => other?,
        }
    }
    r["state"] = json!(state(&auto, &r));
    r["cooldown_remaining"] =
        json!(number(&auto["cooldown"]).saturating_sub(number(&r["cycles_since_switch"])));
    Ok(r)
}

fn cycle(
    store: &Registry,
    mut data: Value,
    auto: &Value,
    r: &mut Value,
    events: &mut Events,
) -> Result<()> {
    let pins = auto["candidates"].as_array().ok_or(INVALID)?;
    let nodes = inventory(&data)?;
    if let Some(rank) = pins
        .iter()
        .position(|p| !nodes.contains_key(p["node"].as_str().unwrap_or("")))
    {
        if r["suspended"] != true {
            events.push((
                "auto_suspended",
                json!({"reason":"node_missing","rank":rank}),
            ));
        }
        r["suspended"] = json!(true);
        r["target"] = Value::Null;
        return Ok(());
    }
    if r["suspended"] == true {
        r["suspended"] = json!(false);
        r["target"] = Value::Null;
        events.push(("auto_resumed", json!({})));
    }
    if let Some(expected) = r["pending_verify"].as_str().map(str::to_owned) {
        let mut adopted = false;
        let confirmed = store.edit(false, |current| {
            check(current, auto, &data["selected"])?;
            adopted = Controller::new(current)?.current_node(current)? == expected;
            if adopted {
                current["selected"] = json!(expected);
            }
            Ok(())
        });
        match confirmed {
            Err(STALE) => return Err(STALE),
            Err(BUSY) => return Ok(()),
            Err(FAILED) => return Err(FAILED),
            Err(_) => {
                events.push(("controller_unreachable", json!({})));
                return Ok(());
            }
            Ok(value) if adopted => {
                data = value;
                r["target"] = json!(pins.iter().position(|p| p["node"] == expected));
                r["cycles_since_switch"] = json!(0);
                reset(r, pins.len());
                events.push(("auto_verify_adopted", json!({"node":expected})));
            }
            Ok(_) => {}
        }
        r["pending_verify"] = Value::Null;
    }
    if let Some(rank) = pins.iter().position(|p| p["node"] == data["selected"]) {
        if r["target"] != rank {
            if !r["target"].is_null() {
                events.push((
                    "manual_engage",
                    json!({"rank":rank,"node":data["selected"]}),
                ));
            }
            r["target"] = json!(rank);
            reset(r, pins.len());
        }
    }
    let client = Controller::new(&data)?;
    if client.current().is_err() {
        events.push(("controller_unreachable", json!({})));
        return Ok(());
    }
    let mut healthy = Vec::new();
    let mut fault = false;
    for pin in pins {
        match client.delay(
            pin["source"].as_str().ok_or(INVALID)?,
            pin["node"].as_str().ok_or(INVALID)?,
        ) {
            Ok(delay) => healthy.push(delay.is_some()),
            Err(_) => fault = true,
        }
    }
    if fault {
        events.push(("controller_unreachable", json!({})));
        return Ok(());
    }
    let next = decide(auto, r, &healthy, events);
    r["cycles_since_switch"] = json!(number(&r["cycles_since_switch"]).saturating_add(1));
    if let Some((to, reason)) = next {
        let node = pins[to]["node"].as_str().ok_or(INVALID)?;
        let changed = store.edit(false, |current| {
            check(current, auto, &data["selected"])?;
            Controller::new(current)?.select(current, node)?;
            current["selected"] = json!(node);
            Ok(())
        });
        match changed {
            Err(STALE) => return Err(STALE),
            Err(BUSY) => {}
            Err(FAILED) => return Err(FAILED),
            Err(code) => {
                if code == UNKNOWN {
                    r["pending_verify"] = json!(node);
                }
                events.push(("auto_switch_failed", json!({"reason":code})));
            }
            Ok(_) => {
                events.push((
                    "auto_switch",
                    json!({"from":r["target"],"to":to,"node":node,"reason":reason}),
                ));
                r["target"] = json!(to);
                reset(r, pins.len());
                r["cycles_since_switch"] = json!(1);
            }
        }
    }
    Ok(())
}

fn decide(
    auto: &Value,
    r: &mut Value,
    healthy: &[bool],
    events: &mut Events,
) -> Option<(usize, &'static str)> {
    let Some(best) = healthy.iter().position(|ok| *ok) else {
        if r["all_unhealthy"] != true {
            events.push(("all_unhealthy", json!({})));
        }
        r["all_unhealthy"] = json!(true);
        return None;
    };
    r["all_unhealthy"] = json!(false);
    let Some(target) = r["target"]
        .as_u64()
        .map(|n| n as usize)
        .filter(|i| *i < healthy.len())
    else {
        return Some((best, "auto_engaged"));
    };
    let cooldown = number(&r["cycles_since_switch"]) >= number(&auto["cooldown"]);
    let failures = if healthy[target] {
        0
    } else {
        number(&r["fails"][target]).saturating_add(1)
    };
    r["fails"][target] = json!(failures);
    if healthy[target] && best < target {
        let count = if r["recover_rank"] == best {
            number(&r["recover_count"]).saturating_add(1)
        } else {
            1
        };
        r["recover_rank"] = json!(best);
        r["recover_count"] = json!(count);
        if cooldown && count >= number(&auto["recover_after"]) {
            return Some((best, "candidate_recovered"));
        }
    } else {
        r["recover_rank"] = Value::Null;
        r["recover_count"] = json!(0);
        if cooldown && failures >= number(&auto["fail_after"]) {
            return Some((best, "candidate_unhealthy"));
        }
    }
    None
}
