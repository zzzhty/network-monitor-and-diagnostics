//! Read-only diagnosis. No URLs, headers or probe targets come from the POST.
use super::{
    controller::Controller,
    policy::normalize,
    registry::{Registry, Result, FAILED},
};
use crate::{collect::probe_error, runner, snapshot::now_unix};
use serde_json::{json, Value};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

const PROBES: [(&str, &str); 4] = [
    ("direct_foreign", "https://connectivity-check.ubuntu.com/"),
    ("egress_cn", "https://www.baidu.com/"),
    ("egress_foreign", "https://www.cloudflare.com/"),
    ("egress_exit_ip", "https://1.1.1.1/"),
];

fn http(url: &str) -> Value {
    let args = [
        "/usr/bin/curl",
        "--disable",
        "--globoff",
        "--silent",
        "--head",
        "--output",
        "/dev/null",
        "--max-time",
        "8",
        "--connect-timeout",
        "5",
        "--max-redirs",
        "0",
        "--proto",
        "=http,https",
        "--write-out",
        "%{http_code} %{time_total}",
        "--proxy",
        "",
        "--url",
        url,
    ]
    .map(str::to_owned);
    response(runner::run(&args, 10.0))
}

fn response(captured: runner::Captured) -> Value {
    let fail = |code: &str| json!({"status":"fail","error":code,"total_ms":null});
    if let Some(code) = captured.error {
        return fail(code);
    }
    if captured.code != Some(0) {
        return fail(probe_error(captured.code.unwrap_or(-1)));
    }
    let mut fields = captured.output.split_whitespace();
    let status = fields.next().and_then(|s| s.parse::<u16>().ok());
    let seconds = fields.next().and_then(|s| s.parse::<f64>().ok());
    let (Some(status @ 100..=599), Some(seconds), None) = (status, seconds, fields.next()) else {
        return fail("invalid_probe_output");
    };
    if !seconds.is_finite() || seconds < 0.0 {
        return fail("invalid_probe_output");
    }
    let ok = (200..400).contains(&status);
    json!({"status":if ok{"ok"}else{"fail"},"error":(!ok).then_some("http_status"),
           "total_ms":(seconds*1000.).round_ties_even() as u64})
}

fn tcp(addr: SocketAddr) -> (&'static str, Option<u64>) {
    let start = Instant::now();
    match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
        Ok(_) => (
            "ok",
            Some((start.elapsed().as_secs_f64() * 1000.).round_ties_even() as u64),
        ),
        Err(e) => match e.kind() {
            std::io::ErrorKind::ConnectionRefused => ("refused", None),
            std::io::ErrorKind::TimedOut => ("timeout", None),
            _ => ("unreachable", None),
        },
    }
}

fn candidate(pin: &Value, data: &Value, client: &Controller<'_>) -> Result<Value> {
    let id = pin["source"].as_str().ok_or(FAILED)?;
    let node = pin["node"].as_str().ok_or(FAILED)?;
    let source = &data["sources"][id];
    let (health, delay) = match client.delay(id, node) {
        Ok(Some(ms)) => ("ok", Some(ms.round_ties_even() as u64)),
        Ok(None) => ("fail", None),
        Err(_) => ("controller_unreachable", None),
    };
    let mut row = json!({"source":id,"kind":source["kind"],"node":node,"delay_ms":delay,"health":health,
        "tcp":"skipped","tcp_ms":null});
    if source["kind"] == "tailnet" {
        let ip: IpAddr = source["server"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or(FAILED)?;
        let port = source["port"].as_u64().ok_or(FAILED)? as u16;
        let (state, ms) = tcp(SocketAddr::new(ip, port));
        row["tcp"] = json!(state);
        row["tcp_ms"] = json!(ms);
    } else {
        row["tcp_reason"] = json!("server_routed_through_tun");
    }
    Ok(row)
}

fn verdict(probes: &Value, rows: &[Value]) -> &'static str {
    let ok = |name: &str| probes[name]["status"] == "ok";
    let tail = |state: &str| {
        rows.iter()
            .any(|row| row["kind"] == "tailnet" && row["tcp"] == state)
    };
    let all_failed = !rows.is_empty() && rows.iter().all(|row| row["health"] == "fail");
    let failure = rows.iter().any(|row| row["health"] == "fail");
    if !ok("direct_foreign") {
        "local_internet_down"
    } else if rows
        .iter()
        .any(|row| row["health"] == "controller_unreachable")
    {
        "controller_unreachable"
    } else if all_failed && tail("refused") {
        "node_service_down"
    } else if all_failed && (tail("timeout") || tail("unreachable")) {
        "node_network_unreachable"
    } else if all_failed && tail("ok") && !ok("egress_exit_ip") {
        "node_service_unresponsive"
    } else if failure && ok("egress_exit_ip") && !ok("egress_foreign") {
        "exit_dns_poisoned"
    } else if !failure && PROBES.iter().all(|(name, _)| ok(name)) {
        if probes["egress_foreign"]["total_ms"]
            .as_u64()
            .is_some_and(|t| t > 3000)
        {
            "egress_degraded"
        } else {
            "egress_healthy"
        }
    } else {
        "egress_anomaly"
    }
}

