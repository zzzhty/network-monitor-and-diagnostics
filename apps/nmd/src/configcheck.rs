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
    validate(&read_config_value(path)?)
}

pub fn load_normalized(path: &Path) -> Result<Json, Fail> {
    normalize(&read_config_value(path)?)
}

fn read_config_value(path: &Path) -> Result<Json, Fail> {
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
    let text = decode_config(&buf[..read])?;
    match parse_json(&text, true) {
        Ok(value) => Ok(value),
        Err(ParseError::Duplicate) => Err(Fail::value("duplicate_config_key")),
        Err(ParseError::Syntax) => Err(Fail::diagnostic("JSONDecodeError", "json")),
        Err(ParseError::Recursion) => Err(Fail::diagnostic("RecursionError", "json")),
    }
}

fn io_fail(err: &std::io::Error) -> Fail {
    Fail::diagnostic(io_class(err), err.to_string())
}

pub fn validate(value: &Json) -> Result<usize, Fail> {
    let normalized = normalize(value)?;
    Ok(crate::jsonutil::object_get(&normalized, "probes")
        .and_then(Json::as_array)
        .map(|items| items.len())
        .unwrap_or(0))
}

/// `nmd_monitor.validate_config`: defaults filled, probe `path` inserted, addresses canonical.
pub fn normalize(value: &Json) -> Result<Json, Fail> {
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
    let interval = find(pairs, "interval_seconds").unwrap_or(&default_interval);
    let timeout = find(pairs, "timeout_seconds").unwrap_or(&default_timeout);
    let retention = find(pairs, "retention_hours").unwrap_or(&default_retention);
    check_range(interval, 5.0, 3600.0, "invalid_interval_seconds")?;
    check_range(timeout, 1.0, 30.0, "invalid_timeout_seconds")?;
    check_range(retention, 24.0, 720.0, "invalid_retention_hours")?;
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
    let mut normalized_probes = Vec::new();
    for raw in probes {
        normalized_probes.push(normalize_probe(raw, &mut ids)?);
    }
    let default_macos = Json::Null;
    let macos = normalize_macos(find(pairs, "macos_readonly").unwrap_or(&default_macos))?;
    Ok(Json::object([
        ("schema_version", schema.clone()),
        ("interval_seconds", interval.clone()),
        ("timeout_seconds", timeout.clone()),
        ("retention_hours", retention.clone()),
        ("max_samples", samples.clone()),
        ("probes", Json::Array(normalized_probes)),
        ("macos_readonly", macos),
    ]))
}

pub fn save(path: &Path, value: &Json) -> Result<Json, Fail> {
    let config = normalize(value)?;
    let text =
        crate::jsonutil::dumps(&config, Some(2)).map_err(|()| Fail::value("invalid_json"))?;
    let payload = format!("{text}\n");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    ensure_private_parents(parent)?;
    let name = path
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("monitor.json");
    let temporary = parent.join(format!(
        ".{name}.{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    let write = (|| {
        let mut file = std::fs::File::create(&temporary).map_err(|err| io_fail(&err))?;
        use std::io::Write;
        file.write_all(payload.as_bytes())
            .map_err(|err| io_fail(&err))?;
        file.sync_all().map_err(|err| io_fail(&err))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))
                .map_err(|err| io_fail(&err))?;
        }
        std::fs::rename(&temporary, path).map_err(|err| io_fail(&err))?;
        Ok(config)
    })();
    if write.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    write
}

fn ensure_private_parents(parent: &Path) -> Result<(), Fail> {
    if parent.as_os_str().is_empty() || parent.exists() {
        return Ok(());
    }
    let mut missing = Vec::new();
    let mut current = parent.to_path_buf();
    while !current.exists() {
        missing.push(current.clone());
        let Some(next) = current.parent() else {
            break;
        };
        if next == current {
            break;
        }
        current = next.to_path_buf();
    }
    for directory in missing.iter().rev() {
        std::fs::create_dir(directory).map_err(|err| io_fail(&err))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o700))
                .map_err(|err| io_fail(&err))?;
        }
    }
    Ok(())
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

