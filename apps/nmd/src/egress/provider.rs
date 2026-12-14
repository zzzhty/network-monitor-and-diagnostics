//! Explicit HTTPS fetch and restricted provider import. Reject aliases, custom
//! types and duplicate keys before retaining only allowed protocol fields.
use super::registry::{encode, Registry, Result, FAILED, MAX};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::time::Duration;
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::{Scanner, TScalarStyle, TokenType};

const INVALID: &str = "invalid_provider_yaml";
const UNSUPPORTED: &str = "unsupported_yaml_alias_or_tag";
const BAD_KEY: &str = "invalid_yaml_keys";
const FETCH: &str = "subscription_fetch_failed";
const FIELDS:&str="name type server port username password udp tls sni servername cipher uuid alterId network alpn client-fingerprint fingerprint skip-cert-verify flow packet-encoding obfs obfs-password protocol protocol-param obfs-param plugin plugin-opts ws-opts grpc-opts h2-opts http-opts reality-opts smux tfo fast-open udp-over-tcp udp-over-tcp-version up down auth auth-str recv-window recv-window-conn disable-mtu-discovery reduce-rtt request-timeout heartbeat-interval disable-sni version congestion-controller udp-relay-mode zero-rtt-handshake";

pub(super) fn protocol(name: &str) -> bool {
    matches!(
        name,
        "socks5"
            | "http"
            | "ss"
            | "ssr"
            | "vmess"
            | "vless"
            | "trojan"
            | "hysteria"
            | "hysteria2"
            | "tuic"
            | "snell"
            | "anytls"
    )
}

pub(super) fn system_tls() -> ureq::tls::TlsConfig {
    use ureq::tls::{Certificate, RootCerts, TlsConfig};
    let roots = rustls_native_certs::load_native_certs().certs;
    TlsConfig::builder()
        .unversioned_rustls_crypto_provider(rustls::crypto::aws_lc_rs::default_provider().into())
        .root_certs(RootCerts::from(
            roots
                .iter()
                .map(|cert| Certificate::from_der(cert).to_owned()),
        ))
        .build()
}

fn fetch(url: &str) -> Result<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(system_tls())
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(20)))
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_per_read(Some(Duration::from_secs(10)))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("User-Agent", "NMD-source/1")
        .header("Accept", "application/yaml, application/json")
        .call()
        .map_err(|_| FETCH)?;
    if response.status().as_u16() != 200 {
        return Err("subscription_http_error_no_redirects");
    }
    response
        .body_mut()
        .with_config()
        .limit(MAX as u64)
        .read_to_vec()
        .map_err(|e| match e {
            ureq::Error::BodyExceedsLimit(_) => "subscription_too_large",
            ureq::Error::Timeout(_) => "subscription_timeout",
            _ => FETCH,
        })
}

// Match the implicit scalar types used by the old SafeLoader for providers.
// Quoted credentials are always literal, even when they look like numbers.
fn scalar(raw: String, style: TScalarStyle) -> Result<Value> {
    if style != TScalarStyle::Plain {
        return Ok(Value::String(raw));
    }
    match raw.as_str() {
        "" | "~" | "null" | "Null" | "NULL" => return Ok(Value::Null),
        "true" | "True" | "TRUE" | "on" | "On" | "ON" | "yes" | "Yes" | "YES" => {
            return Ok(json!(true))
        }
        "false" | "False" | "FALSE" | "off" | "Off" | "OFF" | "no" | "No" | "NO" => {
            return Ok(json!(false))
        }
        _ => {}
    }
    let lower = raw.trim_start_matches(['+', '-']).to_ascii_lowercase();
    if matches!(lower.as_str(), ".nan" | ".inf") {
        return Err("invalid_proxy_data");
    }
    let digits = raw.replace('_', "");
    let unsigned = digits.strip_prefix(['-', '+']).unwrap_or(&digits);
    let (radix, digit_part) = if let Some(hex) = unsigned.strip_prefix("0x") {
        (16, hex)
    } else if let Some(bin) = unsigned.strip_prefix("0b") {
        (2, bin)
    } else if unsigned.starts_with('0') && unsigned.len() > 1 {
        (8, unsigned)
    } else {
        (10, unsigned)
    };
    if !digit_part.is_empty()
        && digit_part.chars().all(|c| c.is_digit(radix))
        && !raw.starts_with('_')
    {
        let n = i128::from_str_radix(digit_part, radix).map_err(|_| "invalid_proxy_data")?;
        let n = if digits.starts_with('-') { -n } else { n };
        return serde_json::to_value(n).map_err(|_| "invalid_proxy_data");
    }
    if digits.contains('.') && !raw.starts_with('_') {
        if let Ok(n) = digits.parse::<f64>() {
            if !n.is_finite() {
                return Err("invalid_proxy_data");
            }
            return Ok(json!(n));
        }
    }
    Ok(Value::String(raw))
}

fn next(parser: &mut Parser<std::str::Chars<'_>>) -> Result<Event> {
    parser.next_token().map(|v| v.0).map_err(|_| INVALID)
}