pub(super) fn report(store: &Registry) -> Result<Value> {
    let data = store.load()?;
    let client = Controller::new(&data)?;
    let auto = normalize(&data)?.unwrap_or_default();
    let pins = auto["candidates"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    std::thread::scope(|scope| {
        let http_jobs = PROBES.map(|(name, url)| (name, scope.spawn(move || http(url))));
        let jobs: Vec<_> = pins
            .iter()
            .map(|pin| scope.spawn(|| candidate(pin, &data, &client)))
            .collect();
        let selector = scope.spawn(|| {
            client.current().ok().and_then(|reply| {
                reply["now"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
        });
        let mut probes = json!({});
        for (name, job) in http_jobs {
            probes[name] = job.join().map_err(|_| FAILED)?;
        }
        let rows = jobs
            .into_iter()
            .map(|job| job.join().map_err(|_| FAILED)?)
            .collect::<Result<Vec<_>>>()?;
        let now = selector.join().map_err(|_| FAILED)?;
        let code = verdict(&probes, &rows);
        Ok(
            json!({"schema_version":1,"generated_at":now_unix(),"probes":probes,
            "verdict":{"code":code,"hint_key":code},"candidates":rows,"selector_now":now}),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_or_failed_http_is_never_a_success() {
        for (code, text, expected) in [
            (0, "200 NaN", "invalid_probe_output"),
            (0, "404 0.01", "http_status"),
            (0, "200 2 extra", "invalid_probe_output"),
            (60, "", "tls_verify_error"),
        ] {
            let out = response(runner::Captured {
                code: Some(code),
                output: text.to_string(),
                error: None,
            });
            assert_eq!(out["status"], "fail");
            assert_eq!(out["error"], expected);
        }
    }

    #[test]
    fn distinguish_controller_node_and_path_faults() {
        let mut probes = json!({});
        for (key, _) in PROBES {
            probes[key] = json!({"status":"ok","total_ms":3000});
        }
        assert_eq!(verdict(&probes, &[]), "egress_healthy");
        probes["egress_foreign"]["total_ms"] = json!(3001);
        assert_eq!(verdict(&probes, &[]), "egress_degraded");
        probes["egress_foreign"]["status"] = json!("fail");
        let mut rows = [json!({"kind":"tailnet","health":"fail","tcp":"ok"})];
        assert_eq!(verdict(&probes, &rows), "exit_dns_poisoned");
        probes["egress_exit_ip"]["status"] = json!("fail");
        for (tcp, expected) in [
            ("ok", "node_service_unresponsive"),
            ("timeout", "node_network_unreachable"),
            ("refused", "node_service_down"),
        ] {
            rows[0]["tcp"] = json!(tcp);
            assert_eq!(verdict(&probes, &rows), expected);
        }
        rows[0]["health"] = json!("controller_unreachable");
        assert_eq!(verdict(&probes, &rows), "controller_unreachable");
        probes["direct_foreign"]["status"] = json!("fail");
        assert_eq!(verdict(&probes, &rows), "local_internet_down");
    }
}
