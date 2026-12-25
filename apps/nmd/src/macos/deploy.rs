//! Publish launchd files only at the two fixed locations. The checkout
//! prepares data as its owner. Elevation runs system utilities, never Cargo
//! or an executable in a user-controlled directory.
use super::{cli, control, installed, plist, prepare, settings};
use crate::{
    desktop::fingerprint,
    jsonutil::{object_get, Json},
    lifecycle, managed,
    output::Fail,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;
const FOREIGN: &str = "daemon_file_not_owned";
const INVALID: &str = "daemon_invalid_receipt";
const ROOT: &str = "/Library/LaunchDaemons/io.github.zzzhty.nmd-daemon.plist";
type Result<T> = std::result::Result<T, &'static str>;

fn paths() -> (PathBuf, PathBuf) {
    (
        PathBuf::from(ROOT),
        managed::home_dir()
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", plist::LABEL)),
    )
}
fn owned(path: &Path, uid: u32, expected: &Value) -> Result<bool> {
    let m = match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        other => other.map_err(|_| FOREIGN)?,
    };
    if !m.is_file()
        || m.uid() != uid
        || m.nlink() != 1
        || m.mode() & 0o022 != 0
        || expected["size"] != m.len()
        || fingerprint(&fs::read(path).map_err(|_| FOREIGN)?) != *expected
    {
        return Err(FOREIGN);
    }
    Ok(true)
}
fn staged(dir: &Path, data: &[u8], mode: u32) -> Result<NamedTempFile> {
    let write = || -> io::Result<NamedTempFile> {
        let mut file = NamedTempFile::new_in(dir)?;
        file.write_all(data)?;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(mode))?;
        file.as_file().sync_all()?;
        Ok(file)
    };
    write().map_err(|_| "daemon_stage_failed")
}

