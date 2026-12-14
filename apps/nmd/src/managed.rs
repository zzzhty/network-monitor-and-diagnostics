//! `version` and the install-state reads it shares with diagnostics.
//!
//! Linux and Windows call `managed()` before printing the revision. macOS and
//! any other platform print `git rev-parse HEAD` and do not write `pendingApply`.
//! Extra arguments are not handled here; the router leaves them on Python.

use crate::capabilities::host_platform;
use crate::checkout::canonical;
use crate::output::{display_path, spawn_error, Channel, Fail};
#[cfg(unix)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn version_at(root: &Path) -> i32 {
    match version_text(root) {
        Ok(hash) => crate::output::print_line(&hash),
        Err(err) => err.render(),
    }
}

pub fn version_text(root: &Path) -> Result<String, Fail> {
    version_for(root, host_platform())
}

pub fn version_for(root: &Path, platform: &str) -> Result<String, Fail> {
    let root = canonical(root);
    if platform == "linux" || platform == "windows" {
        ensure_managed(&root, platform)?;
    }
    git_rev_parse_head(&root)
}

pub fn home_matches(root: &Path) -> Result<bool, Fail> {
    managed_home(&canonical(root), Channel::Diag)
}

pub fn linux_scope(root: &Path) -> Result<String, Fail> {
    scope_of(&canonical(root), Channel::Diag, "linux")
}

pub fn require_monitor_uid() -> Result<(), Fail> {
    linux_monitor_uid()
}

pub fn read_setting(root: &Path, key: &str) -> Result<String, Fail> {
    git_config_get(&canonical(root), key, Channel::Diag)
}

pub fn checkout_owner_is_caller(root: &Path) -> bool {
    #[cfg(unix)]
    {
        let Ok(meta) = fs::metadata(root) else {
            return false;
        };
        use std::os::unix::fs::MetadataExt;
        crate::output::current_euid() == Some(meta.uid())
    }
    #[cfg(not(unix))]
    {
        let _ = root;
        false
    }
}

