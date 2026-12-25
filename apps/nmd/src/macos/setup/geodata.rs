//! Geodata is prepared only on explicit request. The preflight probe reads
//! metadata, while ensure also checks file contents under the directory lock.
use super::super::{profile, trust};
use super::*;
use crate::output::current_euid;
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::PathBuf,
};

pub(in crate::macos) const SITE: &str = "geosite.dat";
pub(in crate::macos) const IP: &str = "geoip.metadb";
pub(in crate::macos) const MAX: usize = 64 * 1024 * 1024;
const RELEASE: &str = "https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/";
type Needs = Vec<&'static str>;

pub(super) fn default_dir() -> PathBuf {
    crate::managed::home_dir().join(".config/mihomo")
}
pub(in crate::macos) fn needs(inputs: &Json, custom: &Json) -> Result<Needs> {
    let input = prepare::inputs(inputs)?;
    if input.server == prepare::PLACEHOLDER {
        return Err("placeholder_inputs");
    }
    let profile = profile::for_settings(custom, input.name).map_err(|_| "invalid_profile")?;
    Ok([("GEOSITE,", SITE), ("GEOIP,", IP)]
        .into_iter()
        .filter(|(prefix, _)| {
            profile
                .rules
                .iter()
                .any(|r| r.as_str().is_some_and(|s| s.starts_with(prefix)))
        })
        .map(|(_, name)| name)
        .collect())
}

pub(in crate::macos) fn candidates(dir: &Path, name: &str) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in dir.read_dir().map_err(|_| "unreadable")? {
        let entry = entry.map_err(|_| "unreadable")?;
        let folded = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if folded == name || (name == IP && matches!(folded.as_str(), "country.mmdb" | "geoip.db"))
        {
            paths.push(entry.path())
        }
    }
    Ok(paths)
}
pub(super) fn probe(dir: Option<&Path>, needed: &[&str]) -> Value {
    let Some(dir) = dir else {
        return json!({"status":"fail","reason":"geodata_dir_missing","missing":["geodata_dir"]});
    };
    let mut missing = Vec::new();
    let mut unknown = false;
    for &name in needed {
        let mut unreadable = false;
        let Ok(paths) = candidates(dir, name) else {
            unknown = true;
            continue;
        };
        let found = paths.iter().any(|p| {
            let Ok(meta) = p.symlink_metadata() else {
                unreadable = true;
                return false;
            };
            if !meta.is_file() || !(1..=MAX as u64).contains(&meta.len()) {
                return false;
            }
            if !access(p, libc::R_OK) {
                unreadable = true;
                return false;
            }
            true
        });
        if !found {
            if unreadable {
                unknown = true
            } else {
                missing.push(if name == SITE { SITE } else { "geoip" })
            }
        }
    }
    let (status, reason) = if !missing.is_empty() {
        ("fail", "geodata_missing")
    } else if unknown {
        ("unknown", "geodata_unreadable")
    } else {
        (
            "pass",
            if needed.is_empty() {
                "not_required"
            } else {
                "ok"
            },
        )
    };
    json!({"status":status,"reason":reason,"missing":missing})
}
pub(in crate::macos) fn valid(name: &str, data: &[u8]) -> bool {
    if !(32..=MAX).contains(&data.len()) {
        return false;
    }
    let header = data[..data.len().min(512)]
        .trim_ascii_start()
        .to_ascii_lowercase();
    if ["<html", "<!doctype", "<?xml", "{", "["]
        .iter()
        .any(|s| header.starts_with(s.as_bytes()))
    {
        return false;
    }
    const MARK: &[u8] = b"\xab\xcd\xefMaxMind.com";
    match name {
        SITE => data[0] == 10,
        IP => {
            data.len() >= 128
                && data[data.len().saturating_sub(131072)..]
                    .windows(MARK.len())
                    .any(|s| s == MARK)
        }
        _ => false,
    }
}
fn verified(name: &str, fetch: &mut impl FnMut(&str, usize) -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    let url = format!("{RELEASE}{name}");
    let mut attempt = || {
        let sum = fetch(&format!("{url}.sha256sum"), 256)?;
        let sum = sum.strip_suffix(b"\n").unwrap_or(&sum);
        let hash = sum
            .strip_suffix(format!("  {name}").as_bytes())
            .filter(|s| {
                s.len() == 64
                    && s.iter()
                        .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
            })
            .ok_or("checksum_rejected")?;
        let data = fetch(&url, MAX)?;
        if download::digest(&data).as_bytes() != hash {
            return Err("checksum_mismatch");
        }
        if !valid(name, &data) {
            return Err("format_rejected");
        }
        Ok(data)
    };
    for _ in 0..2 {
        match attempt() {
            Err(
                "timeout" | "connection_failed" | "truncated" | "http_unavailable"
                | "checksum_mismatch",
            ) => continue,
            result => return result,
        }
    }
    attempt()
}