fn sudo(tool: &str, args: &[&str]) -> Result<()> {
    if Command::new("/usr/bin/sudo")
        .args(["--", tool])
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
    {
        Ok(())
    } else {
        Err("daemon_helper_failed")
    }
}
fn publish(data: &[u8], target: &str, mode: &str) -> Result<()> {
    let file = staged(&std::env::temp_dir(), data, 0o600)?;
    sudo(
        "/usr/bin/install",
        &[
            "-S",
            "-o",
            "root",
            "-g",
            "wheel",
            "-m",
            mode,
            file.path().to_str().ok_or("daemon_stage_failed")?,
            target,
        ],
    )?;
    if !owned(Path::new(target), 0, &fingerprint(data))? {
        return Err("daemon_stage_failed");
    }
    Ok(())
}
fn stopped() -> Result<()> {
    let out = Command::new("/bin/launchctl")
        .args(["print", &format!("system/{}", plist::LABEL)])
        .output()
        .map_err(|_| "launchctl_unavailable")?;
    let detail = String::from_utf8_lossy(&out.stderr);
    if out.status.success()
        || !["Could not find service", "No such process", "not loaded"]
            .iter()
            .any(|s| detail.contains(s))
    {
        return Err("installed_binary_update_requires_stop");
    }
    Ok(())
}
fn source(root: &Path) -> Result<Vec<u8>> {
    let exe = std::env::current_exe().map_err(|_| "installed_binary_missing")?;
    if !["release", "debug"]
        .iter()
        .any(|profile| exe == root.join("apps/nmd/target").join(profile).join("nmd"))
        || managed::version_text(root).ok().as_deref() != Some(env!("NMD_BUILD_REVISION"))
    {
        return Err("installed_binary_stale");
    }
    let meta = exe
        .symlink_metadata()
        .map_err(|_| "installed_binary_missing")?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.mode() & 0o022 != 0
        || Some(meta.uid()) != crate::output::current_euid()
    {
        return Err("installed_binary_untrusted");
    }
    let data = fs::read(exe).map_err(|_| "installed_binary_missing")?;
    let marker = concat!("NMD_BUILD_REVISION=", env!("NMD_BUILD_REVISION"), ";").as_bytes();
    if !data.windows(marker.len()).any(|w| w == marker) {
        return Err("installed_binary_stale");
    }
    Ok(data)
}
fn binary_parent() -> Result<()> {
    let dir = plist::installed_daemon_path().parent().unwrap();
    if !dir.try_exists().map_err(|_| "installed_binary_untrusted")? {
        plist::ancestors_trusted(&installed::ancestor_metas(dir)?)?;
        sudo("/bin/mkdir", &["-m", "755", dir.to_str().unwrap()])?;
    }
    plist::ancestors_trusted(&installed::ancestor_metas(plist::installed_daemon_path())?)
}
fn install(root: &Path, receipt: &Value, uid: u32) -> Result<Value> {
    let config = cli::config_path(root);
    if !config.is_file() {
        return Err("daemon_config_missing");
    }
    let doc = settings::load(&config)?;
    let takeover = prepare::takeover_config(&doc)?;
    if object_get(takeover, "on_boot") == Some(&Json::Bool(true)) {
        return Err("rust_daemon_on_boot_unsupported");
    }
    if prepare::inputs(object_get(takeover, "inputs").ok_or("invalid_inputs")?)?.server
        == prepare::PLACEHOLDER
    {
        return Err("placeholder_inputs");
    }
    let state = match object_get(takeover, "state_dir").and_then(Json::as_str) {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(lifecycle::setting_get(root, "stateDir").map_err(|_| INVALID)?),
    };
    let (system, user) = paths();
    let binary = plist::installed_daemon_path();
    let root_data = plist::root_plist_text(binary, &config, &state, root)?;
    let user_data = plist::user_plist_text(binary, &config, root)?;
    let root_fp = fingerprint(root_data.as_bytes());
    let user_fp = fingerprint(user_data.as_bytes());
    plist::ancestors_trusted(&installed::ancestor_metas(&system)?)?;
    let existed = owned(&system, 0, &root_fp)?;
    owned(&user, uid, &receipt["files"]["user_plist"])?;
    let data = source(root)?;
    let previous = match binary.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        _ => {
            installed::verify_installed(binary)?;
            Some(fs::read(binary).map_err(|_| "installed_binary_untrusted")?)
        }
    };
    let changed = previous.as_deref() != Some(data.as_slice());
    if changed {
        stopped()?;
    }
    let dir = user.parent().unwrap();
    fs::create_dir_all(dir).map_err(|_| "daemon_stage_failed")?;
    let agent = staged(dir, user_data.as_bytes(), 0o644)?;
    binary_parent()?;
    if settings::load(&config)? != doc {
        return Err("config_changed");
    }
    if changed {
        stopped()?;
    }
    let setup = || -> Result<()> {
        if changed {
            publish(&data, plist::INSTALLED_DAEMON, "755")?;
        }
        installed::verify_installed(binary)?;
        if !existed {
            publish(root_data.as_bytes(), ROOT, "644")?;
        }
        if settings::load(&config)? != doc {
            return Err("config_changed");
        }
        control::launchctl(&["bootstrap", "system", ROOT])?;
        Ok(())
    };
    if let Err(e) = setup() {
        if !existed && owned(&system, 0, &root_fp)? {
            sudo("/bin/rm", &[ROOT])?;
        }
        if changed && owned(binary, 0, &fingerprint(&data))? {
            stopped()?;
            if let Some(old) = previous {
                publish(&old, plist::INSTALLED_DAEMON, "755")?;
            } else {
                sudo("/bin/rm", &[plist::INSTALLED_DAEMON])?;
            }
        }
        return Err(e);
    }
    owned(&user, uid, &receipt["files"]["user_plist"])?;
    agent.persist(&user).map_err(|_| "daemon_stage_failed")?;
    let new = json!({"version":1,"root":root,"paths":{"root_plist":system,"user_plist":user},"files":{"root_plist":root_fp,"user_plist":user_fp}});
    lifecycle::setting_set(root, "daemonReceipt", &new.to_string())
        .map_err(|_| "daemon_receipt_write_failed")?;
    lifecycle::setting_set(root, "daemonInstalled", "true")
        .map_err(|_| "daemon_receipt_write_failed")?;
    Ok(
        json!({"result":"daemon_installed","root_plist":system,"user_plist":user,"note":"root 已 bootstrap；user agent 下次登录生效"}),
    )
}
fn uninstall(root: &Path, receipt: &Value, uid: u32) -> Result<Value> {
    if receipt.is_null() {
        return Ok(json!({"result":"not_installed"}));
    }
    let (system, user) = paths();
    let files = &receipt["files"];
    plist::ancestors_trusted(&installed::ancestor_metas(&system)?)?;
    owned(&system, 0, &files["root_plist"])?;
    owned(&user, uid, &files["user_plist"])?;
    if let Err(reply) = control::rollback_ready(cli::rpc("takeover.stop", 80000)) {
        return Ok(reply);
    }
    control::launchctl(&["bootout", &format!("system/{}", plist::LABEL)])?;
    if owned(&system, 0, &files["root_plist"])? {
        sudo("/bin/rm", &[ROOT])?;
    }
    let _ = Command::new("/bin/launchctl")
        .args(["bootout", &format!("gui/{uid}/{}", plist::LABEL)])
        .output();
    if owned(&user, uid, &files["user_plist"])? {
        fs::remove_file(user).map_err(|_| FOREIGN)?;
    }
    lifecycle::setting_set(root, "daemonReceipt", "").map_err(|_| "daemon_receipt_write_failed")?;
    lifecycle::setting_set(root, "daemonInstalled", "false")
        .map_err(|_| "daemon_receipt_write_failed")?;
    Ok(json!({"result":"daemon_uninstalled"}))
}

