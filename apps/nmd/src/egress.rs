//! Egress policy is supported by the Linux collector only.
use crate::jsonutil::Json;
use std::path::Path;

#[cfg(target_os = "linux")]
mod actions;
#[cfg(target_os = "linux")]
mod bench;
#[cfg(target_os = "linux")]
pub(crate) mod cli;
#[cfg(target_os = "linux")]
mod controller;
#[cfg(target_os = "linux")]
pub(crate) mod deployment;
#[cfg(target_os = "linux")]
mod diagnose;
#[cfg(target_os = "linux")]
mod policy;
#[cfg(target_os = "linux")]
mod provider;
#[cfg(target_os = "linux")]
mod registry;
#[cfg(target_os = "linux")]
mod report;

#[derive(Default)]
pub(crate) struct Evaluation {
    pub runtime: Option<Json>,
    pub events: Vec<(&'static str, Json)>,
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn evaluate(_: &Path, _: &Path, _: &Json) -> Evaluation {
    // collect() rejects --sources-dir on these platforms before opening state.
    Evaluation::default()
}

#[cfg(target_os = "linux")]
pub(crate) fn evaluate(directory: &Path, scripts: &Path, previous: &Json) -> Evaluation {
    use crate::jsonutil::{dumps, parse_json};
    let mut result = Evaluation::default();
    let mut events = Vec::new();
    let runtime = (|| {
        let registry = registry::Registry::open(directory, scripts, false)?;
        let previous =
            serde_json::from_str(&dumps(previous, None).map_err(|_| "auto_cycle_failed")?)
                .map_err(|_| "auto_cycle_failed")?;
        policy::evaluate(&registry, previous, &mut events)
    })();
    for (kind, detail) in events {
        if let Ok(detail) = parse_json(&detail.to_string(), false) {
            result.events.push((kind, detail));
        }
    }
    match runtime {
        Ok(data) => result.runtime = parse_json(&data.to_string(), false).ok(),
        Err("auto_cycle_failed") => result.events.push((
            "auto_error",
            Json::object([("error", Json::String("auto_cycle_failed".into()))]),
        )),
        Err(_) => {} // Registry validation failures leave the last episode intact.
    }
    result
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn action(
    _: &Path,
    _: &Path,
    _: &str,
    _: &Json,
) -> Result<Json, crate::bridge::BridgeError> {
    Err(crate::bridge::BridgeError::Unavailable)
}

#[cfg(target_os = "linux")]
pub(crate) fn action(
    dir: &Path,
    scripts: &Path,
    op: &str,
    body: &Json,
) -> Result<Json, crate::bridge::BridgeError> {
    use crate::{
        bridge::BridgeError,
        jsonutil::{dumps, parse_json},
    };
    let body = serde_json::from_str(&dumps(body, None).map_err(|_| BridgeError::Unavailable)?)
        .map_err(|_| BridgeError::Unavailable)?;
    let write = !matches!(
        op,
        "/api/sources" | "/api/egress/delay" | "/api/egress/diagnose"
    );
    let result = registry::Registry::open(dir, scripts, write)
        .and_then(|store| actions::execute(&store, op, &body));
    match result {
        Ok(value) => parse_json(&value.to_string(), false).map_err(|_| BridgeError::Unavailable),
        Err(registry::FAILED) => Err(BridgeError::Unavailable),
        Err(code) => Err(BridgeError::Source(code.into())),
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