fn normalize_probe(raw: &Json, ids: &mut Vec<String>) -> Result<Json, Fail> {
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
    let has_path = pairs.iter().any(|(key, _)| key == "path");
    let mut out = Vec::new();
    if !has_path {
        out.push(("path".to_string(), Json::String("system".into())));
    }
    for (key, value) in pairs {
        out.push((key.clone(), value.clone()));
    }
    Ok(Json::Object(out))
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
    host: String,
    path: String,
    port: Option<u16>,
}

pub fn tcp_endpoint(target: &str) -> Result<(String, Option<u16>), Fail> {
    let url = parse_url(&format!("tcp://{target}"), &["tcp"])?;
    Ok((url.host, url.port))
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
        host,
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
        if host.is_empty() || !bracketed_host_ok(host) {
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
    // An unbracketed ':' is a port separator. `http://::1/` and
    // `http://example.com:1:2/` leave a colon in the host, which urlsplit rejects.
    if let Some((host, port)) = hostport.rsplit_once(':') {
        if host.is_empty() || host.contains(':') {
            return Err(Fail::value("invalid_url"));
        }
        return Ok((host.to_ascii_lowercase(), parse_port(port)?));
    }
    Ok((hostport.to_ascii_lowercase(), None))
}

fn python_ip_address(host: &str) -> bool {
    // ipaddress accepts an IPv6 zone id (`fe80::1%eth0`) and rejects a second
    // `%`, an empty zone, a slash, or a zone on an IPv4 address.
    if host.is_empty() || host.contains('/') {
        return false;
    }
    if let Some((addr, zone)) = host.split_once('%') {
        return !zone.is_empty()
            && !zone.contains('%')
            && matches!(addr.parse::<IpAddr>(), Ok(IpAddr::V6(_)));
    }
    host.parse::<IpAddr>().is_ok()
}

fn bracketed_host_ok(host: &str) -> bool {
    // urlsplit accepts a bracketed IPv6 address, or an IPvFuture `v<hex>.<rest>`.
    // A bare name, a bad address, and an IPv4 address in brackets are invalid_url.
    if let Some(rest) = host.strip_prefix('v') {
        let Some((hex, tail)) = rest.split_once('.') else {
            return false;
        };
        return !hex.is_empty()
            && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            && !tail.is_empty();
    }
    matches!(host.parse::<IpAddr>(), Ok(IpAddr::V6(_)))
}

fn decode_config(bytes: &[u8]) -> Result<String, Fail> {
    // json.loads detects UTF-8, UTF-16, and UTF-32, including a BOM.
    match detect_json_encoding(bytes) {
        JsonEncoding::Utf8 => std::str::from_utf8(bytes)
            .map(|text| text.to_string())
            .map_err(|_| Fail::diagnostic("UnicodeDecodeError", "utf-8")),
        JsonEncoding::Utf16 { little, skip_bom } => decode_utf16(bytes, little, skip_bom),
        JsonEncoding::Utf32 { little, skip_bom } => decode_utf32(bytes, little, skip_bom),
    }
}

enum JsonEncoding {
    Utf8,
    Utf16 { little: bool, skip_bom: bool },
    Utf32 { little: bool, skip_bom: bool },
}

fn detect_json_encoding(bytes: &[u8]) -> JsonEncoding {
    if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return JsonEncoding::Utf32 {
            little: false,
            skip_bom: true,
        };
    }
    if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        return JsonEncoding::Utf32 {
            little: true,
            skip_bom: true,
        };
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return JsonEncoding::Utf16 {
            little: false,
            skip_bom: true,
        };
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return JsonEncoding::Utf16 {
            little: true,
            skip_bom: true,
        };
    }
    if bytes.len() >= 4 {
        if bytes[0] == 0 {
            return if bytes[1] == 0 {
                JsonEncoding::Utf32 {
                    little: false,
                    skip_bom: false,
                }
            } else {
                JsonEncoding::Utf16 {
                    little: false,
                    skip_bom: false,
                }
            };
        }
        if bytes[1] == 0 {
            return if bytes[2] != 0 || bytes[3] != 0 {
                JsonEncoding::Utf16 {
                    little: true,
                    skip_bom: false,
                }
            } else {
                JsonEncoding::Utf32 {
                    little: true,
                    skip_bom: false,
                }
            };
        }
    } else if bytes.len() == 2 {
        if bytes[0] == 0 {
            return JsonEncoding::Utf16 {
                little: false,
                skip_bom: false,
            };
        }
        if bytes[1] == 0 {
            return JsonEncoding::Utf16 {
                little: true,
                skip_bom: false,
            };
        }
    }
    JsonEncoding::Utf8
}