fn lock(dir: &Path) -> Result<File> {
    if !dir.is_absolute() {
        return Err("invalid_geodata_dir");
    }
    if dir.is_symlink() {
        return Err("symlink");
    }
    trust::assert_private_ancestors(dir, &trust::RealFs, trust::default_aliases()).map_err(
        |e| match e.code.as_str() {
            "unsafe_path_symlink" => "unsafe_path_symlink",
            "unsafe_path_parent" => "unsafe_path_parent",
            _ => "invalid_geodata_dir",
        },
    )?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| "io_error")?;
    let path = dir.join(".nmd-geodata.lock");
    settings::trusted_path(dir)?;
    let meta = dir.symlink_metadata().map_err(|_| "unreadable")?;
    if !meta.is_dir() || Some(meta.uid()) != current_euid() {
        return Err("foreign_owner");
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| {
            if e.raw_os_error() == Some(libc::ELOOP) {
                "symlink"
            } else {
                "lock_failed"
            }
        })?;
    let meta = file.metadata().map_err(|_| "lock_failed")?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err("symlink");
    }
    if Some(meta.uid()) != current_euid() {
        return Err("foreign_owner");
    }
    file.lock().map_err(|_| "lock_failed")?;
    Ok(file)
}

struct Pending {
    path: PathBuf,
    original: Option<fs::Metadata>,
}
fn inspect(dir: &Path, name: &str) -> Result<Option<Pending>> {
    let mut target = Pending {
        path: dir.join(name),
        original: None,
    };
    let mut problem = None;
    for path in candidates(dir, name)? {
        let meta = path.symlink_metadata().map_err(|_| "unreadable")?;
        if !meta.is_file() {
            problem = Some("symlink");
            continue;
        }
        if (1..=MAX as u64).contains(&meta.len()) {
            let file = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(&path)
                .map_err(|_| "unreadable")?;
            let info = file.metadata().map_err(|_| "unreadable")?;
            if !info.is_file() || meta.ino() != info.ino() || meta.dev() != info.dev() {
                return Err("unreadable");
            }
            let mut buf = Vec::new();
            file.take(MAX as u64 + 1)
                .read_to_end(&mut buf)
                .map_err(|_| "unreadable")?;
            if buf.len() as u64 != meta.len() {
                return Err("unreadable");
            }
            if valid(name, &buf) {
                return Ok(None);
            }
        }
        if Some(meta.uid()) != current_euid() {
            problem = Some("foreign_owner");
            continue;
        }
        target = Pending {
            path,
            original: Some(meta),
        };
    }
    if let Some(e) = problem.filter(|_| target.original.is_none()) {
        return Err(e);
    }
    Ok(Some(target))
}
fn promote(dir: &Path, target: Pending, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| "io_error")?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| "io_error")?;
    settings::trusted_path(dir)?;
    if let Some(old) = target.original {
        let new = target.path.symlink_metadata().map_err(|_| "unreadable")?;
        if !new.is_file() {
            return Err("symlink");
        }
        if Some(new.uid()) != current_euid() {
            return Err("foreign_owner");
        }
        if (old.dev(), old.ino(), old.ctime(), old.ctime_nsec())
            != (new.dev(), new.ino(), new.ctime(), new.ctime_nsec())
        {
            return Err("io_error");
        }
        tmp.persist(target.path).map_err(|_| "io_error")?;
    } else {
        tmp.persist_noclobber(target.path).map_err(|_| "io_error")?;
    }
    Ok(())
}
pub(in crate::macos) fn ensure(
    dir: &Path,
    needs: Result<Needs>,
    mut fetch: impl FnMut(&str, usize) -> Result<Vec<u8>>,
) -> Value {
    let mut present = Vec::new();
    let mut downloaded = Vec::new();
    let mut directory = None;
    let mut result = (|| {
        let needed = needs.as_ref().map_err(|e| *e)?;
        if needed.is_empty() {
            return Ok(());
        }
        let _lock = lock(dir)?;
        directory = Some(dir);
        let mut pending = vec![];
        for &name in needed {
            match inspect(dir, name)? {
                Some(target) => pending.push((name, target)),
                None => present.push(name),
            }
        }
        for (name, target) in pending {
            promote(dir, target, &verified(name, &mut fetch)?)?;
            downloaded.push(name);
            present.push(name);
        }
        Ok(())
    })();
    let needed = needs.unwrap_or_default();
    let check = directory.map(|d| probe(Some(d), &needed));
    if let Some(p) = &check {
        if p["status"] != "pass" && result.is_ok() {
            result = Err(if p["status"] == "unknown" {
                "geodata_unreadable"
            } else {
                "geodata_missing"
            })
        }
    }
    let mut body = json!({"schema_version":1,"kind":"macos_geodata_ensure","ok":result.is_ok(),"result":if result.is_ok(){"pass"}else{"fail"},"reason":result.err(),"directory":directory,"needed":needed,"present":present,"downloaded":downloaded});
    if let Some(p) = check {
        body["preflight_geodata"] = p["status"].clone()
    }
    body
}
pub(super) fn prepare_daemon(root: &Path) -> Value {
    ensure(&default_dir(), installed(root), download::fetch)
}
fn installed(root: &Path) -> Result<Needs> {
    let doc = super::config(root)?;
    let takeover = prepare::takeover_config(&doc)?;
    needs(
        get(takeover, "inputs").ok_or("invalid_inputs")?,
        get(takeover, "profile").unwrap_or(&Json::Null),
    )
}
fn options(args: &[&str]) -> Result<(PathBuf, Option<Json>, Json)> {
    let (mut dir, mut inputs, mut custom) = (default_dir(), None, Json::Null);
    for pair in args.chunks(2) {
        match pair {
            ["--geodata-dir", path] => dir = PathBuf::from(path),
            ["--inputs", file] => inputs = Some(cli::trusted_json(file)?),
            ["--profile", file] => custom = cli::trusted_json(file)?,
            _ => return Err("invalid_arguments"),
        }
    }
    if let Some(i) = &inputs {
        prepare::inputs(i)?;
    } else if custom != Json::Null {
        return Err("inputs_required");
    }
    Ok((dir, inputs, custom))
}
pub(super) fn run(root: &Path, args: &[&str], help: &str) -> i32 {
    let ["ensure", args @ ..] = args else {
        write_stderr(help);
        return 2;
    };
    let (dir, inputs, custom) = match options(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            write_stderr(help);
            return emit(
                json!({"schema_version":1,"kind":"macos_geodata_ensure","result":"fail","ok":false,"reason":e}),
                2,
                true,
            );
        }
    };
    let required = match inputs {
        Some(i) => needs(&i, &custom),
        None => installed(root),
    };
    let body = ensure(&dir, required, download::fetch);
    let code = i32::from(body["ok"] != true);
    emit(body, code, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checksum_failure_preserves_alias_and_symlink_stops_all_fetches() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("GeoSITE.dat");
        fs::write(&path, "bad").unwrap();
        let link = dir.path().join("Country.mmdb");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert_eq!(
            ensure(dir.path(), Ok(vec![SITE, IP]), |_, _| panic!())["reason"],
            "symlink"
        );
        fs::remove_file(link).unwrap();
        let mut attempts = 0;
        let report = ensure(dir.path(), Ok(vec![SITE]), |url, _| {
            attempts += 1;
            if url.ends_with(".sha256sum") {
                Ok(format!("{}  {SITE}\n", "0".repeat(64)).into_bytes())
            } else {
                Ok(vec![10; 64])
            }
        });
        assert_eq!(attempts, 6);
        assert_eq!(report["reason"], "checksum_mismatch");
        assert_eq!(fs::read(path).unwrap(), b"bad");
    }
    #[test]
    fn parallel_ensure_downloads_only_once_and_preserves_existing_mmdb() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let mut mmdb = vec![0; 128];
        mmdb.extend_from_slice(b"\xab\xcd\xefMaxMind.com");
        fs::write(dir.join("geoip.db"), &mmdb).unwrap();
        let once = || {
            ensure(dir, Ok(vec![SITE, IP]), |url, _| {
                let bytes = vec![10; 64];
                if url.ends_with(".sha256sum") {
                    Ok(format!("{}  {SITE}\n", download::digest(&bytes)).into_bytes())
                } else {
                    Ok(bytes)
                }
            })
        };
        std::thread::scope(|scope| {
            let a = scope.spawn(once);
            let b = once();
            let a = a.join().unwrap();
            assert_eq!(a["ok"], true, "{a}");
            assert_eq!(b["ok"], true, "{b}");
            assert_ne!(a["downloaded"], b["downloaded"]);
        });
        assert_eq!(fs::read(dir.join("geoip.db")).unwrap(), mmdb);
        assert_eq!(dir.join(SITE).metadata().unwrap().mode() & 0o777, 0o600);
    }
}
