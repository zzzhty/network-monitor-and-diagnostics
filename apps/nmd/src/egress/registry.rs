//! Pin the private directory across reads, writer lock and atomic replacement.
use crate::{jsonutil, snapshot};
use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub(super) type Result<T> = std::result::Result<T, &'static str>;
pub(super) const MAX: usize = 2 * 1024 * 1024;
pub(super) const FAILED: &str = "auto_cycle_failed";
pub(super) const BUSY: &str = "source_operation_busy";
pub(super) const STALE: &str = "auto_decision_stale";
const UNSAFE: &str = "unsafe_private_file";
const FLAGS: i32 = libc::O_NOFOLLOW | libc::O_NONBLOCK;

pub(super) struct Registry(Option<snapshot::OwnedFd>);

// A concurrent fork can keep a copy of an open file description until exec.
// Release flock at the end of the transaction even when such a copy exists.
struct Writer(File);

impl Drop for Writer {
    fn drop(&mut self) {
        unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
    }
}

impl Registry {
    pub fn open(directory: &Path, scripts: &Path, create: bool) -> Result<Self> {
        if !directory.is_absolute()
            || scripts
                .parent()
                .is_none_or(|root| directory.starts_with(root))
        {
            return Err("unsafe_source_directory");
        }
        snapshot::open_dir_fd(directory, create)
            .map(Self)
            .map_err(|_| "unsafe_source_directory")
    }

    pub fn dir(&self) -> Result<PathBuf> {
        let fd = self.0.as_ref().ok_or(STALE)?;
        Ok(PathBuf::from(format!("/proc/self/fd/{}", fd.raw())))
    }

    pub fn load(&self) -> Result<Value> {
        Ok(self.read(false)?.0.unwrap_or_else(empty))
    }

    // Only the privileged renderer may read the invoking user's registry.
    // New files and edit locks always require the effective uid.
    pub fn deployment_data(directory: &Path, root: &Path) -> Result<Value> {
        if !directory.is_absolute() || directory.starts_with(root) {
            return Err("unsafe_source_directory");
        }
        let uid = unsafe { libc::geteuid() };
        let caller = if uid == 0 {
            std::env::var("SUDO_UID")
                .or_else(|_| std::env::var("PKEXEC_UID"))
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(uid)
        } else {
            uid
        };
        let owner = if caller != uid
            && directory
                .symlink_metadata()
                .is_ok_and(|m| m.uid() == caller)
        {
            caller
        } else {
            uid
        };
        let store = Self(
            snapshot::open_owned_dir(directory, false, owner)
                .map_err(|_| "unsafe_source_directory")?,
        );
        store.read_owned(false, owner)?.0.ok_or(FAILED)
    }

    pub fn read(&self, allow_legacy_labels: bool) -> Result<(Option<Value>, bool)> {
        self.read_owned(allow_legacy_labels, unsafe { libc::geteuid() })
    }
    fn read_owned(&self, allow_legacy_labels: bool, owner: u32) -> Result<(Option<Value>, bool)> {
        if self.0.is_none() {
            return Ok((None, false));
        }
        let Some(mut file) = open_owned_file(&self.dir()?.join("sources.json"), owner)? else {
            return Ok((None, false));
        };
        let mut bytes = Vec::new();
        (&mut file)
            .take(MAX as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| FAILED)?;
        if bytes.len() > MAX {
            return Err("input_too_large");
        }
        // Historical JSON permits an unpaired UTF-16 unit in a provider label.
        // Only read-only reports may use the reversible jsonutil representation.
        // Never rewrite private data through this compatibility view.
        let (data, legacy): (Value, bool) = match serde_json::from_slice(&bytes) {
            Ok(value) => (value, false),
            Err(_) if allow_legacy_labels => {
                let raw = std::str::from_utf8(&bytes).map_err(|_| FAILED)?;
                if raw.chars().any(is_surrogate_marker)
                    || raw.as_bytes().windows(4).any(|w| {
                        w.starts_with(b"\\u")
                            && matches!(w[2], b'e' | b'E')
                            && matches!(w[3], b'0'..=b'7')
                    })
                {
                    return Err(FAILED);
                }
                let parsed = jsonutil::parse_json(raw, false).map_err(|_| FAILED)?;
                let text = jsonutil::dumps(&parsed, None).map_err(|_| FAILED)?;
                if !text.chars().any(is_surrogate_marker) {
                    return Err(FAILED);
                }
                (serde_json::from_str(&text).map_err(|_| FAILED)?, true)
            }
            Err(_) => return Err(FAILED),
        };
        if data["schema_version"] != 1 || !data["cache"].is_object() {
            return Err("invalid_source_registry");
        }
        for (id, source) in data["sources"]
            .as_object()
            .ok_or("invalid_source_registry")?
        {
            if !identifier(id) {
                return Err("invalid_source_id");
            }
            validate_source(source)?;
        }
        super::policy::normalize(&data)?;
        Ok((Some(data), legacy))
    }