pub fn pkexec_ready() -> bool {
    #[cfg(unix)]
    {
        let Ok(path) = std::ffi::CString::new("/usr/bin/pkexec") else {
            return false;
        };
        unsafe { libc::access(path.as_ptr(), libc::X_OK) == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub fn prepare_state_dir(root: &Path) -> Result<PathBuf, Fail> {
    let root = canonical(root);
    let platform = host_platform();
    if platform == "linux" && managed_home(&root, Channel::Diag)? {
        let scope = scope_of(&root, Channel::Diag, platform)?;
        if scope == "system" {
            linux_monitor_uid()?;
        }
        let state = git_config_get(&root, "stateDir", Channel::Diag)?;
        return Ok(PathBuf::from(state));
    }
    if platform == "windows" && managed_home(&root, Channel::Diag)? {
        let state = git_config_get(&root, "stateDir", Channel::Diag)?;
        return Ok(PathBuf::from(state));
    }
    #[cfg(target_os = "macos")]
    return Ok(macos_state_dir(&root, home_matches(&root)?));
    #[cfg(not(target_os = "macos"))]
    Ok(default_state_dir())
}

#[cfg(target_os = "macos")]
pub(crate) fn macos_state_dir(root: &Path, installed: bool) -> PathBuf {
    let preferred = if installed {
        let setting = |key| {
            read_setting(root, key)
                .ok()
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        setting("configDir")
            .and_then(|dir| crate::macos::settings::load(&dir.join("daemon.json")).ok())
            .and_then(|doc| {
                use crate::jsonutil::{object_get, Json};
                object_get(object_get(&doc, "takeover")?, "state_dir")
                    .and_then(Json::as_str)
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            })
            .or_else(|| setting("stateDir"))
            .unwrap_or_else(default_state_dir)
    } else {
        default_state_dir()
    };
    // Do not mask an unsafe path or missing user database with an empty snapshot.
    if fs::symlink_metadata(&preferred).is_ok_and(|m| m.is_dir()) {
        if let Ok(user) = crate::macos::collector_state_dir(&preferred) {
            if user != preferred && user.join("monitor.sqlite3").is_file() {
                return user;
            }
        }
    }
    preferred
}

fn ensure_managed(root: &Path, platform: &str) -> Result<(), Fail> {
    if !managed_home(root, Channel::Version)? {
        return Err(Fail::Message(unmanaged_message(platform)));
    }
    let scope = scope_of(root, Channel::Version, platform)?;
    enforce_owner(root, &scope)
}

#[cfg(unix)]
pub(crate) fn require_managed(root: &Path, platform: &str) -> Result<(), Fail> {
    ensure_managed(root, platform)
}

#[cfg(unix)]
pub(crate) fn scope_name(root: &Path, platform: &str) -> Result<String, Fail> {
    scope_of(root, Channel::Version, platform)
}

#[cfg(unix)]
pub(crate) fn recorded_home(root: &Path) -> Result<bool, Fail> {
    managed_home(root, Channel::Version)
}

#[cfg(unix)]
fn enforce_owner(root: &Path, scope: &str) -> Result<(), Fail> {
    let uid = file_uid(root)?;
    if scope == "system" && uid != 0 {
        return Err(Fail::Message("系统安装代码必须由 root 拥有。".into()));
    }
    if scope == "system" {
        trusted_system_checkout(root)?;
    }
    if let Some(euid) = crate::output::current_euid() {
        if uid != euid {
            let message = if scope == "system" {
                "系统安装管理需管理员显式运行 sudo /opt/nmd/nmd；个人安装不加 sudo。"
            } else {
                "请以个人安装目录的所属用户运行 nmd，不要在外层加 sudo。"
            };
            return Err(Fail::Message(message.into()));
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn enforce_owner(_root: &Path, _scope: &str) -> Result<(), Fail> {
    Ok(())
}

fn unmanaged_message(platform: &str) -> String {
    if platform == "windows" {
        "当前是源码仓库。请先运行 install.ps1，再通过新终端里的 nmd 管理安装。".into()
    } else {
        "当前是源码仓库。请先运行 ./install.sh，再通过 PATH 中的 nmd 管理安装。".into()
    }
}

fn managed_home(root: &Path, channel: Channel) -> Result<bool, Fail> {
    if !root.join(".git").is_dir() {
        return Ok(false);
    }
    Ok(git_config_get(root, "home", channel)? == display_path(root))
}

fn scope_of(root: &Path, channel: Channel, platform: &str) -> Result<String, Fail> {
    let scope = git_config_get(root, "scope", channel)?;
    if scope != "user" && scope != "system" {
        return Err(Fail::Message(
            "旧安装未记录 scope；请显式运行 nmd adopt --user 或 --system，不能通过 sudo 推断。"
                .into(),
        ));
    }
    if platform == "windows" && scope == "system" {
        return Err(Fail::Message(
            "Windows 只支持当前用户安装；系统范围仍仅限 Linux。".into(),
        ));
    }
    if scope == "system" && display_path(root) != "/opt/nmd" {
        return Err(Fail::Message(
            "系统安装必须位于 /opt/nmd；不能通过移动目录或改 scope 切换。".into(),
        ));
    }
    for (key, expected) in [
        ("configDir", "/etc/nmd"),
        ("stateDir", "/var/lib/nmd-monitor"),
    ] {
        let value = git_config_get(root, key, channel)?;
        if value.is_empty() || !is_absolute_setting(&value) {
            return Err(Fail::Message(
                "安装路径记录不完整；请显式 adopt 修复，不能猜测新位置。".into(),
            ));
        }
        if scope == "system" && trim_slash(&value) != expected {
            return Err(Fail::Message(
                "系统安装配置/状态路径必须为 /etc/nmd 和 /var/lib/nmd-monitor。".into(),
            ));
        }
    }
    Ok(scope)
}

fn trim_slash(value: &str) -> &str {
    if value.len() > 1 {
        value.trim_end_matches(['/', '\\'])
    } else {
        value
    }
}

fn is_absolute_setting(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    #[cfg(windows)]
    {
        let bytes = value.as_bytes();
        if bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'\\' || bytes[2] == b'/')
        {
            return true;
        }
        value.starts_with(r"\\") && value.matches('\\').count() >= 3
    }
    #[cfg(not(windows))]
    {
        value.starts_with('/')
    }
}

#[cfg(unix)]
fn file_uid(path: &Path) -> Result<u32, Fail> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path)
        .map_err(|err| Fail::Message(crate::output::errno_text(&err, &display_path(path))))?;
    Ok(meta.uid())
}

#[cfg(unix)]
fn trusted_system_checkout(root: &Path) -> Result<(), Fail> {
    trusted_system_tree(root, true)
}

/// `ancestors` is false for an update candidate. The worktree lives under a
/// temporary directory the caller may not own; Python checks only that tree.
#[cfg(unix)]
pub(crate) fn trusted_system_tree(root: &Path, ancestors: bool) -> Result<(), Fail> {
    let mut paths = vec![root.to_path_buf()];
    if ancestors {
        let mut parent = root.parent();
        while let Some(path) = parent {
            paths.push(path.to_path_buf());
            parent = path.parent();
        }
    }
    walk_children(root, &mut paths)
        .map_err(|err| Fail::Message(crate::output::errno_text(&err, &display_path(root))))?;
    for path in paths {
        reject_untrusted(&path)?;
    }
    Ok(())
}

#[cfg(unix)]
fn walk_children(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        out.push(path.clone());
        let file_type = entry.file_type()?;
        if file_type.is_dir() && !file_type.is_symlink() {
            walk_children(&path, out)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn reject_untrusted(path: &Path) -> Result<(), Fail> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::symlink_metadata(path)
        .map_err(|err| Fail::Message(crate::output::errno_text(&err, &display_path(path))))?;
    let bad = meta.file_type().is_symlink() || meta.uid() != 0 || meta.mode() & 0o022 != 0;
    if bad {
        Err(Fail::Message(format!(
            "系统安装必须完全由 root 拥有且不可由其他用户写入或链接: {}",
            display_path(path)
        )))
    } else {
        Ok(())
    }
}

fn linux_monitor_uid() -> Result<(), Fail> {
    #[cfg(unix)]
    {
        let uid = lookup_uid("nmd-monitor")?;
        let euid = crate::output::current_euid().unwrap_or(u32::MAX);
        if euid != uid {
            return Err(Fail::Message(
                "系统监控数据仅限 nmd-monitor UID；GUI/读取请由管理员以该身份运行，或使用个人模式。不会放宽权限。".into(),
            ));
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        Ok(())
    }
}

#[cfg(unix)]
fn lookup_uid(name: &str) -> Result<u32, Fail> {
    let c_name = std::ffi::CString::new(name).map_err(|_| {
        Fail::Message("系统 monitor 尚未安装；管理员先运行 nmd monitor install。".into())
    })?;
    // SAFETY: getpwnam reads the system account database. The pointer is not freed.
    let record = unsafe { libc::getpwnam(c_name.as_ptr()) };
    if record.is_null() {
        return Err(Fail::Message(
            "系统 monitor 尚未安装；管理员先运行 nmd monitor install。".into(),
        ));
    }
    // SAFETY: getpwnam returned a non-null passwd. Only pw_uid is copied out.
    Ok(unsafe { (*record).pw_uid })
}

pub fn default_state_dir() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home_dir().join("AppData").join("Local"));
        base.join("nmd-monitor")
    }
    #[cfg(not(windows))]
    {
        if let Some(base) = std::env::var_os("XDG_STATE_HOME") {
            let base = PathBuf::from(base);
            if base.is_absolute() {
                return base.join("nmd-monitor");
            }
        }
        home_dir().join(".local/state/nmd-monitor")
    }
}

pub(crate) fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(path) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(path);
        }
    }
    if let Some(path) = std::env::var_os("HOME") {
        return PathBuf::from(path);
    }
    PathBuf::from("/")
}

