//! Explicit, sequential measurements through the local proxy. Each iteration
//! uses the normal manual selection path, including pause and readback.
use super::{
    actions,
    controller::Controller,
    provider::system_tls,
    registry::{inventory, Registry, Result},
};
use serde_json::{json, Value};
use std::io::Read;
use std::time::{Duration, Instant};

struct Sample {
    elapsed: u64,
    first: Option<u64>,
    bytes: u64,
    ok: bool,
}

fn fetch(proxy: &ureq::Proxy, tls: &ureq::tls::TlsConfig, large: bool) -> Sample {
    let url = if large {
        "https://speed.cloudflare.com/__down?bytes=2097152"
    } else {
        "https://www.gstatic.com/generate_204"
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(Some(proxy.clone()))
        .tls_config(tls.clone())
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(if large { 30 } else { 8 })))
        .build()
        .into();
    let start = Instant::now();
    let elapsed = || (start.elapsed().as_secs_f64() * 1000.).round_ties_even() as u64;
    let failed = || Sample {
        ok: false,
        elapsed: elapsed(),
        first: None,
        bytes: 0,
    };
    let Ok(mut response) = agent
        .get(url)
        .header("Cache-Control", "no-store")
        .header("Accept", "*/*")
        .header("User-Agent", "nmd-bench")
        .call()
    else {
        return failed();
    };
    if !response.status().is_success() {
        return failed();
    }
    let first = elapsed();
    let Ok(bytes) = std::io::copy(
        &mut response.body_mut().as_reader().take(3 * 1024 * 1024),
        &mut std::io::sink(),
    ) else {
        return failed();
    };
    Sample {
        elapsed: elapsed().max(1),
        first: Some(first),
        bytes,
        ok: true,
    }
}

fn measure(fetch: &mut impl FnMut(bool) -> Sample) -> Value {
    fetch(false);
    let mut times = Vec::new();
    for _ in 0..16 {
        let sample = fetch(false);
        if sample.ok {
            times.push(sample.elapsed);
        }
    }
    let large = fetch(true);
    times.sort_unstable();
    let middle = times.len() / 2;
    let median = if times.is_empty() {
        None
    } else if times.len() % 2 == 1 {
        Some(times[middle])
    } else {
        Some(((times[middle - 1] + times[middle]) as f64 / 2.).round_ties_even() as u64)
    };
    let mut report = json!({"status":if large.ok{"ok"}else{"failed"},"bytes":large.bytes,
        "ttfb_ms":large.first,"total_ms":large.elapsed,"bytes_per_second":null});
    if large.ok && large.bytes > 0 && large.elapsed > 0 {
        report["bytes_per_second"] =
            json!((large.bytes as f64 * 1000. / large.elapsed as f64).round_ties_even() as u64);
    } else {
        report["error"] = json!("fetch_failed");
    }
    json!({"latency_ms":median,"small":{"count":16,"ok":times.len(),"median_ms":median},"large":report})
}

fn sequential(
    names: &[&str],
    selected: Option<&str>,
    mut select: impl FnMut(&str) -> Result<()>,
    mut fetch: impl FnMut(bool) -> Sample,
) -> Result<Value> {
    let mut rows = Vec::new();
    for name in names {
        match select(name) {
            Err(code) => rows.push(json!({"node":name,"status":"failed","error":code})),
            Ok(()) => {
                let mut row = measure(&mut fetch);
                row["node"] = json!(name);
                row["status"] = json!("ok");
                rows.push(row);
            }
        }
    }
    if let Some(name) = selected {
        select(name)?;
    }
    Ok(json!({"schema_version":1,"restored":true,"nodes":rows}))
}

pub(super) fn run(store: &Registry) -> Result<Value> {
    let data = store.load()?;
    let mut names: Vec<_> = inventory(&data)?.into_keys().collect();
    if names.is_empty() {
        return Err("node_not_found");
    }
    names.sort_unstable();
    let proxy = Controller::new(&data)?.local_proxy()?;
    let tls = system_tls();
    let previous = data["selected"]
        .as_str()
        .filter(|name| names.contains(name));
    sequential(
        &names,
        previous,
        |node| actions::select(store, node, false).map(|_| ()),
        |large| fetch(&proxy, &tls, large),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_selection_is_skipped_and_restoration_failure_is_reported() {
        let mut selected = Vec::new();
        let mut count = 0;
        let result = sequential(
            &["a", "b"],
            Some("a"),
            |name| {
                selected.push(name.to_owned());
                if name == "b" {
                    return Err("node_not_deployed_apply_first");
                }
                Ok(())
            },
            |large| {
                count += 1;
                assert_eq!(large, count == 18);
                Sample {
                    elapsed: count,
                    first: Some(1),
                    bytes: 90,
                    ok: count != 3,
                }
            },
        )
        .unwrap();
        assert_eq!(selected, ["a", "b", "a"]);
        assert_eq!(count, 18);
        assert_eq!(result["nodes"][0]["small"]["ok"], 15);
        assert_eq!(result["nodes"][0]["large"]["bytes_per_second"], 5000);
        assert_eq!(result["nodes"][1]["status"], "failed");
        assert_eq!(
            sequential(
                &[],
                Some("a"),
                |_| Err("controller_unavailable"),
                |_| unreachable!()
            ),
            Err("controller_unavailable")
        );
    }
}
