//! Only the two literal loopback addresses are accepted. Never send controller
//! credentials through an environment proxy, redirect, log, or child argv.
use super::registry::{inventory, Result, MAX};
use serde_json::{json, Value};
use std::time::Duration;

pub(super) const UNKNOWN: &str = "selection_outcome_unknown_read_status_before_retry";
const UNAVAILABLE: &str = "controller_unavailable";
const SELECTOR: &str = "/proxies/NMD-EXIT";

pub(super) struct Controller<'a> {
    base: String,
    secret: &'a str,
}

impl<'a> Controller<'a> {
    pub fn new(data: &'a Value) -> Result<Self> {
        let settings = &data["controller"];
        let invalid = "controller_requires_literal_loopback";
        let raw = settings["url"].as_str().ok_or(invalid)?;
        let endpoint = raw.strip_prefix("http://").ok_or(invalid)?;
        let endpoint = endpoint.strip_suffix('/').unwrap_or(endpoint);
        let host = ["127.0.0.1", "[::1]"]
            .into_iter()
            .find(|host| endpoint.starts_with(host))
            .ok_or(invalid)?;
        let port = match &endpoint[host.len()..] {
            "" | ":" => 9090,
            rest => {
                let raw_port = rest.strip_prefix(':').ok_or(invalid)?;
                if raw_port.contains(['/', '@', '?', '#']) {
                    return Err(invalid);
                }
                // urlsplit().port used to raise an unclassified ValueError.
                // Never echo text from this private field in a diagnostic.
                if !raw_port.bytes().all(|c| c.is_ascii_digit()) {
                    return Err(super::registry::FAILED);
                }
                raw_port
                    .parse::<u16>()
                    .map_err(|_| super::registry::FAILED)?
            }
        };
        let secret = settings["secret"]
            .as_str()
            .filter(|s| s.chars().count() >= 32 && !s.contains(['\n', '\r']))
            .ok_or("controller_secret_required")?;
        let port = if port == 0 { 9090 } else { port };
        Ok(Self {
            base: format!("http://{host}:{port}"),
            secret,
        })
    }

    fn request(&self, path: &str, put: Option<&str>, seconds: u64) -> Result<(u16, Vec<u8>)> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(seconds)))
            .build()
            .into();
        let url = format!("{}{path}", self.base);
        let auth = format!("Bearer {}", self.secret);
        let mut response = match put {
            Some(node) => agent
                .put(&url)
                .header("Authorization", auth)
                .header("Content-Type", "application/json")
                .send(json!({"name":node}).to_string()),
            None => agent.get(&url).header("Authorization", auth).call(),
        }
        .map_err(|_| UNAVAILABLE)?;
        let bytes = response
            .body_mut()
            .with_config()
            .limit(MAX as u64)
            .read_to_vec()
            .map_err(|_| UNAVAILABLE)?;
        Ok((response.status().as_u16(), bytes))
    }

    fn get(&self, path: &str) -> Result<Value> {
        let (status, bytes) = self.request(path, None, 2)?;
        if status != 200 {
            return Err("controller_request_failed");
        }
        serde_json::from_slice(&bytes).map_err(|_| UNAVAILABLE)
    }

    pub fn local_proxy(&self) -> Result<ureq::Proxy> {
        let config = self.get("/configs")?;
        let port = match &config["mixed-port"] {
            n if n.is_null() || n == 0 => &config["port"],
            n => n,
        };
        let port = port
            .as_u64()
            .filter(|n| (1..=65535).contains(n))
            .ok_or("bench_proxy_unavailable")?;
        ureq::Proxy::new(&format!("http://127.0.0.1:{port}")).map_err(|_| "bench_proxy_unavailable")
    }

    pub fn current(&self) -> Result<Value> {
        let value = self.get(SELECTOR)?;
        if value["type"] != "Selector" || !value["all"].is_array() {
            return Err("manual_selector_required");
        }
        Ok(value)
    }

    pub fn current_node(&self, data: &Value) -> Result<String> {
        let now = self.current()?;
        let name = now["now"].as_str().unwrap_or("");
        if !inventory(data)?.contains_key(name) || !contains(&now, name) {
            return Err("active_node_unknown_or_pending_apply");
        }
        Ok(name.to_owned())
    }

    pub fn select(&self, data: &Value, node: &str) -> Result<()> {
        if !contains(&self.current()?, node) {
            return Err("node_not_deployed_apply_first");
        }
        if !matches!(self.request(SELECTOR, Some(node), 2), Ok((204, _)))
            || self.current_node(data).as_deref() != Ok(node)
        {
            return Err(UNKNOWN);
        }
        Ok(())
    }

    // 503 and 504 mean a node failed. All other non-success responses,
    // including malformed timings, leave the episode's failure counters alone.
    pub fn delay(&self, source: &str, node: &str) -> Result<Option<f64>> {
        let path=format!("/providers/proxies/nmd-{source}/{node}/healthcheck?url=https%3A%2F%2Fwww.gstatic.com%2Fgenerate_204&timeout=5000");
        let (status, bytes) = self.request(&path, None, 6)?;
        match status {
            503 | 504 => Ok(None),
            200 => {
                let reply: Value = serde_json::from_slice(&bytes).map_err(|_| UNAVAILABLE)?;
                let delay = reply["delay"]
                    .as_f64()
                    .filter(|delay| delay.is_finite() && *delay >= 0.0)
                    .ok_or(UNAVAILABLE)?;
                Ok(Some(delay))
            }
            _ => Err(UNAVAILABLE),
        }
    }
}

fn contains(current: &Value, name: &str) -> bool {
    current["all"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == name))
}