pub fn git_config_get(root: &Path, key: &str, channel: Channel) -> Result<String, Fail> {
    let file = root.join(".git/config");
    let mut command = Command::new("git");
    command
        .arg("config")
        .arg("--file")
        .arg(&file)
        .arg("--get")
        .arg(format!("nmd.{key}"));
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let output = command
        .output()
        .map_err(|err| spawn_error("git", &err, channel))?;
    match output.status.code() {
        Some(0) | Some(1) => Ok(crate::output::python_strip(&String::from_utf8_lossy(
            &output.stdout,
        ))),
        _ => Err(Fail::Message(format!(
            "无法读取安装状态: {}",
            display_path(root)
        ))),
    }
}

fn git_rev_parse_head(root: &Path) -> Result<String, Fail> {
    // stderr stays inherited. `Command::output` would capture it, and Python
    // shows git's own fatal line before the ERROR line.
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("rev-parse")
        .arg("HEAD")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|err| spawn_error("git", &err, Channel::Version))?;
    let mut stdout = Vec::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = std::io::copy(&mut pipe, &mut stdout);
    }
    let status = child
        .wait()
        .map_err(|err| spawn_error("git", &err, Channel::Version))?;
    if status.success() {
        return Ok(crate::output::python_strip(&String::from_utf8_lossy(
            &stdout,
        )));
    }
    let code = status.code().unwrap_or(1);
    Err(Fail::Command {
        code,
        argv: vec![
            "git".into(),
            "-C".into(),
            display_path(root),
            "rev-parse".into(),
            "HEAD".into(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::{version_for, version_text, Channel};
    use crate::checkout::canonical;
    use crate::output::{display_path, Fail};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "nmd-ver-{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("GIT_AUTHOR_NAME", "nmd-test")
            .env("GIT_AUTHOR_EMAIL", "nmd-test@example.com")
            .env("GIT_COMMITTER_NAME", "nmd-test")
            .env("GIT_COMMITTER_EMAIL", "nmd-test@example.com")
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }

    fn config_bytes(root: &Path) -> Vec<u8> {
        fs::read(root.join(".git/config")).unwrap()
    }

    #[test]
    fn linux_unmanaged_version_errors_before_rev_parse_and_does_not_write() {
        let temp = Temp::new();
        git(&temp.0, &["init", "-q"]);
        let before = config_bytes(&temp.0);
        // Force the Linux gate. version_text follows the host, so on macOS this
        // empty repository would reach rev-parse and exit 128.
        let err = version_for(&temp.0, "linux").unwrap_err();
        match err {
            Fail::Message(message) => {
                assert_eq!(
                    message,
                    "当前是源码仓库。请先运行 ./install.sh，再通过 PATH 中的 nmd 管理安装。"
                );
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(config_bytes(&temp.0), before);
        assert!(!String::from_utf8_lossy(&config_bytes(&temp.0)).contains("pendingApply"));
    }

    #[test]
    fn macos_version_prints_head_without_writing_pending_apply() {
        let temp = Temp::new();
        git(&temp.0, &["init", "-q"]);
        git(&temp.0, &["config", "user.email", "nmd-test@example.com"]);
        git(&temp.0, &["config", "user.name", "nmd-test"]);
        git(&temp.0, &["commit", "--allow-empty", "-m", "init", "-q"]);
        let before = config_bytes(&temp.0);
        let head = Command::new("git")
            .arg("-C")
            .arg(&temp.0)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        let head = String::from_utf8(head.stdout).unwrap();
        let head = head.trim().to_string();
        // The host platform decides the gate. On Linux this unmanaged repo errors.
        // Exercise the macOS branch by calling the same read git uses after the gate
        // is skipped: a repository with no nmd.home still has a revision.
        assert_eq!(version_for(&temp.0, "macos").unwrap(), head);
        assert_eq!(version_for(&temp.0, "unsupported").unwrap(), head);
        let windows = version_for(&temp.0, "windows").unwrap_err();
        match windows {
            Fail::Message(message) => assert!(message.contains("install.ps1"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(config_bytes(&temp.0), before);
        let _ = Channel::Version;
        let _ = display_path(&temp.0);
    }

    #[test]
    fn managed_user_install_prints_head_and_does_not_write() {
        let temp = Temp::new();
        git(&temp.0, &["init", "-q"]);
        git(&temp.0, &["config", "user.email", "nmd-test@example.com"]);
        git(&temp.0, &["config", "user.name", "nmd-test"]);
        git(&temp.0, &["commit", "--allow-empty", "-m", "init", "-q"]);
        let root = canonical(&temp.0);
        let home = display_path(&root);
        git(&temp.0, &["config", "nmd.home", &home]);
        git(&temp.0, &["config", "nmd.scope", "user"]);
        let (config_dir, state_dir) = if cfg!(windows) {
            (r"C:\nmd\config", r"C:\nmd\state")
        } else {
            ("/tmp/nmd-config", "/tmp/nmd-state")
        };
        git(&temp.0, &["config", "nmd.configDir", config_dir]);
        git(&temp.0, &["config", "nmd.stateDir", state_dir]);
        let before = config_bytes(&temp.0);
        let text = version_text(&temp.0).unwrap();
        let head = Command::new("git")
            .arg("-C")
            .arg(&temp.0)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(text, String::from_utf8_lossy(&head.stdout).trim());
        assert_eq!(config_bytes(&temp.0), before);
        assert!(!String::from_utf8_lossy(&before).contains("pendingApply"));
    }

    #[test]
    fn system_scope_outside_opt_is_rejected_before_rev_parse() {
        let temp = Temp::new();
        git(&temp.0, &["init", "-q"]);
        git(&temp.0, &["config", "user.email", "nmd-test@example.com"]);
        git(&temp.0, &["config", "user.name", "nmd-test"]);
        git(&temp.0, &["commit", "--allow-empty", "-m", "init", "-q"]);
        let home = display_path(&canonical(&temp.0));
        git(&temp.0, &["config", "nmd.home", &home]);
        git(&temp.0, &["config", "nmd.scope", "system"]);
        git(&temp.0, &["config", "nmd.configDir", "/etc/nmd"]);
        git(&temp.0, &["config", "nmd.stateDir", "/var/lib/nmd-monitor"]);
        let before = config_bytes(&temp.0);
        match version_for(&temp.0, "linux") {
            Err(Fail::Message(message)) => {
                assert!(message.contains("/opt/nmd"), "{message}");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(config_bytes(&temp.0), before);
    }

    #[test]
    fn incomplete_install_paths_are_rejected() {
        let temp = Temp::new();
        git(&temp.0, &["init", "-q"]);
        git(&temp.0, &["config", "user.email", "nmd-test@example.com"]);
        git(&temp.0, &["config", "user.name", "nmd-test"]);
        git(&temp.0, &["commit", "--allow-empty", "-m", "init", "-q"]);
        let home = display_path(&canonical(&temp.0));
        git(&temp.0, &["config", "nmd.home", &home]);
        git(&temp.0, &["config", "nmd.scope", "user"]);
        git(&temp.0, &["config", "nmd.configDir", "relative"]);
        git(&temp.0, &["config", "nmd.stateDir", "/tmp/nmd-state"]);
        match version_for(&temp.0, "linux") {
            Err(Fail::Message(message)) => {
                assert!(message.contains("安装路径记录不完整"), "{message}")
            }
            other => panic!("{other:?}"),
        }
    }
}