/// The validated receipt, or null when nothing is installed.
fn recorded(root: &Path) -> Result<Value> {
    let (system, user) = paths();
    crate::scope_install::plain_path(&user).map_err(|_| FOREIGN)?;
    if cli::receipt(root)?.is_none() {
        return Ok(Value::Null);
    }
    let raw = lifecycle::setting_get(root, "daemonReceipt").map_err(|_| INVALID)?;
    let data: Value = serde_json::from_str(&raw).map_err(|_| INVALID)?;
    if data["root"] != json!(root)
        || data["paths"]["root_plist"] != json!(system)
        || data["paths"]["user_plist"] != json!(user)
    {
        return Err(INVALID);
    }
    Ok(data)
}
pub(super) fn user_plist_path() -> PathBuf {
    paths().1
}
/// The user plist, only while it is still the file this installation wrote.
pub(super) fn owned_user_plist(root: &Path) -> Result<PathBuf> {
    let uid = crate::output::current_euid().ok_or("not_authorized")?;
    let path = user_plist_path();
    if !owned(&path, uid, &recorded(root)?["files"]["user_plist"])? {
        return Err(FOREIGN);
    }
    Ok(path)
}
fn run_locked(root: &Path, remove: bool) -> Result<Value> {
    let uid = crate::output::current_euid()
        .filter(|u| *u != 0)
        .ok_or("not_authorized")?;
    let receipt = recorded(root)?;
    if remove {
        uninstall(root, &receipt, uid)
    } else {
        install(root, &receipt, uid)
    }
}
pub(super) fn run(root: &Path, remove: bool) -> i32 {
    let locked = || -> std::result::Result<_, Fail> {
        managed::require_managed(root, "macos")?;
        let _guard = lifecycle::lock(&root.join(".git/nmd.lock"))?;
        Ok(run_locked(root, remove))
    };
    match locked() {
        Err(e) => e.render(),
        Ok(Ok(v)) => control::emit(v),
        Ok(Err(reason @ ("daemon_config_missing" | "rust_daemon_on_boot_unsupported"))) => {
            let hint = if reason == "daemon_config_missing" {
                cli::config_path(root).display().to_string()
            } else {
                "安装时须关闭开机接管。请保留原守护，先按 macOS 常驻接管说明准备迁移和恢复。"
                    .to_string()
            };
            crate::output::write_stderr(&format!("{}\n", json!({"error":reason,"hint":hint})));
            1
        }
        Ok(Err(reason)) => control::error(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foreign_plists_are_never_claimed_or_removed() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("fixture.plist");
        let uid = crate::output::current_euid().unwrap();
        let fp = fingerprint(b"owned");
        assert_eq!(owned(&path, uid, &fp), Ok(false));
        fs::write(&path, b"owned").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(owned(&path, uid, &fp), Ok(true));
        assert_eq!(owned(&path, uid, &Value::Null), Err(FOREIGN));
        assert_eq!(owned(&path, uid + 1, &fp), Err(FOREIGN));
        fs::write(&path, b"other").unwrap();
        assert_eq!(owned(&path, uid, &fp), Err(FOREIGN));
        let link = temp.path().join("link");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert_eq!(owned(&link, uid, &fingerprint(b"other")), Err(FOREIGN));
        assert_eq!(fs::read(path).unwrap(), b"other");
    }
}