    // Re-read after flock. Manual and automatic selection use the same lock as
    // the existing CLI. Automatic updates must not upgrade old policy documents.
    pub fn edit(
        &self,
        manual: bool,
        update: impl FnOnce(&mut Value) -> Result<()>,
    ) -> Result<Value> {
        let dir = self.dir()?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(FLAGS)
            .open(dir.join(".lock"))
            .map_err(|_| "unsafe_source_lock")?;
        check_file(&lock).map_err(|_| "unsafe_source_lock")?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::WouldBlock {
                    BUSY
                } else {
                    FAILED
                },
            );
        }
        let _writer = Writer(lock);
        let mut value = self.load()?;
        if manual {
            if let Some(auto) = super::policy::normalize(&value)? {
                value["auto"] = auto;
            }
            if value.get("controller").is_none() {
                let mut bytes = [0u8; 32];
                File::open("/dev/urandom")
                    .and_then(|mut f| f.read_exact(&mut bytes))
                    .map_err(|_| FAILED)?;
                let secret: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                value["controller"] = json!({"url":"http://127.0.0.1:9090","secret":secret});
            }
        }
        update(&mut value)?;
        super::policy::normalize(&value)?;
        let bytes = encode(&value, Some(2))? + "\n";
        if bytes.len() > MAX {
            return Err("registry_too_large");
        }
        let path = dir.join("sources.json");
        if !manual && open_file(&path)?.is_none() {
            return Err(STALE);
        }
        write_private(&path, bytes.as_bytes())?;
        Ok(value)
    }
}

pub fn empty() -> Value {
    json!({"schema_version":1,"sources":{},"cache":{},"selected":null})
}

fn check_file(file: &File) -> Result<()> {
    check_owner(file, unsafe { libc::geteuid() })
}
fn check_owner(file: &File, owner: u32) -> Result<()> {
    let m = file.metadata().map_err(|_| UNSAFE)?;
    if !m.is_file() || m.nlink() != 1 || m.uid() != owner || m.mode() & 0o077 != 0 {
        return Err(UNSAFE);
    }
    Ok(())
}

fn open_file(path: &Path) -> Result<Option<File>> {
    open_owned_file(path, unsafe { libc::geteuid() })
}
fn open_owned_file(path: &Path, owner: u32) -> Result<Option<File>> {
    let file = match OpenOptions::new().read(true).custom_flags(FLAGS).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(FAILED),
    };
    check_owner(&file, owner)?;
    if file.metadata().map_err(|_| UNSAFE)?.len() > MAX as u64 {
        return Err(UNSAFE);
    }
    Ok(Some(file))
}

// Existing source IDs and policy signatures use sorted ASCII JSON with spaces.
pub fn encode(value: &Value, indent: Option<usize>) -> Result<String> {
    encode_view(value, indent, false)
}

pub fn is_surrogate_marker(c: char) -> bool {
    matches!(c, '\u{e000}'..='\u{e7ff}')
}

pub fn encode_view(value: &Value, indent: Option<usize>, legacy: bool) -> Result<String> {
    use std::fmt::Write;
    let parsed = jsonutil::parse_json(&value.to_string(), false).map_err(|_| FAILED)?;
    let text = jsonutil::dumps(&jsonutil::sort_keys(&parsed), indent).map_err(|_| FAILED)?;
    let mut escaped = String::new();
    for u in text.encode_utf16() {
        let u = if legacy && (0xe000..=0xe7ff).contains(&u) {
            u - 0x800
        } else {
            u
        };
        if u < 127 {
            escaped.push(u as u8 as char);
        } else {
            write!(escaped, "\\u{u:04x}").map_err(|_| FAILED)?;
        }
    }
    Ok(escaped)
}

