//! Linux source/channel commands. Reject unrecognized options without printing
//! their contents. Installed checkouts take the directory only from Git config.
use super::{
    actions, provider,
    registry::{encode_view, identifier, input_file, Registry, Result, FAILED},
    report,
};
use crate::{jsonutil, managed, output, service};
use serde_json::{json, Value};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

const INVALID: &str = "invalid_arguments_use_source_help";

pub(crate) fn run(root: &Path, args: &[OsString]) -> i32 {
    let installed = match managed::recorded_home(root) {
        Ok(value) => value,
        Err(e) => return e.render(),
    };
    let dir = if installed {
        if let Err(e) = managed::require_managed(root, "linux") {
            return e.render();
        }
        match managed::read_setting(root, "configDir") {
            Ok(path) => PathBuf::from(path),
            Err(e) => return e.render(),
        }
    } else {
        service::user_config_dir()
    }
    .join("egress");
    let words: Result<Vec<_>> = args.iter().map(|s| s.to_str().ok_or(INVALID)).collect();
    match words.and_then(|args| command(root, dir, installed, args)) {
        Ok(text) => output::print_line(&text),
        Err(code) => {
            let code = if code == FAILED {
                "source_operation_failed"
            } else {
                code
            };
            let _ = output::write_stderr(&format!(
                "{{\"schema_version\": 1, \"error\": \"{code}\"}}\n"
            ));
            1
        }
    }
}

fn command(root: &Path, mut dir: PathBuf, installed: bool, mut args: Vec<&str>) -> Result<String> {
    if !installed {
        while let Some(arg) = args.first() {
            if *arg == "--sources-dir" {
                if args.len() < 2 || args[1].starts_with('-') {
                    return Err(INVALID);
                }
                dir = PathBuf::from(args[1]);
                args.drain(..2);
            } else if let Some(value) = arg.strip_prefix("--sources-dir=") {
                dir = PathBuf::from(value);
                args.remove(0);
            } else {
                break;
            }
        }
    }
    let (&op, tail) = args.split_first().ok_or(INVALID)?;
    let compact = tail.contains(&"--json");
    if op == "auto" && tail.first() == Some(&"--json") {
        return Err(INVALID);
    }
    let mut args = Vec::new();
    for word in tail {
        if *word == "--json" {
            continue;
        }
        if let Some((option, value)) = word.split_once('=').filter(|(opt, _)| {
            matches!(
                *opt,
                "--file"
                    | "--name"
                    | "--fixture"
                    | "--node"
                    | "--nodes"
                    | "--fail-after"
                    | "--recover-after"
                    | "--cooldown"
            )
        }) {
            args.extend([option, value]);
        } else {
            args.push(*word);
        }
    }
    let dir = dir.as_path();
    let scripts = root.join("scripts");
    let store = |write| Registry::open(dir, &scripts, write);
    let mut text = false;
    let mut legacy = false;
    let data = match (op, args.as_slice()) {
        ("list" | "nodes" | "export", []) | ("status", [] | ["--offline"]) => {
            text = op != "export";
            let (view, compat) = actions::public_status(
                &store(false)?,
                op == "status" && args.is_empty(),
                matches!(op, "nodes" | "status"),
            )?;
            legacy = compat;
            view
        }
        ("bench", []) => super::bench::run(&store(false)?)?,
        ("auto", ["status"]) => {
            text = true;
            let (view, _) = actions::public_status(&store(false)?, false, false)?;
            json!({"selection_mode":view["selection_mode"],"desired":view["desired"],"auto":view["auto"]})
        }
        ("auto", [action, rest @ ..]) => {
            let payload = auto_payload(action, rest)?;
            actions::execute(&store(true)?, "/api/auto", &payload)?
        }
        ("add" | "update", [id, "--file", file] | ["--file", file, id])
            if !file.starts_with('-') =>
        {
            let bytes = input_file(Path::new(file), true)?;
            let definition: Value = serde_json::from_slice(&bytes).map_err(|_| FAILED)?;
            actions::put(
                &store(true)?,
                &json!({"id":id,"definition":definition}),
                op == "update",
            )?
        }
        ("remove", [id]) => actions::remove(&store(true)?, id)?,
        ("rename", [id, "--name", name] | ["--name", name, id]) if !name.starts_with('-') => {
            actions::execute(
                &store(true)?,
                "/api/channels/rename",
                &json!({"id":id,"display_name":name}),
            )?
        }
        ("refresh", [id, "--fixture", file] | ["--fixture", file, id])
            if !file.starts_with('-') =>
        {
            if !identifier(id) {
                return Err("invalid_source_id");
            }
            let bytes = input_file(Path::new(file), false)?;
            provider::refresh(&store(true)?, id, Some(&bytes))?
        }
        ("refresh", [id, "--confirm"] | ["--confirm", id]) => {
            actions::execute(&store(true)?, "/api/channels/refresh", &json!({"id":id}))?
        }
        (
            "select",
            [node, mode @ ("--confirm" | "--defer")] | [mode @ ("--confirm" | "--defer"), node],
        ) => {
            let defer = *mode == "--defer";
            actions::select(&store(true)?, node, defer)?;
            json!({"result":if defer{"saved_pending_apply"}else{"selected_and_observed"}})
        }
        ("delay", [node]) => {
            actions::execute(&store(false)?, "/api/egress/delay", &json!({"node":node})).map_err(
                |code| {
                    if code == FAILED {
                        "delay_test_failed"
                    } else {
                        code
                    }
                },
            )?
        }
        _ => return Err(INVALID),
    };
    if compact {
        return encode_view(&data, None, legacy);
    }
    if text {
        let mut data = data;
        if legacy {
            for (key, name) in [("sources", "display_name"), ("nodes", "display")] {
                if let Some(items) = data[key].as_array_mut() {
                    for row in items {
                        if row[name]
                            .as_str()
                            .is_some_and(|s| s.chars().any(super::registry::is_surrogate_marker))
                        {
                            row[name] = Value::Null;
                        }
                    }
                }
            }
        }
        return Ok(report::render(&data, op == "auto"));
    }
    let data = jsonutil::parse_json(&data.to_string(), false).map_err(|_| FAILED)?;
    jsonutil::dumps(&jsonutil::sort_keys(&data), Some(2)).map_err(|_| FAILED)
}

fn auto_payload(action: &str, mut args: &[&str]) -> Result<Value> {
    if matches!(action, "disable" | "resume") && args.is_empty() {
        return Ok(json!({"action":action}));
    }
    if !matches!(action, "enable" | "set-candidates") {
        return Err(INVALID);
    }
    let mut payload = json!({"action":action});
    let mut nodes = Vec::new();
    let mut list = false;
    while let [key, value, rest @ ..] = args {
        if value.starts_with("--") {
            return Err(INVALID);
        }
        match *key {
            "--node" if !list => nodes.push(*value),
            "--nodes" if nodes.is_empty() => {
                nodes.extend(value.split(','));
                list = true;
            }
            "--fail-after" | "--recover-after" | "--cooldown" if action == "enable" => {
                let n = value.parse::<i64>().map_err(|_| INVALID)?;
                payload[key[2..].replace('-', "_")] = json!(n);
            }
            _ => return Err(INVALID),
        }
        args = rest;
    }
    if !args.is_empty() || nodes.is_empty() {
        return Err(INVALID);
    }
    payload["nodes"] = json!(nodes);
    Ok(payload)
}