fn read(parser: &mut Parser<std::str::Chars<'_>>, event: Event, depth: usize) -> Result<Value> {
    if depth > 64 {
        return Err(INVALID);
    }
    match event {
        Event::Scalar(s, style, 0, None) => scalar(s, style),
        Event::MappingStart(0, None) => {
            let mut fields = serde_json::Map::new();
            loop {
                let key = next(parser)?;
                if key == Event::MappingEnd {
                    break;
                }
                let Event::Scalar(s, style, 0, None) = key else {
                    return Err(BAD_KEY);
                };
                let Value::String(key) = scalar(s, style)? else {
                    return Err(BAD_KEY);
                };
                if fields.contains_key(&key) || key == "<<" {
                    return Err(BAD_KEY);
                }
                let item = next(parser)?;
                fields.insert(key, read(parser, item, depth + 1)?);
            }
            Ok(Value::Object(fields))
        }
        Event::SequenceStart(0, None) => {
            let mut items = Vec::new();
            loop {
                let item = next(parser)?;
                if item == Event::SequenceEnd {
                    break;
                }
                items.push(read(parser, item, depth + 1)?);
            }
            Ok(Value::Array(items))
        }
        _ => Err(INVALID),
    }
}

pub(super) fn parse(bytes: &[u8]) -> Result<Value> {
    if bytes.len() > MAX {
        return Err("input_too_large");
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| INVALID)?
        .trim_start_matches('\u{feff}');
    let mut scanner = Scanner::new(text.chars());
    for (index, token) in scanner.by_ref().enumerate() {
        if index > 100000
            || matches!(
                token.1,
                TokenType::Alias(_) | TokenType::Anchor(_) | TokenType::Tag(..)
            )
        {
            return Err(UNSUPPORTED);
        }
    }
    if scanner.get_error().is_some() {
        return Err(INVALID);
    }
    let mut parser = Parser::new_from_str(text);
    if next(&mut parser)? != Event::StreamStart || next(&mut parser)? != Event::DocumentStart {
        return Err(INVALID);
    }
    let first = next(&mut parser)?;
    let value = read(&mut parser, first, 0)?;
    if next(&mut parser)? != Event::DocumentEnd || next(&mut parser)? != Event::StreamEnd {
        return Err(INVALID);
    }
    Ok(value)
}

fn filter(value: &mut Value, depth: u8) -> Result<()> {
    if depth > 12 {
        return Err("provider_nesting_too_deep");
    }
    match value {
        Value::Object(map) => {
            map.retain(|k, _| {
                !matches!(
                    k.as_str(),
                    "interface-name"
                        | "routing-mark"
                        | "dialer-proxy"
                        | "certificate"
                        | "private-key"
                        | "ca"
                        | "ca-str"
                )
            });
            for item in map.values_mut() {
                filter(item, depth + 1)?;
            }
        }
        Value::Array(list) => {
            for item in list {
                filter(item, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn node(id: &str, source: &Value, mut raw: Value) -> Result<Value> {
    let invalid = "invalid_or_unsupported_proxy_node";
    let name = raw["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(invalid)?
        .to_owned();
    if !raw["type"].as_str().is_some_and(protocol)
        || raw["server"].as_str().is_none_or(str::is_empty)
        || !matches!(raw["port"].as_u64(), Some(1..=65535))
    {
        return Err(invalid);
    }
    raw.as_object_mut()
        .ok_or(invalid)?
        .retain(|key, _| FIELDS.split_ascii_whitespace().any(|f| key == f));
    filter(&mut raw, 0)?;
    let mut identity = source.clone();
    identity
        .as_object_mut()
        .ok_or(FAILED)?
        .remove("display_name");
    let digest = crate::sha256::sha256(encode(&json!([identity, raw]), None)?.as_bytes());
    let suffix: String = digest[..10].iter().map(|b| format!("{b:02x}")).collect();
    raw["name"] = json!(format!("nmd-{id}-{suffix}"));
    raw["display"] = json!(name.chars().take(512).collect::<String>());
    if source["kind"] == "tailnet" {
        raw["interface-name"] = json!("tailscale0");
    }
    Ok(raw)
}

pub(super) fn refresh(store: &Registry, id: &str, fixture: Option<&[u8]>) -> Result<Value> {
    store.edit(true, |data| {
        let source = &data["sources"][id];
        if source["kind"] != "subscription" {
            return Err("subscription_source_not_found");
        }
        let doc = match fixture {
            Some(bytes) => parse(bytes)?,
            None => parse(&fetch(source["url"].as_str().ok_or(FETCH)?)?)?,
        };
        if !doc.is_object() {
            return Err("provider_requires_proxies_mapping");
        }
        let raw = doc["proxies"]
            .as_array()
            .filter(|v| (1..=256).contains(&v.len()))
            .ok_or("provider_requires_1_to_256_nodes")?;
        let mut names = HashSet::new();
        let mut nodes = Vec::new();
        for item in raw {
            let n = node(id, source, item.clone())?;
            if !names.insert(item["name"].as_str().ok_or(FAILED)?) {
                return Err("duplicate_proxy_name");
            }
            nodes.push(n);
        }
        let selected = &data["selected"];
        let contains = |items: &[Value]| items.iter().any(|n| &n["name"] == selected);
        if !selected.is_null()
            && data["cache"][id]["nodes"]
                .as_array()
                .is_some_and(|items| contains(items))
            && !contains(&nodes)
        {
            return Err("selected_node_would_disappear_choose_another_first");
        }
        data["cache"][id] = json!({"nodes":nodes,"refreshed_at":crate::snapshot::now_unix()});
        Ok(())
    })?;
    Ok(json!({"result":"refreshed_pending_apply"}))
}