fn decode_utf16(bytes: &[u8], little: bool, skip_bom: bool) -> Result<String, Fail> {
    let bytes = if skip_bom { &bytes[2..] } else { bytes };
    if bytes.len() % 2 != 0 {
        return Err(Fail::diagnostic("UnicodeDecodeError", "utf-16"));
    }
    let mut units = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let chunk = [bytes[index], bytes[index + 1]];
        units.push(if little {
            u16::from_le_bytes(chunk)
        } else {
            u16::from_be_bytes(chunk)
        });
        index += 2;
    }
    // json.loads decodes with surrogatepass, so an unpaired surrogate is a
    // character in the text. A later JSON or config error keeps its own class.
    let mut text = String::new();
    let mut index = 0;
    while index < units.len() {
        let unit = units[index];
        if (0xD800..=0xDBFF).contains(&unit)
            && index + 1 < units.len()
            && (0xDC00..=0xDFFF).contains(&units[index + 1])
        {
            let low = units[index + 1];
            let code = 0x10000 + ((unit as u32 - 0xD800) << 10) + (low as u32 - 0xDC00);
            text.push(
                char::from_u32(code)
                    .ok_or_else(|| Fail::diagnostic("UnicodeDecodeError", "utf-16"))?,
            );
            index += 2;
            continue;
        }
        if (0xD800..=0xDFFF).contains(&unit) {
            text.push(crate::jsonutil::lone_surrogate(unit));
            index += 1;
            continue;
        }
        text.push(
            char::from_u32(unit as u32)
                .ok_or_else(|| Fail::diagnostic("UnicodeDecodeError", "utf-16"))?,
        );
        index += 1;
    }
    Ok(text)
}

pub(crate) fn text_from_json_bytes(bytes: &[u8]) -> Result<String, Fail> {
    decode_config(bytes)
}