pub fn identifier(id: &str) -> bool {
    id.len() <= 32
        && id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
pub fn node_name(source: &str, name: &str) -> bool {
    name.strip_prefix(&format!("nmd-{source}-"))
        .is_some_and(|s| {
            s.len() == 20
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}

fn tailnet(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => u32::from(v) >> 22 == 0x64400000 >> 22,
        IpAddr::V6(v) => v.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
    }
}

pub fn validate_display(display: &Value) -> Result<()> {
    let name = display.as_str().ok_or("invalid_channel_name")?;
    if name.trim().is_empty()
        || name.chars().count() > 128
        || name.bytes().any(|c| c.is_ascii_control())
    {
        return Err("invalid_channel_name");
    }
    Ok(())
}

pub fn validate_source(source: &Value) -> Result<()> {
    let fields = source.as_object().ok_or("invalid_source")?;
    if let Some(display) = fields.get("display_name") {
        validate_display(display)?;
    }
    let allowed: &[&str] = match source["kind"].as_str() {
        Some(kind @ ("tailnet" | "proxy")) => {
            let error = if kind == "tailnet" {
                "tailnet_requires_literal_tailnet_ip"
            } else {
                "proxy_requires_literal_non_tailnet_ip"
            };
            let ip = source["server"]
                .as_str()
                .and_then(|s| s.parse::<IpAddr>().ok())
                .ok_or(error)?;
            let addr = ip.to_canonical();
            let local = match addr {
                IpAddr::V4(v) => v.is_link_local(),
                IpAddr::V6(v) => v.is_unicast_link_local(),
            };
            if (kind == "tailnet" && !tailnet(ip))
                || (kind == "proxy"
                    && (tailnet(addr)
                        || local
                        || addr.is_loopback()
                        || addr.is_unspecified()
                        || addr.is_multicast()))
            {
                return Err(error);
            }
            if !matches!(source["port"].as_u64(), Some(1..=65535)) {
                return Err("invalid_proxy_port");
            }
            if fields.get("udp").is_some_and(|u| !u.is_boolean()) {
                return Err("invalid_proxy_udp");
            }
            for key in ["username", "password"] {
                if fields
                    .get(key)
                    .is_some_and(|v| v.as_str().is_none_or(|s| s.chars().count() > 4096))
                {
                    return Err("invalid_proxy_credential");
                }
            }
            &["server", "port", "username", "password", "udp"]
        }
        Some("subscription") => {
            let err = "subscription_requires_https_url";
            let url = source["url"].as_str().ok_or(err)?;
            let uri = url.parse::<ureq::http::Uri>().map_err(|_| err)?;
            if uri.scheme_str() != Some("https")
                || uri.host().is_none_or(str::is_empty)
                || uri.authority().is_none_or(|a| {
                    a.as_str().contains('@')
                        || a.as_str().trim_end_matches(':') != uri.host().unwrap_or("")
                            && uri.port_u16() != Some(443)
                })
                || url.contains('#')
                || url.bytes().any(|b| b <= 32 || b == 127)
            {
                return Err(err);
            }
            &["url"]
        }
        _ => return Err("unsupported_source_kind"),
    };
    if fields.keys().any(|k| {
        !matches!(k.as_str(), "kind" | "expected_egress_ip" | "display_name")
            && !allowed.contains(&k.as_str())
    }) {
        return Err("unsupported_source_field");
    }
    if !source["expected_egress_ip"].is_null()
        && source["expected_egress_ip"]
            .as_str()
            .is_none_or(|s| s.parse::<IpAddr>().is_err())
    {
        return Err("invalid_expected_egress_ip");
    }
    Ok(())
}

pub fn inventory(value: &Value) -> Result<std::collections::HashMap<&str, &str>> {
    let mut result = std::collections::HashMap::new();
    for id in value["sources"].as_object().ok_or(FAILED)?.keys() {
        let Some(cache) = value["cache"].get(id) else {
            continue;
        };
        let Some(nodes) = cache.as_object().ok_or(FAILED)?.get("nodes") else {
            continue;
        };
        for node in nodes.as_array().ok_or(FAILED)? {
            let name = node["name"].as_str().ok_or("invalid_cached_node")?;
            if !node_name(id, name)
                || node
                    .get("display")
                    .is_some_and(|d| d.as_str().is_none_or(|s| s.chars().count() > 512))
            {
                return Err("invalid_cached_node");
            }
            result.insert(name, id.as_str());
        }
    }
    Ok(result)
}

pub(super) fn input_file(path: &Path, private: bool) -> Result<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(FLAGS)
        .open(path)
        .map_err(|_| FAILED)?;
    let info = file.metadata().map_err(|_| FAILED)?;
    if private {
        check_file(&file)?;
    }
    if !info.is_file() || info.nlink() != 1 || info.len() > MAX as u64 {
        return Err(UNSAFE);
    }
    let mut bytes = Vec::new();
    file.take(MAX as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| FAILED)?;
    if bytes.len() > MAX {
        return Err("input_too_large");
    }
    Ok(bytes)
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or(FAILED)?;
    open_file(path)?;
    let mut out = tempfile::Builder::new()
        .prefix(".nmd-")
        .tempfile_in(dir)
        .map_err(|_| FAILED)?;
    out.write_all(bytes)
        .and_then(|_| out.as_file().sync_all())
        .map_err(|_| FAILED)?;
    out.persist(path).map_err(|_| FAILED)?;
    Ok(())
}
