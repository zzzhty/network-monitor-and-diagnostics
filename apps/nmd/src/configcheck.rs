//! `nmd monitor config-check` validation.
//!
//! Success prints the same object `observability.py` prints. Failures use the
//! exception class name in the compact diagnostic JSON. ValueError details stay
//! the short codes from `nmd_monitor.validate_config`.

use crate::jsonutil::{parse_json, Json, ParseError};
use crate::output::{io_class, Fail};
use std::fs::File;
use std::io::Read;
use std::net::IpAddr;
use std::path::Path;

const LIMIT: usize = 65536;

pub fn load(path: &Path) -> Result<usize, Fail> {
    // Unix can open a directory, and Python's open() then raises IsADirectoryError.
    // Windows open() raises PermissionError, so the OS error is the class to keep.
    #[cfg(unix)]
    {
        let meta = std::fs::metadata(path).map_err(|err| io_fail(&err))?;
        if meta.is_dir() {
            return Err(Fail::diagnostic("IsADirectoryError", "Is a directory"));
        }
    }
    let mut file = File::open(path).map_err(|err| io_fail(&err))?;
    let mut buf = vec![0_u8; LIMIT + 1];
    let mut read = 0;
    while read < buf.len() {
        match file.read(&mut buf[read..]) {
            Ok(0) => break,
            Ok(n) => read += n,
            Err(err) => return Err(io_fail(&err)),
        }
    }
    if read > LIMIT {
        return Err(Fail::value("config_too_large"));
    }
    let text = std::str::from_utf8(&buf[..read])
        .map_err(|_| Fail::diagnostic("UnicodeDecodeError", "utf-8"))?;
    let value = match parse_json(text, true) {
        Ok(value) => value,
        Err(ParseError::Duplicate) => return Err(Fail::value("duplicate_config_key")),
        Err(ParseError::Syntax) => return Err(Fail::diagnostic("JSONDecodeError", "json")),
    };
    validate(&value)
}

fn io_fail(err: &std::io::Error) -> Fail {
    Fail::diagnostic(io_class(err), err.to_string())
}

pub fn validate(value: &Json) -> Result<usize, Fail> {
    let pairs = value
        .as_object()
        .ok_or_else(|| Fail::value("invalid_config_keys"))?;
    for (key, _) in pairs {
        if !matches!(
            key.as_str(),
            "schema_version"
                | "interval_seconds"
                | "timeout_seconds"
                | "retention_hours"
                | "max_samples"
                | "probes"
                | "macos_readonly"
        ) {
            return Err(Fail::value("invalid_config_keys"));
        }
    }
    let default_schema = Json::Int(1);
    let schema = find(pairs, "schema_version").unwrap_or(&default_schema);
    if !matches!(schema, Json::Int(1)) {
        return Err(Fail::value("unsupported_schema"));
    }
    let default_interval = Json::Int(30);
    let default_timeout = Json::Int(5);
    let default_retention = Json::Int(168);
    let default_samples = Json::Int(100_000);
    let default_probes = Json::Array(Vec::new());
    check_range(
        find(pairs, "interval_seconds").unwrap_or(&default_interval),
        5.0,
        3600.0,
        "invalid_interval_seconds",
    )?;
    check_range(
        find(pairs, "timeout_seconds").unwrap_or(&default_timeout),
        1.0,
        30.0,
        "invalid_timeout_seconds",
    )?;
    check_range(
        find(pairs, "retention_hours").unwrap_or(&default_retention),
        24.0,
        720.0,
        "invalid_retention_hours",
    )?;
    let samples = find(pairs, "max_samples").unwrap_or(&default_samples);
    check_range(samples, 100.0, 200_000.0, "invalid_max_samples")?;
    if !matches!(samples, Json::Int(_)) {
        return Err(Fail::value("invalid_max_samples"));
    }
    let probes = find(pairs, "probes").unwrap_or(&default_probes);
    let probes = probes
        .as_array()
        .ok_or_else(|| Fail::value("invalid_probes"))?;
    if probes.len() > 16 {
        return Err(Fail::value("invalid_probes"));
    }
    let mut ids = Vec::new();
    for raw in probes {
        validate_probe(raw, &mut ids)?;
    }
    let default_macos = Json::Null;
    validate_macos(find(pairs, "macos_readonly").unwrap_or(&default_macos))?;
    Ok(probes.len())
}

