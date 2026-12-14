//! Fixed local-setup checks. The shell owns the deadline around DNS resolution.
use crate::output::{print_line, write_stderr};
use serde_json::Value;
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};

const BOOTSTRAP: [&str; 4] = [
    "login.tailscale.com",
    "controlplane.tailscale.com",
    "log.tailscale.com",
    "derp1.tailscale.com",
];

fn real(addresses: &BTreeSet<Ipv4Addr>) -> bool {
    !addresses.is_empty()
        && addresses
            .iter()
            .all(|ip| u32::from(*ip) >> 17 != 0xc6120000 >> 17)
}

fn dns() -> i32 {
    let mut failed = false;
    for host in BOOTSTRAP {
        let addresses: BTreeSet<_> = (host, 443)
            .to_socket_addrs()
            .into_iter()
            .flatten()
            .filter_map(|s| match s.ip() {
                IpAddr::V4(ip) => Some(ip),
                _ => None,
            })
            .collect();
        if real(&addresses) {
            print_line(&format!(
                "PASS real DNS: {host} {}",
                addresses
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        } else {
            print_line(&format!("FAIL DNS: {host} empty DNS answer or fake-ip"));
            failed = true;
        }
    }
    i32::from(failed)
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.),
        Value::Array(items) => !items.is_empty(),
        Value::Object(items) => !items.is_empty(),
    }
}
fn no_exit_node(prefs: &Value) -> bool {
    prefs.is_object() && !truthy(&prefs["ExitNodeID"]) && !truthy(&prefs["ExitNodeIP"])
}

fn field(value: &Value) -> String {
    match value {
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::String(s) if !s.chars().any(char::is_control) => s.clone(),
        _ => "None".into(),
    }
}

pub(crate) fn run(action: &str) -> i32 {
    if action == "dns" {
        return dns();
    }
    let Ok(doc) = serde_json::from_reader::<_, Value>(std::io::stdin().lock()) else {
        return 1;
    };
    if !doc.is_object() {
        return 1;
    }
    match action {
        "no-exit" if no_exit_node(&doc) => 0,
        "no-exit" => {
            let _ = write_stderr(
                "已选择 Tailscale exit node。请先在 Tailscale 中取消选择，再启动分流。\n",
            );
            1
        }
        "status" => {
            let state = &doc["BackendState"];
            let online = &doc["Self"]["Online"];
            print_line(&format!(
                "state: {} online: {}",
                field(state),
                field(online)
            ));
            let health = doc["Health"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|s| {
                            format!(
                                "'{}'",
                                s.chars().flat_map(char::escape_debug).collect::<String>()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            print_line(&format!("health: [{health}]"));
            i32::from(state != "Running" || online != true)
        }
        "prefs" => {
            let node = ["ExitNodeIP", "ExitNodeID"]
                .iter()
                .map(|key| &doc[key])
                .find(|v| truthy(v))
                .map(field)
                .unwrap_or_else(|| "none".into());
            print_line(&format!(
                "accept-dns: {} exit-node: {node}",
                field(&doc["CorpDNS"])
            ))
        }
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_and_mixed_fake_ip_answers_fail() {
        let real_ip = Ipv4Addr::new(192, 0, 2, 1);
        assert!(!real(&BTreeSet::new()));
        assert!(real(&BTreeSet::from([real_ip])));
        for ip in ["198.18.0.0", "198.19.255.255"] {
            assert!(!real(&BTreeSet::from([real_ip, ip.parse().unwrap()])));
        }
    }
    #[test]
    fn either_exit_setting_blocks_start_even_when_the_other_is_blank() {
        assert!(no_exit_node(&json!({"ExitNodeIP":"","ExitNodeID":""})));
        assert!(!no_exit_node(
            &json!({"ExitNodeIP":"100.64.1.1","ExitNodeID":""})
        ));
        assert!(!no_exit_node(&json!({"ExitNodeIP":"","ExitNodeID":"n1"})));
        assert!(!no_exit_node(&json!([])));
    }
}