fn decode_utf32(bytes: &[u8], little: bool, skip_bom: bool) -> Result<String, Fail> {
    let bytes = if skip_bom { &bytes[4..] } else { bytes };
    if bytes.len() % 4 != 0 {
        return Err(Fail::diagnostic("UnicodeDecodeError", "utf-32"));
    }
    let mut text = String::new();
    let mut index = 0;
    while index < bytes.len() {
        let chunk = [
            bytes[index],
            bytes[index + 1],
            bytes[index + 2],
            bytes[index + 3],
        ];
        let unit = if little {
            u32::from_le_bytes(chunk)
        } else {
            u32::from_be_bytes(chunk)
        };
        let ch = if (0xD800..=0xDFFF).contains(&unit) {
            crate::jsonutil::lone_surrogate(unit as u16)
        } else {
            char::from_u32(unit).ok_or_else(|| Fail::diagnostic("UnicodeDecodeError", "utf-32"))?
        };
        text.push(ch);
        index += 4;
    }
    Ok(text)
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

fn normalize_macos(value: &Json) -> Result<Json, Fail> {
    let disabled = Json::object([("enabled", Json::Bool(false)), ("vps", Json::Null)]);
    if matches!(value, Json::Null) {
        return Ok(disabled);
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
    let enabled = enabled.clone();
    if matches!(vps, Json::Null) {
        return Ok(Json::object([("enabled", enabled), ("vps", Json::Null)]));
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
    if !printable(host, 1024) || !python_ip_address(host) {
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
    let port = *port;
    let host = canonical_ip(host).ok_or_else(|| Fail::value("invalid_macos_readonly"))?;
    Ok(Json::object([
        ("enabled", enabled),
        (
            "vps",
            Json::object([("host", Json::String(host)), ("port", Json::Int(port))]),
        ),
    ]))
}

fn canonical_ip(host: &str) -> Option<String> {
    if !printable(host, 1024) || !python_ip_address(host) {
        return None;
    }
    if let Some((addr, zone)) = host.split_once('%') {
        let ip: IpAddr = addr.parse().ok()?;
        return Some(format!("{ip}%{zone}"));
    }
    host.parse::<IpAddr>().ok().map(|ip| ip.to_string())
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
            ("ipv6-name", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[example.com]/\"}]}"),
            ("ipv6-bad", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[::gg]/\"}]}"),
            ("ipv6-v4", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[192.0.2.1]/\"}]}"),
            ("ipv6-future", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[v1.example]/\"}]}"),
            ("ipv6-future-bad", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://[v.example]/\"}]}"),
            ("ipv6-bare", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://::1/\"}]}"),
            ("ipv6-bare-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://::1:80/\"}]}"),
            ("double-port", b"{\"probes\":[{\"id\":\"a\",\"type\":\"http\",\"target\":\"http://example.com:1:2/\"}]}"),
            ("dns-v6", b"{\"probes\":[{\"id\":\"a\",\"type\":\"dns\",\"target\":\"::1\"}]}"),
            ("macos-zone", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"fe80::1%eth0\",\"port\":443}}}"),
            ("macos-zone-v4", b"{\"macos_readonly\":{\"enabled\":true,\"vps\":{\"host\":\"192.0.2.1%eth0\",\"port\":443}}}"),
            ("lone-surrogate", b"\"\\ud800\""),
            ("raw-control", b"{\"schema_version\":1,\"x\":\"\n\"}"),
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
        let encoded = encoded_configs();
        let encoded_start = cases.len();
        for (offset, (_name, bytes)) in encoded.iter().enumerate() {
            std::fs::write(root.join(format!("{}.json", encoded_start + offset)), bytes).unwrap();
        }
        // 30_000 containers fit in the 64 KiB cap. CPython 3.12 raises
        // RecursionError there; a newer macOS build still parses it and then
        // rejects the array. That depth is covered without comparing hosts.
        let mid_index = encoded_start + encoded.len();
        let mut mid = vec![b'['; 2_000];
        mid.extend(std::iter::repeat_n(b']', 2_000));
        std::fs::write(root.join(format!("{mid_index}.json")), mid).unwrap();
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
        for (offset, (name, _)) in encoded.iter().enumerate() {
            let file = format!("{}.json", encoded_start + offset);
            assert_eq!(outcome(&root.join(&file)), expected[&file], "{name}");
        }
        let mid_file = format!("{mid_index}.json");
        assert_eq!(
            outcome(&root.join(&mid_file)),
            expected[&mid_file],
            "nested arrays python still parses"
        );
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

    fn encoded_configs() -> Vec<(&'static str, Vec<u8>)> {
        let text = "{\"schema_version\":1}";
        let mut odd = utf16(text, true, false);
        odd.push(0);
        let mut utf8_bom = b"\xef\xbb\xbf".to_vec();
        utf8_bom.extend(text.as_bytes());
        vec![
            ("utf8-bom", utf8_bom),
            ("utf16-le", utf16(text, true, false)),
            ("utf16-be", utf16(text, false, false)),
            ("utf16-bom", utf16(text, true, true)),
            ("utf16-be-bom", utf16(text, false, true)),
            ("utf32-le", utf32(text, true, false)),
            ("utf32-be", utf32(text, false, false)),
            ("utf32-bom", utf32(text, true, true)),
            ("utf32-be-bom", utf32(text, false, true)),
            ("utf16-odd", odd),
            ("utf16-dup", utf16("{\"a\":1,\"a\":2}", true, true)),
            (
                "utf16-surrogate",
                utf16_units(&[u16::from(b'"'), 0xD800, u16::from(b'"')], true),
            ),
            (
                "utf16-surrogate-text",
                utf16_units(&[u16::from(b'{'), 0xD800], true),
            ),
        ]
    }

    fn utf16_units(units: &[u16], little: bool) -> Vec<u8> {
        let mut out = Vec::new();
        for unit in units {
            out.extend_from_slice(&if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        out
    }

    fn utf16(text: &str, little: bool, bom: bool) -> Vec<u8> {
        let mut out = Vec::new();
        if bom {
            out.extend_from_slice(if little { &[0xFF, 0xFE] } else { &[0xFE, 0xFF] });
        }
        for unit in text.encode_utf16() {
            out.extend_from_slice(&if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        out
    }

    fn utf32(text: &str, little: bool, bom: bool) -> Vec<u8> {
        let mut out = Vec::new();
        if bom {
            out.extend_from_slice(if little {
                &[0xFF, 0xFE, 0x00, 0x00]
            } else {
                &[0x00, 0x00, 0xFE, 0xFF]
            });
        }
        for ch in text.chars() {
            let unit = ch as u32;
            out.extend_from_slice(&if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        out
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