fn find<'a>(pairs: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    pairs
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn check_range(value: &Json, low: f64, high: f64, code: &str) -> Result<(), Fail> {
    let number = match value {
        Json::Bool(_)
        | Json::BigInt(_)
        | Json::Null
        | Json::String(_)
        | Json::Array(_)
        | Json::Object(_) => None,
        Json::Int(number) => Some(*number as f64),
        Json::Float(number) if number.is_finite() => Some(*number),
        Json::Float(_) => None,
    };
    match number {
        Some(number) if (low..=high).contains(&number) => Ok(()),
        _ => Err(Fail::value(code)),
    }
}

fn validate_probe(raw: &Json, ids: &mut Vec<String>) -> Result<(), Fail> {
    let pairs = raw
        .as_object()
        .ok_or_else(|| Fail::value("invalid_probe_keys"))?;
    for (key, _) in pairs {
        if !matches!(
            key.as_str(),
            "id" | "type" | "target" | "path" | "proxy" | "enabled"
        ) {
            return Err(Fail::value("invalid_probe_keys"));
        }
    }
    let id = pairs
        .iter()
        .find(|(key, _)| key == "id")
        .and_then(|(_, value)| value.as_str())
        .ok_or_else(|| Fail::value("invalid_probe_id"))?;
    if !valid_id(id) || ids.iter().any(|seen| seen == id) {
        return Err(Fail::value("invalid_probe_id"));
    }
    ids.push(id.to_string());
    if let Some(enabled) = pairs
        .iter()
        .find(|(key, _)| key == "enabled")
        .map(|(_, value)| value)
    {
        if !matches!(enabled, Json::Bool(_)) {
            return Err(Fail::value("invalid_enabled"));
        }
    }
    let kind = pairs
        .iter()
        .find(|(key, _)| key == "type")
        .and_then(|(_, value)| value.as_str())
        .unwrap_or("");
    let path = match pairs.iter().find(|(key, _)| key == "path") {
        Some((_, Json::String(path))) => path.as_str(),
        Some(_) => "",
        None => "system",
    };
    if !matches!(kind, "http" | "dns" | "tcp" | "tls") || !matches!(path, "system" | "proxy") {
        return Err(Fail::value("invalid_probe_type_or_path"));
    }
    let target = pairs
        .iter()
        .find(|(key, _)| key == "target")
        .and_then(|(_, value)| value.as_str())
        .ok_or_else(|| Fail::value("invalid_target"))?;
    if !printable(target, 1024) {
        return Err(Fail::value("invalid_target"));
    }
    if kind == "http" {
        parse_url(target, &["http", "https"])?;
    } else {
        let url = parse_url(&format!("tcp://{target}"), &["tcp"])?;
        if !matches!(url.path.as_str(), "" | "/") || (kind == "dns" && url.port.is_some()) {
            return Err(Fail::value("invalid_target"));
        }
        if matches!(kind, "tcp" | "tls") && url.port.is_none() {
            return Err(Fail::value("port_required"));
        }
    }
    if path == "proxy" {
        if kind != "http" {
            return Err(Fail::value("proxy_requires_http"));
        }
        let proxy = pairs
            .iter()
            .find(|(key, _)| key == "proxy")
            .and_then(|(_, value)| value.as_str())
            .unwrap_or("");
        parse_url(proxy, &["http", "https", "socks5", "socks5h"])?;
    } else if pairs.iter().any(|(key, _)| key == "proxy") {
        return Err(Fail::value("unexpected_proxy"));
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    (1..=48).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        && id != "local"
}

fn printable(text: &str, max: usize) -> bool {
    text.len() <= max && text.bytes().all(|byte| (33..=126).contains(&byte))
}

struct Url {
    path: String,
    port: Option<u16>,
}

fn parse_url(value: &str, schemes: &[&str]) -> Result<Url, Fail> {
    if !printable(value, 1024) || value.contains('\\') {
        return Err(Fail::value("invalid_url"));
    }
    let (scheme, rest) = split_scheme(value).ok_or_else(|| Fail::value("invalid_url"))?;
    if !schemes.iter().any(|allowed| *allowed == scheme) {
        return Err(Fail::value("invalid_url"));
    }
    let (netloc, path, query, fragment) = split_rest(rest);
    if query || fragment || netloc.contains('%') {
        return Err(Fail::value("invalid_url"));
    }
    let (userinfo, hostport) = match netloc.rsplit_once('@') {
        Some((user, host)) => (Some(user), host),
        None => (None, netloc),
    };
    if userinfo.is_some() {
        return Err(Fail::value("invalid_url"));
    }
    let (host, port) = split_host_port(hostport)?;
    if host.is_empty() {
        return Err(Fail::value("invalid_url"));
    }
    Ok(Url {
        path: path.to_string(),
        port,
    })
}

fn split_scheme(value: &str) -> Option<(String, &str)> {
    let bytes = value.as_bytes();
    if !bytes.first().is_some_and(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let mut index = 1;
    while index < bytes.len()
        && (bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'+' | b'-' | b'.'))
    {
        index += 1;
    }
    if index >= bytes.len() || bytes[index] != b':' {
        return None;
    }
    Some((value[..index].to_ascii_lowercase(), &value[index + 1..]))
}

fn split_rest(rest: &str) -> (&str, &str, bool, bool) {
    let rest = rest.strip_prefix("//").unwrap_or("");
    let (before_hash, fragment) = match rest.split_once('#') {
        Some((head, _)) => (head, true),
        None => (rest, false),
    };
    let (before_query, query) = match before_hash.split_once('?') {
        Some((head, _)) => (head, true),
        None => (before_hash, false),
    };
    match before_query.find('/') {
        Some(index) => (
            &before_query[..index],
            &before_query[index..],
            query,
            fragment,
        ),
        None => (before_query, "", query, fragment),
    }
}

fn split_host_port(hostport: &str) -> Result<(String, Option<u16>), Fail> {
    if let Some(inside) = hostport.strip_prefix('[') {
        let (host, rest) = inside
            .split_once(']')
            .ok_or_else(|| Fail::value("invalid_url"))?;
        if host.is_empty() {
            return Err(Fail::value("invalid_url"));
        }
        let port = if let Some(port) = rest.strip_prefix(':') {
            parse_port(port)?
        } else if rest.is_empty() {
            None
        } else {
            return Err(Fail::value("invalid_url"));
        };
        return Ok((host.to_ascii_lowercase(), port));
    }
    if let Some((host, port)) = hostport.rsplit_once(':') {
        if !host.is_empty() && !host.contains(':') {
            return Ok((host.to_ascii_lowercase(), parse_port(port)?));
        }
    }
    Ok((hostport.to_ascii_lowercase(), None))
}

fn parse_port(text: &str) -> Result<Option<u16>, Fail> {
    // `http://host:` has an empty port. urlsplit treats that as no port.
    // Leading zeros are accepted: int("080") == 80.
    if text.is_empty() {
        return Ok(None);
    }
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Fail::value("invalid_url"));
    }
    let port: u32 = text.parse().map_err(|_| Fail::value("invalid_url"))?;
    if (1..=65535).contains(&port) {
        Ok(Some(port as u16))
    } else {
        Err(Fail::value("invalid_url"))
    }
}

fn validate_macos(value: &Json) -> Result<(), Fail> {
    if matches!(value, Json::Null) {
        return Ok(());
    }
    let pairs = value
        .as_object()
        .ok_or_else(|| Fail::value("invalid_macos_readonly"))?;
    for (key, _) in pairs {
        if !matches!(key.as_str(), "enabled" | "vps") {
            return Err(Fail::value("invalid_macos_readonly"));
        }
    }
    let default_enabled = Json::Bool(false);
    let enabled = find(pairs, "enabled").unwrap_or(&default_enabled);
    if !matches!(enabled, Json::Bool(_)) {
        return Err(Fail::value("invalid_macos_readonly"));
    }
    let default_vps = Json::Null;
    let vps = find(pairs, "vps").unwrap_or(&default_vps);
    if matches!(vps, Json::Null) {
        return Ok(());
    }
    let vps = vps
        .as_object()
        .ok_or_else(|| Fail::value("invalid_macos_readonly"))?;
    for (key, _) in vps {
        if !matches!(key.as_str(), "host" | "port") {
            return Err(Fail::value("invalid_macos_readonly"));
        }
    }
    let host = vps
        .iter()
        .find(|(key, _)| key == "host")
        .and_then(|(_, value)| value.as_str())
        .ok_or_else(|| Fail::value("invalid_macos_readonly"))?;
    if !printable(host, 1024) || host.parse::<IpAddr>().is_err() {
        return Err(Fail::value("invalid_macos_readonly"));
    }
    let port = vps
        .iter()
        .find(|(key, _)| key == "port")
        .map(|(_, value)| value);
    let Some(Json::Int(port)) = port else {
        return Err(Fail::value("invalid_macos_readonly"));
    };
    if !(1..=65535).contains(port) {
        return Err(Fail::value("invalid_macos_readonly"));
    }
    if *port == 22 {
        return Err(Fail::value("ssh_port_not_allowed"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::load;
    use crate::output::Fail;
    use std::path::Path;

    fn detail(path: &Path) -> String {
        match load(path) {
            Ok(count) => format!("ok {count}"),
            Err(Fail::Diagnostic { class, .. }) => class,
            Err(Fail::Message(message)) => message,
            Err(Fail::Command { .. }) => "command".into(),
        }
    }

    #[test]
    fn example_configs_have_the_python_probe_counts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(load(&root.join("examples/monitor-local.json")).unwrap(), 0);
        assert_eq!(load(&root.join("examples/monitor-home.json")).unwrap(), 2);
        assert_eq!(load(&root.join("examples/monitor-office.json")).unwrap(), 2);
        assert_eq!(
            load(&root.join("examples/monitor-application-proxy.json")).unwrap(),
            2
        );
    }

    #[test]
    fn missing_file_uses_the_os_error_class() {
        let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/no-such-monitor.json");
        assert_eq!(detail(&missing), "FileNotFoundError");
    }

    fn outcome(path: &Path) -> String {
        match load(path) {
            Ok(count) => format!("ok {count}"),
            Err(Fail::Diagnostic { class, detail }) if class == "ValueError" => {
                format!("ValueError {detail}")
            }
            Err(Fail::Diagnostic { class, .. }) => class,
            Err(other) => format!("{other:?}"),
        }
    }

    #[test]
    fn validation_matches_python_load_config() {
        let root = std::env::temp_dir().join(format!("nmd-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let cases: &[(&str, &[u8])] = &[
            ("empty", b""),
            ("obj", b"{}"),
            ("array", b"[]"),
            ("num", b"1"),
            ("true", b"true"),
            ("schema0", b"{\"schema_version\":0}"),
            ("schema-float", b"{\"schema_version\":1.0}"),
            ("schema-bool", b"{\"schema_version\":true}"),
            ("interval-bool", b"{\"interval_seconds\":true}"),
            ("interval-low", b"{\"interval_seconds\":4}"),
            ("interval-float", b"{\"interval_seconds\":30.0}"),
            ("interval-nan", b"{\"interval_seconds\":NaN}"),
            ("max-float", b"{\"max_samples\":100.5}"),
            ("max-whole-float", b"{\"max_samples\":100.0}"),
            ("max-low", b"{\"max_samples\":99}"),
            ("probes-null", b"{\"probes\":null}"),
            ("dup", b"{\"schema_version\":1,\"schema_version\":1}"),
            ("nested-dup", b"{\"probes\":[{\"id\":\"a\",\"id\":\"b\",\"type\":\"dns\",\"target\":\"example.com\"}]}"),
            ("bad-json", b"{"),
            ("bom", b"\xef\xbb\xbf{\"schema_version\":1}"),
            ("bad-utf", b"\xff"),
            ("extra", b"{\"nope\":1}"),
            ("local-id", b"{\"probes\":[{\"id\":\"local\",\"type\":\"dns\",\"target\":\"example.com\"}]}"),
            ("dup-id", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com\"},{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com\"}]}"),
            ("enabled-str", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com\",\"enabled\":\"yes\"}]}"),
            ("path-missing", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com\"}]}"),
            ("tcp-no-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com\"}]}"),
            ("tcp-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:443\"}]}"),
            ("tcp-empty-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:\"}]}"),
            ("tcp-leading-zero-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:080\"}]}"),
            ("dns-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com:53\"}]}"),
            ("http-ok", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com/health\"}]}"),
            ("http-bad", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"example.com\"}]}"),
            ("http-empty-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com:/health\"}]}"),
            ("http-upper", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"HTTP://Example.COM/Health\"}]}"),
            ("proxy-ok", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com/\",\"path\":\"proxy\",\"proxy\":\"socks5h://127.0.0.1:7890\"}]}"),
            ("proxy-tcp", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:1\",\"path\":\"proxy\",\"proxy\":\"http://127.0.0.1:1\"}]}"),
            ("unexpected-proxy", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com/\",\"proxy\":\"http://127.0.0.1:1\"}]}"),
            ("userinfo", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://user@example.com/\"}]}"),
            ("empty-user", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://@example.com/\"}]}"),
            ("query", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com/?a\"}]}"),
            ("fragment", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com/#a\"}]}"),
            ("port-zero", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:0\"}]}"),
            ("port-big", b"{\"probes\":[{\"id\":\"a\",\"type\":\"tcp\",\"target\":\"example.com:65536\"}]}"),
            ("percent", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://ex%61mple.com/\"}]}"),
            ("ipv6", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[::1]/\"}]}"),
            ("disabled", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"example.com\",\"enabled\":false}]}"),
            ("macos-null", b"{\"macos_readonly\":null}"),
            ("macos-off", b"{\"macos_readonly\":{\"enabled\":false}}"),
            ("macos-host", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"example.com\",\"port\":443}}}"),
            ("macos-ip", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"192.0.2.1\",\"port\":443}}}"),
            ("macos-zero", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"192.168.001.1\",\"port\":443}}}"),
            ("macos-ssh", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"192.0.2.1\",\"port\":22}}}"),
            ("macos-v6", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"2001:db8::1\",\"port\":443}}}"),
            ("macos-extra", b"{\"macos_readonly\":{\"enabled\":false,\"nope\":1}}"),
            ("space", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"ex ample.com\"}]}"),
        ];
        for (index, (_name, bytes)) in cases.iter().enumerate() {
            std::fs::write(root.join(format!("{index}.json")), bytes).unwrap();
        }
        let mut probes = String::from("{\"probes\":[");
        for index in 0..17 {
            if index > 0 {
                probes.push(',');
            }
            probes.push_str(&format!(
                "{{\"id\":\"p{index}\",\"type\":\"dns\",\"target\":\"example.com\"}}"
            ));
        }
        probes.push_str("]}");
        std::fs::write(root.join("17.json"), probes).unwrap();
        let small = b"{\"schema_version\":1}";
        let mut exact = small.to_vec();
        exact.resize(65536, b' ');
        std::fs::write(root.join("18.json"), exact).unwrap();
        let mut big = small.to_vec();
        big.resize(65537, b' ');
        std::fs::write(root.join("19.json"), big).unwrap();
        let sub = root.join("subdir");
        std::fs::create_dir(&sub).unwrap();

        let script = r#"
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import nmd_monitor
root = Path(sys.argv[2])
paths = sorted((p for p in root.glob("*.json")), key=lambda p: int(p.stem))
paths.append(root / "subdir")
for path in paths:
    try:
        cfg = nmd_monitor.load_config(path)
        print(f"{path.name}\tok {len(cfg['probes'])}")
    except Exception as exc:
        if type(exc) is ValueError:
            print(f"{path.name}\tValueError {exc}")
        else:
            print(f"{path.name}\t{type(exc).__name__}")
"#;
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        let output = python_cmd()
            .arg("-c")
            .arg(script)
            .arg(scripts)
            .arg(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut expected = std::collections::HashMap::new();
        for line in String::from_utf8(output.stdout).unwrap().lines() {
            let (name, result) = line.split_once('\t').unwrap();
            expected.insert(name.to_string(), result.to_string());
        }
        for (index, (name, _)) in cases.iter().enumerate() {
            let file = format!("{index}.json");
            assert_eq!(outcome(&root.join(&file)), expected[&file], "{name}");
        }
        assert_eq!(
            outcome(&root.join("17.json")),
            expected["17.json"],
            "seventeen probes"
        );
        assert_eq!(
            outcome(&root.join("18.json")),
            expected["18.json"],
            "65536 bytes"
        );
        assert_eq!(
            outcome(&root.join("19.json")),
            expected["19.json"],
            "65537 bytes"
        );
        assert_eq!(outcome(&sub), expected["subdir"], "directory");
        let _ = std::fs::remove_dir_all(&root);
    }

    fn python_cmd() -> std::process::Command {
        for name in ["python3", "python"] {
            if let Ok(output) = std::process::Command::new(name).arg("--version").output() {
                if output.status.success() {
                    return std::process::Command::new(name);
                }
            }
        }
        panic!("python is required");
    }
}
