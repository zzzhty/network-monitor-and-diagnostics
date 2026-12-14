//! Linux monitor lifecycle for one recorded scope.
//!
//! Personal paths stay under the install home and XDG. System paths stay
//! `/opt/nmd`, `/usr/local/bin`, `/etc/nmd`, and `/var/lib/nmd-monitor`.
//! A system unit is not written unless the checkout, its parents, the scripts,
//! the `nmd` entry, and every existing front-door directory are root-owned
//! and not group- or other-writable. Service commands use an injectable runner.

use crate::output::{display_path, errno_text, Fail};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

const UNIT_NAME: &str = "nmd-monitor.service";
const SERVICE_USER: &str = "nmd-monitor";
const MARKER: &str = "# Managed by NMD install_scope: ";
const FRONT_DOORS: &[&str] = &[
    "apps/nmd/target/release/nmd",
    "apps/nmd/target/release/nmd.exe",
    "apps/nmd/target/debug/nmd",
    "apps/nmd/target/debug/nmd.exe",
];

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) struct ScopePaths {
    pub home: PathBuf,
    pub bin_dir: PathBuf,
    pub config_dir: PathBuf,
    pub state_dir: PathBuf,
    pub unit_file: PathBuf,
    pub config_file: PathBuf,
}

#[derive(Clone, Debug)]
struct Meta {
    uid: u32,
    gid: u32,
    mode: u32,
    nlink: u64,
    symlink: bool,
    dir: bool,
    file: bool,
}

trait MetaFs {
    fn lstat(&self, path: &Path) -> io::Result<Meta>;
    fn stat(&self, path: &Path) -> io::Result<Meta>;
}

struct RealFs;

impl MetaFs for RealFs {
    fn lstat(&self, path: &Path) -> io::Result<Meta> {
        read_meta(path, false)
    }

    fn stat(&self, path: &Path) -> io::Result<Meta> {
        read_meta(path, true)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Account {
    uid: u32,
    gid: u32,
    shell: String,
}

pub(crate) trait Accounts {
    fn user(&self, name: &str) -> Result<Option<Account>, Fail>;
    fn group_gid(&self, name: &str) -> Result<Option<u32>, Fail>;
}

pub(crate) struct LiveAccounts;

impl Accounts for LiveAccounts {
    fn user(&self, name: &str) -> Result<Option<Account>, Fail> {
        lookup_user(name)
    }

    fn group_gid(&self, name: &str) -> Result<Option<u32>, Fail> {
        lookup_group(name)
    }
}

pub(crate) fn paths(scope: &str, home: Option<&Path>) -> Result<ScopePaths, Fail> {
    known_scope(scope)?;
    if scope == "system" {
        let config_dir = PathBuf::from("/etc/nmd");
        let unit_file = PathBuf::from("/etc/systemd/system").join(UNIT_NAME);
        return Ok(ScopePaths {
            home: PathBuf::from("/opt/nmd"),
            bin_dir: PathBuf::from("/usr/local/bin"),
            config_dir: config_dir.clone(),
            state_dir: PathBuf::from("/var/lib/nmd-monitor"),
            unit_file,
            config_file: config_dir.join("monitor.json"),
        });
    }
    let user_home = match home {
        Some(path) => path.to_path_buf(),
        None => crate::managed::home_dir(),
    };
    let mut config_base = user_home.join(".config");
    let mut state_base = user_home.join(".local/state");
    if home.is_none() {
        if let Some(value) = absolute_env("XDG_CONFIG_HOME") {
            config_base = value;
        }
        if let Some(value) = absolute_env("XDG_STATE_HOME") {
            state_base = value;
        }
    }
    let config_dir = config_base.join("nmd");
    let unit_file = config_base.join("systemd/user").join(UNIT_NAME);
    Ok(ScopePaths {
        home: user_home.join(".nmd"),
        bin_dir: user_home.join(".local/bin"),
        config_dir: config_dir.clone(),
        state_dir: state_base.join("nmd-monitor"),
        unit_file,
        config_file: config_dir.join("monitor.json"),
    })
}

pub(crate) fn install_monitor(
    root: &Path,
    scope: &str,
    config_dir: &Path,
    state_dir: &Path,
    euid: u32,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<(), Fail> {
    install_monitor_at(
        root,
        scope,
        config_dir,
        state_dir,
        euid,
        external,
        &RealFs,
        &LiveAccounts,
    )
}

#[allow(clippy::too_many_arguments)]
fn install_monitor_at(
    root: &Path,
    scope: &str,
    config_dir: &Path,
    state_dir: &Path,
    euid: u32,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
    fs: &dyn MetaFs,
    accounts: &dyn Accounts,
) -> Result<(), Fail> {
    known_scope(scope)?;
    require_root(scope, euid)?;
    let root = plain_path(root)?;
    let config_dir = plain_path(config_dir)?;
    let state_dir = plain_path(state_dir)?;
    let config_file = config_dir.join("monitor.json");
    let unit = unit_path(scope, &config_dir);
    check_unit(&unit, &root, scope, euid, fs)?;
    plain_path(&config_file)?;
    let config_text = if followed_exists(&config_file) {
        let info = fs
            .stat(&config_file)
            .map_err(|err| py_os(&err, &config_file))?;
        if info.symlink
            || !info.file
            || info.nlink != 1
            || info.uid != euid
            || mode_bits(info.mode) & 0o022 != 0
        {
            return Err(msg(format!(
                "配置文件的所有者或权限不安全，未修改: {}",
                display_path(&config_file)
            )));
        }
        load_config(&config_file)?;
        None
    } else {
        let template = root.join("examples/monitor-local.json");
        load_config(&template)?;
        Some(read_text(&template)?)
    };
    let account_gid = if scope == "system" {
        validate_system_code(&root, fs)?;
        let account = ensure_system_account(accounts, external)?;
        directory(&config_dir, 0o750, 0, Some(account.gid), false)?;
        directory(&state_dir, 0o700, account.uid, Some(account.gid), true)?;
        service_access(&config_dir, account.uid, account.gid, true, fs)?;
        service_access(&state_dir, account.uid, account.gid, true, fs)?;
        for name in monitor_code(&root) {
            service_access(&root.join(name), account.uid, account.gid, false, fs)?;
        }
        service_access(&root.join("nmd"), account.uid, account.gid, false, fs)?;
        if followed_exists(&config_file) {
            service_access(&config_file, account.uid, account.gid, false, fs)?;
        }
        Some(account.gid)
    } else {
        directory(&config_dir, 0o700, euid, None, false)?;
        directory(&state_dir, 0o700, euid, None, true)?;
        None
    };
    if let Some(text) = config_text {
        let owner = if scope == "system" {
            Some((0, account_gid.unwrap_or(0)))
        } else {
            None
        };
        let mode = if scope == "system" { 0o640 } else { 0o600 };
        atomic_write(&config_file, &text, mode, owner)?;
    }
    let unit_mode = if scope == "system" { 0o755 } else { 0o700 };
    let caller = crate::output::current_euid().unwrap_or(euid);
    directory(
        unit.parent().unwrap_or(Path::new("/")),
        unit_mode,
        caller,
        None,
        false,
    )?;
    atomic_write(
        &unit,
        &unit_text(&root, scope, &config_file, &state_dir)?,
        0o644,
        None,
    )?;
    systemctl(scope, &["daemon-reload"], external)
}

pub(crate) fn unit_text(
    root: &Path,
    scope: &str,
    config_file: &Path,
    state_dir: &Path,
) -> Result<String, Fail> {
    let root = absolute(root)?;
    let config_file = absolute(config_file)?;
    let state_dir = absolute(state_dir)?;
    let mut lines = vec![
        provenance(&root, scope),
        "[Unit]".to_string(),
        "Description=Network Monitor & Diagnostics (NMD)".to_string(),
        "After=network.target".to_string(),
        String::new(),
        "[Service]".to_string(),
        "Type=simple".to_string(),
    ];
    if scope == "system" {
        lines.push(format!("User={SERVICE_USER}"));
        lines.push(format!("Group={SERVICE_USER}"));
    }
    lines.push(format!(
        "ExecStart={}",
        exec_start(&root, scope, &config_file, &state_dir)?
    ));
    lines.extend([
        "Restart=on-failure".to_string(),
        "RestartSec=5s".to_string(),
        "UMask=0077".to_string(),
        // Retain the existing generated unit format for legacy installations.
        "Environment=PYTHONDONTWRITEBYTECODE=1".to_string(),
        "NoNewPrivileges=true".to_string(),
    ]);
    if scope == "system" {
        lines.extend([
            "PrivateTmp=true".to_string(),
            "ProtectSystem=strict".to_string(),
            "ProtectHome=true".to_string(),
            "RestrictSUIDSGID=true".to_string(),
            "CapabilityBoundingSet=".to_string(),
            "AmbientCapabilities=".to_string(),
            format!("ReadWritePaths={}", unit_argument(&state_dir, false)?),
        ]);
    }
    lines.push(String::new());
    lines.push("[Install]".to_string());
    let wanted = if scope == "user" {
        "default.target"
    } else {
        "multi-user.target"
    };
    lines.push(format!("WantedBy={wanted}"));
    lines.push(String::new());
    Ok(lines.join("\n"))
}

fn known_scope(scope: &str) -> Result<(), Fail> {
    if scope == "user" || scope == "system" {
        Ok(())
    } else {
        Err(msg("安装范围必须为 user 或 system。"))
    }
}

fn require_root(scope: &str, euid: u32) -> Result<(), Fail> {
    if scope == "system" && euid != 0 {
        Err(msg("system 范围操作需要 root；请显式使用 sudo nmd。"))
    } else {
        Ok(())
    }
}

fn absolute_env(name: &str) -> Option<PathBuf> {
    let value = std::env::var_os(name)?;
    let path = PathBuf::from(value);
    if path.as_os_str().is_empty() || !path.is_absolute() {
        None
    } else {
        Some(path)
    }
}

fn expand_user(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if text == "~" {
        return crate::managed::home_dir();
    }
    if let Some(rest) = text.strip_prefix("~/") {
        return crate::managed::home_dir().join(rest);
    }
    path.to_path_buf()
}

fn absolute(path: &Path) -> Result<PathBuf, Fail> {
    let path = expand_user(path);
    let text = display_path(&path);
    let control = text.chars().any(|ch| (ch as u32) < 32 || ch == '\u{007f}');
    let dotdot = path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir));
    if !path.is_absolute() || dotdot || control {
        return Err(msg(format!("安装路径必须为无控制字符的绝对路径: {text}")));
    }
    Ok(path)
}

pub(crate) fn plain_path(path: &Path) -> Result<PathBuf, Fail> {
    let path = absolute(path)?;
    let mut chain = vec![path.clone()];
    let mut parent = path.parent().map(Path::to_path_buf);
    while let Some(current) = parent {
        let next = current.parent().map(Path::to_path_buf);
        chain.push(current);
        parent = next;
    }
    for component in chain.iter().rev() {
        let symlink = std::fs::symlink_metadata(component)
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(false);
        if symlink {
            return Err(msg(format!(
                "安装路径不能含符号链接: {}",
                display_path(component)
            )));
        }
    }
    Ok(path)
}

fn unit_path(scope: &str, config_dir: &Path) -> PathBuf {
    if scope == "system" {
        PathBuf::from("/etc/systemd/system").join(UNIT_NAME)
    } else {
        config_dir
            .parent()
            .unwrap_or_else(|| Path::new("/"))
            .join("systemd/user")
            .join(UNIT_NAME)
    }
}

fn check_unit(
    unit: &Path,
    root: &Path,
    scope: &str,
    euid: u32,
    fs: &dyn MetaFs,
) -> Result<(), Fail> {
    plain_path(unit)?;
    if !followed_exists(unit) {
        return Ok(());
    }
    let info = fs.stat(unit).map_err(|err| py_os(&err, unit))?;
    if info.symlink
        || !info.file
        || info.nlink != 1
        || info.uid != euid
        || mode_bits(info.mode) & 0o022 != 0
    {
        return Err(msg(format!(
            "服务文件不是独立普通文件，未修改: {}",
            display_path(unit)
        )));
    }
    let text = read_text(unit)?;
    let first = text.lines().next();
    if first != Some(provenance(root, scope).as_str()) {
        return Err(msg(format!(
            "服务文件不属于此安装，未修改: {}",
            display_path(unit)
        )));
    }
    Ok(())
}

fn validate_system_code(root: &Path, fs: &dyn MetaFs) -> Result<(), Fail> {
    let root = plain_path(root)?;
    for base in ["/home", "/root", "/run/user"] {
        let base = Path::new(base);
        if root == base || root.starts_with(base) {
            return Err(msg(
                "system 范围的代码不能位于用户主目录；默认使用 /opt/nmd。",
            ));
        }
    }
    for path in ancestors_inclusive(&root) {
        let info = fs.stat(&path).map_err(|err| py_os(&err, &path))?;
        if info.uid != 0 || mode_bits(info.mode) & 0o022 != 0 {
            return Err(msg(format!(
                "system 代码及父目录必须由 root 拥有且不可由其他用户写入: {}",
                display_path(&path)
            )));
        }
    }
    let scripts = root.join("scripts");
    let mut tree = vec![scripts.clone()];
    if followed_exists(&scripts) {
        walk_children(&scripts, &mut tree).map_err(|err| py_os(&err, &scripts))?;
    }
    for path in tree {
        let linked = fs.lstat(&path).map(|meta| meta.symlink).unwrap_or(false);
        if linked {
            return Err(msg(format!(
                "system 脚本不能是符号链接: {}",
                display_path(&path)
            )));
        }
        let info = fs.stat(&path).map_err(|err| py_os(&err, &path))?;
        if info.uid != 0 || mode_bits(info.mode) & 0o022 != 0 {
            return Err(msg(format!(
                "system 脚本必须由 root 拥有且不可由其他用户写入: {}",
                display_path(&path)
            )));
        }
    }
    for name in monitor_code(&root) {
        let path = root.join(name);
        if !is_regular_file(&path, fs) {
            return Err(msg(format!("缺少监控代码: {name}")));
        }
    }
    require_root_entrypoint(&root, fs)?;
    require_front_door_directories(&root, fs)?;
    reject_user_owned_front_door(&root, fs)
}

fn monitor_code(root: &Path) -> &'static [&'static str] {
    if root.join("apps/nmd/Cargo.toml").is_file() {
        &["apps/nmd/target/release/nmd"]
    } else {
        &["scripts/observability.py", "scripts/nmd_monitor.py"]
    }
}

fn require_root_entrypoint(root: &Path, fs: &dyn MetaFs) -> Result<(), Fail> {
    let path = root.join("nmd");
    let linked = fs.lstat(&path).map(|meta| meta.symlink).unwrap_or(false);
    if linked || !is_regular_file(&path, fs) {
        return Err(msg("缺少监控入口: nmd"));
    }
    let info = fs.stat(&path).map_err(|err| py_os(&err, &path))?;
    let mode = mode_bits(info.mode);
    if info.uid != 0 || mode & 0o022 != 0 || mode & 0o001 == 0 {
        return Err(msg(format!(
            "system 入口必须由 root 拥有、可执行且不可由其他用户写入: {}",
            display_path(&path)
        )));
    }
    Ok(())
}

fn require_front_door_directories(root: &Path, fs: &dyn MetaFs) -> Result<(), Fail> {
    require_real_root_directory(root, None, fs)?;
    for relative in FRONT_DOORS {
        let mut current = root.to_path_buf();
        let parts: Vec<&str> = relative.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            let child = current.join(part);
            match fs.lstat(&child) {
                Err(err) if err.kind() == io::ErrorKind::NotFound => break,
                Err(_) => {
                    return Err(msg(format!(
                        "system 前门目录无法检查: {}",
                        display_path(&child)
                    )));
                }
                Ok(info) => {
                    require_real_root_directory(&child, Some(info), fs)?;
                    current = child;
                }
            }
        }
    }
    Ok(())
}

fn require_real_root_directory(
    path: &Path,
    info: Option<Meta>,
    fs: &dyn MetaFs,
) -> Result<(), Fail> {
    let info = match info {
        Some(info) => info,
        None => match fs.lstat(path) {
            Ok(info) => info,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Err(msg(format!(
                    "system 前门目录不存在: {}",
                    display_path(path)
                )));
            }
            Err(_) => {
                return Err(msg(format!(
                    "system 前门目录无法检查: {}",
                    display_path(path)
                )));
            }
        },
    };
    if info.symlink {
        return Err(msg(format!(
            "system 前门路径不能是符号链接: {}",
            display_path(path)
        )));
    }
    if !info.dir {
        return Err(msg(format!(
            "system 前门路径必须是真实目录: {}",
            display_path(path)
        )));
    }
    if info.uid != 0 || mode_bits(info.mode) & 0o022 != 0 {
        return Err(msg(format!(
            "system 前门目录必须由 root 拥有且不可由其他用户写入: {}",
            display_path(path)
        )));
    }
    Ok(())
}

fn reject_user_owned_front_door(root: &Path, fs: &dyn MetaFs) -> Result<(), Fail> {
    for relative in FRONT_DOORS {
        let path = root.join(relative);
        let info = match fs.lstat(&path) {
            Ok(info) => info,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => {
                return Err(msg(format!(
                    "system 前门文件无法检查: {}",
                    display_path(&path)
                )));
            }
        };
        if info.symlink || !info.file {
            continue;
        }
        if info.uid != 0 {
            return Err(msg(format!(
                "system 服务会执行非 root 拥有的二进制: {}",
                display_path(&path)
            )));
        }
    }
    Ok(())
}

fn ensure_system_account(
    accounts: &dyn Accounts,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<Account, Fail> {
    let mut account = match accounts.user(SERVICE_USER)? {
        Some(account) => account,
        None => {
            external(&[
                "useradd".to_string(),
                "--system".to_string(),
                "--user-group".to_string(),
                "--no-create-home".to_string(),
                "--home-dir".to_string(),
                "/nonexistent".to_string(),
                "--shell".to_string(),
                "/usr/sbin/nologin".to_string(),
                SERVICE_USER.to_string(),
            ])?;
            accounts
                .user(SERVICE_USER)?
                .ok_or_else(|| msg("nmd-monitor 服务账户创建后仍不存在；未继续安装。"))?
        }
    };
    if account.uid == 0 || account.gid == 0 || !shell_ok(&account.shell) {
        return Err(msg(
            "已有 nmd-monitor 账户不符合专用非 root 服务账户要求；未更改该账户。",
        ));
    }
    let group = accounts
        .group_gid(SERVICE_USER)?
        .ok_or_else(|| msg("nmd-monitor 服务账户缺少同名专用组；未更改该账户。"))?;
    if group != account.gid {
        return Err(msg(
            "nmd-monitor 服务账户的主组必须为同名专用组；未更改该账户。",
        ));
    }
    account.gid = group;
    Ok(account)
}

fn shell_ok(shell: &str) -> bool {
    Path::new(shell)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "nologin" || name == "false")
}

fn service_access(
    path: &Path,
    uid: u32,
    gid: u32,
    directory: bool,
    fs: &dyn MetaFs,
) -> Result<(), Fail> {
    for parent in ancestors_only(path) {
        let info = fs.stat(&parent).map_err(|err| py_os(&err, &parent))?;
        if !bits_allow(&info, uid, gid, 1) {
            return Err(msg(format!(
                "nmd-monitor 服务账户无法遍历目录: {}",
                display_path(&parent)
            )));
        }
    }
    let info = fs.stat(path).map_err(|err| py_os(&err, path))?;
    let need = if directory { 5 } else { 4 };
    if !bits_allow(&info, uid, gid, need) {
        return Err(msg(format!(
            "nmd-monitor 服务账户无法读取: {}",
            display_path(path)
        )));
    }
    Ok(())
}

fn bits_allow(info: &Meta, uid: u32, gid: u32, permission: u32) -> bool {
    let shift = if info.uid == uid {
        6
    } else if info.gid == gid {
        3
    } else {
        0
    };
    ((mode_bits(info.mode) >> shift) & permission) == permission
}

fn directory(
    path: &Path,
    mode: u32,
    uid: u32,
    gid: Option<u32>,
    private: bool,
) -> Result<(), Fail> {
    let path = plain_path(path)?;
    let caller = crate::output::current_euid().unwrap_or(u32::MAX);
    for parent in ancestors_only(&path) {
        if !followed_exists(&parent) {
            continue;
        }
        let info = read_meta(&parent, true).map_err(|err| py_os(&err, &parent))?;
        let parent_mode = mode_bits(info.mode);
        let sticky_root = info.uid == 0 && parent_mode & 0o1000 != 0;
        if (info.uid != 0 && info.uid != caller) || (parent_mode & 0o022 != 0 && !sticky_root) {
            return Err(msg(format!(
                "目录的父路径不安全，未修改: {}",
                display_path(&parent)
            )));
        }
    }
    if followed_exists(&path) {
        let info = read_meta(&path, true).map_err(|err| py_os(&err, &path))?;
        let bad = mode_bits(info.mode) & if private { 0o077 } else { 0o022 };
        if info.symlink || !info.dir || info.uid != uid || bad != 0 {
            return Err(msg(format!(
                "目录的所有者或权限不安全，未修改: {}",
                display_path(&path)
            )));
        }
        return Ok(());
    }
    mkdir_private(&path, mode)?;
    if let Some(gid) = gid {
        lchown(&path, uid, gid)?;
    }
    Ok(())
}

fn mkdir_private(path: &Path, mode: u32) -> Result<(), Fail> {
    let mut missing = Vec::new();
    let mut current = path.to_path_buf();
    loop {
        match std::fs::symlink_metadata(&current) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let parent = current.parent().map(Path::to_path_buf);
                missing.push(current.clone());
                match parent {
                    Some(parent) if parent != current => current = parent,
                    _ => break,
                }
            }
            Err(err) => return Err(py_os(&err, &current)),
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(msg(format!(
                        "安装路径不能含符号链接: {}",
                        display_path(&current)
                    )));
                }
                break;
            }
        }
    }
    for directory in missing.iter().rev() {
        mkdir_one(directory, mode)?;
    }
    Ok(())
}

fn mkdir_one(directory: &Path, mode: u32) -> Result<(), Fail> {
    let c = c_string(directory)?;
    let rc = unsafe { libc::mkdir(c.as_ptr(), mode as libc::mode_t) };
    if rc != 0 {
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::AlreadyExists {
            let meta =
                std::fs::symlink_metadata(directory).map_err(|err| py_os(&err, directory))?;
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(msg(format!(
                    "安装路径不能含符号链接: {}",
                    display_path(directory)
                )));
            }
            return Ok(());
        }
        return Err(py_os(&err, directory));
    }
    fchmod_dir(directory, mode)
}

fn fchmod_dir(directory: &Path, mode: u32) -> Result<(), Fail> {
    let c = c_string(directory)?;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW;
    let fd = unsafe { libc::open(c.as_ptr(), flags) };
    if fd < 0 {
        return Err(py_os(&io::Error::last_os_error(), directory));
    }
    let rc = unsafe { libc::fchmod(fd, mode as libc::mode_t) };
    let err = io::Error::last_os_error();
    unsafe { libc::close(fd) };
    if rc != 0 {
        return Err(py_os(&err, directory));
    }
    Ok(())
}

fn atomic_write(path: &Path, text: &str, mode: u32, owner: Option<(u32, u32)>) -> Result<(), Fail> {
    let path = plain_path(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("/"));
    let name = path
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("file");
    let temporary = parent.join(format!(
        ".{name}.{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    let write = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)
            .map_err(|err| py_os(&err, &temporary))?;
        use std::io::Write;
        file.write_all(text.as_bytes())
            .map_err(|err| py_os(&err, &temporary))?;
        file.flush().map_err(|err| py_os(&err, &temporary))?;
        let fd = std::os::unix::io::AsRawFd::as_raw_fd(&file);
        let rc = unsafe { libc::fchmod(fd, mode as libc::mode_t) };
        if rc != 0 {
            return Err(py_os(&io::Error::last_os_error(), &temporary));
        }
        if let Some((uid, gid)) = owner {
            let rc = unsafe { libc::fchown(fd, uid as libc::uid_t, gid as libc::gid_t) };
            if rc != 0 {
                return Err(py_os(&io::Error::last_os_error(), &temporary));
            }
        }
        file.sync_all().map_err(|err| py_os(&err, &temporary))?;
        std::fs::rename(&temporary, &path).map_err(|err| py_os(&err, &path))?;
        Ok(())
    })();
    if write.is_err() && temporary.exists() {
        let _ = std::fs::remove_file(&temporary);
    }
    write
}

fn lchown(path: &Path, uid: u32, gid: u32) -> Result<(), Fail> {
    let c = c_string(path)?;
    let rc = unsafe { libc::lchown(c.as_ptr(), uid as libc::uid_t, gid as libc::gid_t) };
    if rc != 0 {
        return Err(py_os(&io::Error::last_os_error(), path));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn manage_monitor(
    root: &Path,
    scope: &str,
    config: &Path,
    action: &str,
    euid: u32,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<(), Fail> {
    known_scope(scope)?;
    if !matches!(action, "service-status" | "logs") {
        require_root(scope, euid)?;
    }
    let root = plain_path(root)?;
    let unit = unit_path(scope, &plain_path(config)?);
    let check = || check_unit(&unit, &root, scope, euid, &RealFs);
    check()?;
    if !followed_exists(&unit) {
        if action == "uninstall" {
            return Ok(());
        }
        return Err(msg("监控服务尚未安装；请先运行 nmd monitor install。"));
    }
    match action {
        "logs" => {
            let mut args = vec![String::from("journalctl")];
            if scope == "user" {
                args.push("--user".into());
            }
            args.extend(["--unit", UNIT_NAME, "--no-pager", "-n", "100"].map(str::to_owned));
            external(&args)
        }
        "service-status" => systemctl(
            scope,
            &["status", "--no-pager", "--full", UNIT_NAME],
            external,
        ),
        "start" | "stop" | "restart" | "enable" | "disable" => {
            systemctl(scope, &[action, UNIT_NAME], external)
        }
        "uninstall" => {
            systemctl(scope, &["disable", "--now", UNIT_NAME], external)?;
            // Recheck provenance after systemctl. Never unlink another installation's unit.
            check()?;
            std::fs::remove_file(&unit).map_err(|e| py_os(&e, &unit))?;
            systemctl(scope, &["daemon-reload"], external)
        }
        _ => Err(msg("未知监控服务命令")),
    }
}

fn systemctl(
    scope: &str,
    args: &[&str],
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<(), Fail> {
    let mut argv = vec!["systemctl".to_string()];
    if scope == "user" {
        argv.push("--user".to_string());
    }
    argv.extend(args.iter().map(|item| (*item).to_string()));
    external(&argv)
}

fn exec_start(
    root: &Path,
    scope: &str,
    config_file: &Path,
    state_dir: &Path,
) -> Result<String, Fail> {
    let mut parts = vec![
        unit_argument(&root.join("nmd"), true)?,
        "monitor".to_string(),
        "run".to_string(),
        "--config".to_string(),
        unit_argument(config_file, true)?,
        "--state-dir".to_string(),
        unit_argument(state_dir, true)?,
    ];
    if scope == "user" {
        let egress = config_file
            .parent()
            .unwrap_or_else(|| Path::new("/"))
            .join("egress");
        parts.push("--sources-dir".to_string());
        parts.push(unit_argument(&egress, true)?);
    }
    Ok(parts.join(" "))
}

fn unit_argument(path: &Path, exec_start: bool) -> Result<String, Fail> {
    let mut value = display_path(&absolute(path)?);
    value = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%");
    if exec_start {
        value = value.replace('$', "$$");
    }
    Ok(format!("\"{value}\""))
}

fn provenance(root: &Path, scope: &str) -> String {
    format!(
        "{MARKER}{{\"root\": {}, \"scope\": {}}}",
        json_string_ascii(&display_path(root)),
        json_string_ascii(scope)
    )
}

fn json_string_ascii(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{007f}' => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c if (c as u32) > 0x7f => {
                let mut buf = [0_u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn load_config(path: &Path) -> Result<(), Fail> {
    match crate::configcheck::load(path) {
        Ok(_) => Ok(()),
        Err(Fail::Diagnostic { class, detail }) => {
            Err(msg(if detail.is_empty() || detail == "json" {
                class
            } else {
                detail
            }))
        }
        Err(other) => Err(other),
    }
}

fn read_text(path: &Path) -> Result<String, Fail> {
    let bytes = std::fs::read(path).map_err(|err| py_os(&err, path))?;
    let text = String::from_utf8(bytes).map_err(|_| {
        msg("'utf-8' codec can't decode byte 0xff in position 0: invalid start byte")
    })?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

fn is_regular_file(path: &Path, fs: &dyn MetaFs) -> bool {
    match fs.stat(path) {
        Ok(info) => info.file && !info.symlink,
        Err(_) => false,
    }
}

fn followed_exists(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}

fn ancestors_inclusive(path: &Path) -> Vec<PathBuf> {
    let mut out = vec![path.to_path_buf()];
    out.extend(ancestors_only(path));
    out
}

fn ancestors_only(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut parent = path.parent().map(Path::to_path_buf);
    while let Some(current) = parent {
        let next = current.parent().map(Path::to_path_buf);
        out.push(current);
        parent = next;
    }
    out
}

fn walk_children(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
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

fn read_meta(path: &Path, follow: bool) -> io::Result<Meta> {
    use std::os::unix::fs::MetadataExt;
    let meta = if follow {
        std::fs::metadata(path)?
    } else {
        std::fs::symlink_metadata(path)?
    };
    Ok(Meta {
        uid: meta.uid(),
        gid: meta.gid(),
        mode: meta.mode(),
        nlink: meta.nlink(),
        symlink: meta.file_type().is_symlink(),
        dir: meta.is_dir(),
        file: meta.is_file(),
    })
}

fn mode_bits(mode: u32) -> u32 {
    mode & 0o7777
}

fn c_string(path: &Path) -> Result<std::ffi::CString, Fail> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        msg(format!(
            "安装路径必须为无控制字符的绝对路径: {}",
            display_path(path)
        ))
    })
}

fn lookup_user(name: &str) -> Result<Option<Account>, Fail> {
    let c_name = std::ffi::CString::new(name).map_err(|_| msg("系统账户仅支持 Linux。"))?;
    // SAFETY: getpwnam reads the account database. uid, gid, and shell are copied
    // before the function returns; the static record is not retained.
    let record = unsafe { libc::getpwnam(c_name.as_ptr()) };
    if record.is_null() {
        return Ok(None);
    }
    let uid = unsafe { (*record).pw_uid } as u32;
    let gid = unsafe { (*record).pw_gid } as u32;
    let shell_ptr = unsafe { (*record).pw_shell };
    let shell = if shell_ptr.is_null() {
        String::new()
    } else {
        unsafe { std::ffi::CStr::from_ptr(shell_ptr) }
            .to_string_lossy()
            .into_owned()
    };
    Ok(Some(Account { uid, gid, shell }))
}

fn lookup_group(name: &str) -> Result<Option<u32>, Fail> {
    let c_name = std::ffi::CString::new(name).map_err(|_| msg("系统账户仅支持 Linux。"))?;
    // SAFETY: getgrnam reads the group database. Only gr_gid is copied out.
    let record = unsafe { libc::getgrnam(c_name.as_ptr()) };
    if record.is_null() {
        return Ok(None);
    }
    Ok(Some(unsafe { (*record).gr_gid } as u32))
}

fn msg(text: impl Into<String>) -> Fail {
    Fail::Message(text.into())
}

fn py_os(err: &io::Error, path: &Path) -> Fail {
    Fail::Message(errno_text(err, &display_path(path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "nmd-scope-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            std::fs::create_dir_all(&path).unwrap();
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
            // macOS /tmp is a symlink. plain_path rejects any symlink ancestor.
            let path = path.canonicalize().unwrap_or(path);
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    struct Rec(Mutex<Vec<Vec<String>>>);

    fn record(rec: &Rec) -> impl Fn(&[String]) -> Result<(), Fail> + '_ {
        |argv: &[String]| {
            rec.0.lock().unwrap().push(argv.to_vec());
            Ok(())
        }
    }

    struct MapFs {
        lstat_root: Vec<PathBuf>,
        stat_as_root: bool,
    }

    impl MetaFs for MapFs {
        fn lstat(&self, path: &Path) -> io::Result<Meta> {
            let mut meta = RealFs.lstat(path)?;
            if self.lstat_root.iter().any(|item| item == path) {
                meta.uid = 0;
            }
            Ok(meta)
        }

        fn stat(&self, path: &Path) -> io::Result<Meta> {
            let mut meta = RealFs.stat(path)?;
            if self.stat_as_root {
                meta.uid = 0;
                meta.mode &= !0o022;
            }
            Ok(meta)
        }
    }

    struct FakeAccounts {
        user: Mutex<Vec<Option<Account>>>,
        group: Option<u32>,
    }

    impl Accounts for FakeAccounts {
        fn user(&self, _name: &str) -> Result<Option<Account>, Fail> {
            let mut users = self.user.lock().unwrap();
            if users.is_empty() {
                Ok(None)
            } else {
                Ok(users.remove(0))
            }
        }

        fn group_gid(&self, _name: &str) -> Result<Option<u32>, Fail> {
            Ok(self.group)
        }
    }

    fn euid() -> u32 {
        crate::output::current_euid().unwrap_or(u32::MAX)
    }

    fn write_exec(path: &Path, text: &str, mode: u32) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn user_and_system_defaults_stay_distinct() {
        let user = paths("user", Some(Path::new("/home/alice"))).unwrap();
        assert_eq!(user.home, PathBuf::from("/home/alice/.nmd"));
        assert_eq!(user.bin_dir, PathBuf::from("/home/alice/.local/bin"));
        assert_eq!(user.config_dir, PathBuf::from("/home/alice/.config/nmd"));
        assert_eq!(
            user.config_file,
            PathBuf::from("/home/alice/.config/nmd/monitor.json")
        );
        assert_eq!(
            user.state_dir,
            PathBuf::from("/home/alice/.local/state/nmd-monitor")
        );
        assert_eq!(
            user.unit_file,
            PathBuf::from("/home/alice/.config/systemd/user/nmd-monitor.service")
        );
        let system = paths("system", None).unwrap();
        assert_eq!(system.home, PathBuf::from("/opt/nmd"));
        assert_eq!(system.bin_dir, PathBuf::from("/usr/local/bin"));
        assert_eq!(system.config_dir, PathBuf::from("/etc/nmd"));
        assert_eq!(system.config_file, PathBuf::from("/etc/nmd/monitor.json"));
        assert_eq!(system.state_dir, PathBuf::from("/var/lib/nmd-monitor"));
        assert_eq!(
            system.unit_file,
            PathBuf::from("/etc/systemd/system/nmd-monitor.service")
        );
    }

    #[test]
    fn invalid_scope_does_not_run_commands() {
        let rec = Rec(Mutex::new(Vec::new()));
        let err = install_monitor(
            Path::new("/opt/nmd"),
            "bad",
            Path::new("/etc/nmd"),
            Path::new("/var/lib/nmd-monitor"),
            euid(),
            &record(&rec),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("user 或 system"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(rec.0.lock().unwrap().is_empty());
    }

    #[test]
    fn system_install_requires_root_before_commands() {
        let rec = Rec(Mutex::new(Vec::new()));
        let err = install_monitor(
            Path::new("/opt/nmd"),
            "system",
            Path::new("/etc/nmd"),
            Path::new("/var/lib/nmd-monitor"),
            1000,
            &record(&rec),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("sudo nmd"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(rec.0.lock().unwrap().is_empty());
    }

    #[test]
    fn user_owned_front_door_file_is_rejected_at_every_mode() {
        let temp = Temp::new();
        let root = &temp.0;
        assert!(reject_user_owned_front_door(root, &RealFs).is_ok());
        let binary = root.join("apps/nmd/target/release/nmd");
        let owned = root.join("owned-target");
        write_exec(&owned, "#!/bin/sh\n", 0o755);
        std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&owned, &binary).unwrap();
        assert!(reject_user_owned_front_door(root, &RealFs).is_ok());
        std::fs::remove_file(&binary).unwrap();
        write_exec(&binary, "#!/bin/sh\n", 0o644);
        let parent_mode = mode_bits(std::fs::metadata(binary.parent().unwrap()).unwrap().mode());
        for mode in [0o644, 0o600, 0o666, 0o775, 0o000] {
            std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(mode)).unwrap();
            let err = reject_user_owned_front_door(root, &RealFs).unwrap_err();
            match err {
                Fail::Message(message) => {
                    assert!(message.contains("非 root"), "{message}");
                    assert!(message.contains(&display_path(&binary)), "{message}");
                }
                other => panic!("{other:?}"),
            }
        }
        std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            mode_bits(std::fs::metadata(binary.parent().unwrap()).unwrap().mode()),
            parent_mode
        );
        let err = reject_user_owned_front_door(root, &RealFs).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("非 root"), "{message}"),
            other => panic!("{other:?}"),
        }
        let other = root.join("apps/nmd/target/debug/nmd.exe");
        write_exec(&other, "", 0o600);
        let err = reject_user_owned_front_door(root, &RealFs).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("非 root"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn front_door_directories_reject_user_owned_group_writable_and_symlinks() {
        let temp = Temp::new();
        let root = temp.0.clone();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();
        let fs = MapFs {
            lstat_root: vec![root.clone()],
            stat_as_root: false,
        };
        assert!(require_front_door_directories(&root, &fs).is_ok());

        let apps = root.join("apps");
        std::fs::create_dir(&apps).unwrap();
        std::fs::set_permissions(&apps, std::fs::Permissions::from_mode(0o700)).unwrap();
        let err = require_front_door_directories(&root, &fs).unwrap_err();
        match err {
            Fail::Message(message) => {
                assert!(message.contains("前门目录"), "{message}");
                assert!(message.contains(&display_path(&apps)), "{message}");
            }
            other => panic!("{other:?}"),
        }

        std::fs::set_permissions(&apps, std::fs::Permissions::from_mode(0o775)).unwrap();
        let owned = MapFs {
            lstat_root: vec![root.clone(), apps.clone()],
            stat_as_root: false,
        };
        let err = require_front_door_directories(&root, &owned).unwrap_err();
        match err {
            Fail::Message(message) => {
                assert!(message.contains("不可由其他用户写入"), "{message}");
                assert!(message.contains(&display_path(&apps)), "{message}");
            }
            other => panic!("{other:?}"),
        }

        let release = root.join("apps/nmd/target/release");
        std::fs::create_dir_all(&release).unwrap();
        for path in [
            root.join("apps"),
            root.join("apps/nmd"),
            root.join("apps/nmd/target"),
            release.clone(),
        ] {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let debug = root.join("apps/nmd/target/debug");
        std::os::unix::fs::symlink(&release, &debug).unwrap();
        let mut chain = vec![
            root.clone(),
            root.join("apps"),
            root.join("apps/nmd"),
            root.join("apps/nmd/target"),
            release,
        ];
        chain.push(debug.clone());
        let linked = MapFs {
            lstat_root: chain,
            stat_as_root: false,
        };
        let err = require_front_door_directories(&root, &linked).unwrap_err();
        match err {
            Fail::Message(message) => {
                assert!(message.contains("符号链接"), "{message}");
                assert!(message.contains(&display_path(&debug)), "{message}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn root_owned_front_door_file_is_accepted_and_a_symlink_is_not_a_file() {
        let temp = Temp::new();
        let root = temp.0.clone();
        let release = root.join("apps/nmd/target/release");
        let debug = root.join("apps/nmd/target/debug");
        std::fs::create_dir_all(&release).unwrap();
        std::fs::create_dir_all(&debug).unwrap();
        let chain = vec![
            root.clone(),
            root.join("apps"),
            root.join("apps/nmd"),
            root.join("apps/nmd/target"),
            release.clone(),
            debug,
        ];
        for path in &chain {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let binary = release.join("nmd");
        write_exec(&binary, "#!/bin/sh\n", 0o644);
        let mut trusted = chain.clone();
        trusted.push(binary.clone());
        let fs = MapFs {
            lstat_root: trusted,
            stat_as_root: false,
        };
        assert!(require_front_door_directories(&root, &fs).is_ok());
        assert!(reject_user_owned_front_door(&root, &fs).is_ok());
        std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(reject_user_owned_front_door(&root, &fs).is_ok());
        std::fs::remove_file(&binary).unwrap();
        let owned = root.join("owned-target");
        write_exec(&owned, "#!/bin/sh\n", 0o755);
        std::os::unix::fs::symlink(&owned, &binary).unwrap();
        assert!(reject_user_owned_front_door(&root, &fs).is_ok());
    }

    #[test]
    fn system_install_rejects_a_user_owned_front_door_directory_before_commands() {
        let temp = Temp::new();
        let root = temp.0.clone();
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        for name in ["observability.py", "nmd_monitor.py"] {
            write_exec(&root.join("scripts").join(name), "# monitor\n", 0o644);
        }
        write_exec(&root.join("nmd"), "#!/bin/sh\n", 0o755);
        std::fs::create_dir_all(root.join("examples")).unwrap();
        std::fs::write(root.join("examples/monitor-local.json"), "{}\n").unwrap();
        let apps = root.join("apps");
        std::fs::create_dir(&apps).unwrap();
        std::fs::set_permissions(&apps, std::fs::Permissions::from_mode(0o700)).unwrap();
        let fs = MapFs {
            lstat_root: vec![root.clone()],
            stat_as_root: true,
        };
        let accounts = FakeAccounts {
            user: Mutex::new(vec![Some(Account {
                uid: 999,
                gid: 999,
                shell: "/usr/sbin/nologin".into(),
            })]),
            group: Some(999),
        };
        let rec = Rec(Mutex::new(Vec::new()));
        let config = temp.0.join("config");
        let state = temp.0.join("state");
        let err = install_monitor_at(
            &root,
            "system",
            &config,
            &state,
            0,
            &record(&rec),
            &fs,
            &accounts,
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => {
                // The unit path is /etc/systemd/system, and Python checks it
                // before system-code validation. On macOS /etc is a symlink.
                if Path::new("/etc").is_symlink() {
                    assert!(message.contains("安装路径不能含符号链接"), "{message}");
                    assert!(message.contains("/etc"), "{message}");
                } else {
                    assert!(message.contains("前门目录"), "{message}");
                    assert!(message.contains(&display_path(&apps)), "{message}");
                }
            }
            other => panic!("{other:?}"),
        }
        assert!(rec.0.lock().unwrap().is_empty());
        assert!(!config.exists());
        assert!(!state.exists());
    }

    #[test]
    fn user_install_records_daemon_reload_and_preserves_config() {
        let temp = Temp::new();
        let root = temp.0.join("checkout with spaces $literal%name");
        std::fs::create_dir_all(root.join("examples")).unwrap();
        let template = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/monitor-local.json"),
        )
        .unwrap();
        std::fs::write(root.join("examples/monitor-local.json"), &template).unwrap();
        let config = temp.0.join("config/nmd");
        let state = temp.0.join("state/nmd-monitor");
        let rec = Rec(Mutex::new(Vec::new()));
        install_monitor(&root, "user", &config, &state, euid(), &record(&rec)).unwrap();
        assert_eq!(
            rec.0.lock().unwrap().clone(),
            vec![vec![
                "systemctl".to_string(),
                "--user".to_string(),
                "daemon-reload".to_string()
            ]]
        );
        let monitor = config.join("monitor.json");
        let value = crate::configcheck::load(&monitor).unwrap();
        assert_eq!(value, 0);
        assert_eq!(mode_bits(std::fs::metadata(&state).unwrap().mode()), 0o700);
        assert_eq!(
            mode_bits(std::fs::metadata(&monitor).unwrap().mode()),
            0o600
        );
        let unit_path = temp.0.join("config/systemd/user/nmd-monitor.service");
        let unit = std::fs::read_to_string(&unit_path).unwrap();
        assert!(unit.contains("WantedBy=default.target"), "{unit}");
        assert!(!unit.contains("User="));
        assert!(unit.contains("$$literal%%name"), "{unit}");
        assert!(unit.contains(" monitor run "), "{unit}");
        assert!(unit.contains("--sources-dir"), "{unit}");
        assert!(!unit.contains("python3"));
        assert!(!unit.contains("observability.py"));
        std::fs::write(
            &monitor,
            "{\n  \"schema_version\": 1,\n  \"interval_seconds\": 45\n}\n",
        )
        .unwrap();
        let history = state.join("history.txt");
        std::fs::write(&history, "keep history").unwrap();
        install_monitor(&root, "user", &config, &state, euid(), &record(&rec)).unwrap();
        let kept = std::fs::read_to_string(&monitor).unwrap();
        assert!(kept.contains("45"), "{kept}");
        assert_eq!(std::fs::read_to_string(&history).unwrap(), "keep history");
        assert!(rec.0.lock().unwrap().iter().all(|argv| argv
            == &[
                "systemctl".to_string(),
                "--user".to_string(),
                "daemon-reload".to_string()
            ]));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn monitor_service_refuses_foreign_units_and_preserves_history() {
        let temp = Temp::new();
        let root = temp.0.join("checkout");
        let config = temp.0.join("config/nmd");
        let unit = temp.0.join("config/systemd/user").join(UNIT_NAME);
        let state = temp.0.join("state");
        std::fs::create_dir_all(root.join("examples")).unwrap();
        std::fs::write(root.join("examples/monitor-local.json"), "{}").unwrap();
        let rec = Rec(Mutex::new(Vec::new()));
        let manage =
            |action: &str| manage_monitor(&root, "user", &config, action, euid(), &record(&rec));
        assert!(manage("restart").is_err());
        install_monitor(&root, "user", &config, &state, euid(), &record(&rec)).unwrap();
        let history = state.join("monitor.sqlite3");
        std::fs::write(&history, "existing").unwrap();
        let original = std::fs::read(&unit).unwrap();
        std::fs::write(&unit, "# foreign").unwrap();
        assert!(manage("uninstall").is_err());
        assert!(unit.exists());
        std::fs::write(&unit, original).unwrap();
        for action in ["enable", "restart", "service-status", "logs"] {
            manage(action).unwrap();
        }
        let reject = |_: &[String]| Err(msg("failed disable"));
        assert!(manage_monitor(&root, "user", &config, "uninstall", euid(), &reject).is_err());
        assert!(unit.exists());
        manage("uninstall").unwrap();
        manage("uninstall").unwrap();
        assert!(!unit.exists());
        assert!(config.join("monitor.json").is_file());
        assert_eq!(std::fs::read_to_string(history).unwrap(), "existing");
        let calls = rec
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|args| args.join(" "))
            .collect::<Vec<_>>();
        assert_eq!(
            calls,
            [
                "systemctl --user daemon-reload",
                "systemctl --user enable nmd-monitor.service",
                "systemctl --user restart nmd-monitor.service",
                "systemctl --user status --no-pager --full nmd-monitor.service",
                "journalctl --user --unit nmd-monitor.service --no-pager -n 100",
                "systemctl --user disable --now nmd-monitor.service",
                "systemctl --user daemon-reload"
            ]
        );
    }

    #[test]
    fn foreign_unit_and_symlink_are_not_replaced() {
        let temp = Temp::new();
        let root = temp.0.join("checkout");
        std::fs::create_dir_all(root.join("examples")).unwrap();
        std::fs::write(root.join("examples/monitor-local.json"), "{}\n").unwrap();
        let config = temp.0.join("config/nmd");
        let state = temp.0.join("state/nmd");
        let unit = temp.0.join("config/systemd/user/nmd-monitor.service");
        std::fs::create_dir_all(unit.parent().unwrap()).unwrap();
        std::fs::write(&unit, "[Service]\nExecStart=/foreign/command\n").unwrap();
        std::fs::set_permissions(&unit, std::fs::Permissions::from_mode(0o644)).unwrap();
        let rec = Rec(Mutex::new(Vec::new()));
        let err =
            install_monitor(&root, "user", &config, &state, euid(), &record(&rec)).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("不属于此安装"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(std::fs::read_to_string(&unit)
            .unwrap()
            .contains("/foreign/command"));
        assert!(rec.0.lock().unwrap().is_empty());
        assert!(!config.exists());

        std::fs::remove_file(&unit).unwrap();
        let foreign = temp.0.join("foreign-unit");
        std::fs::create_dir(&foreign).unwrap();
        std::os::unix::fs::symlink(&foreign, &unit).unwrap();
        let err =
            install_monitor(&root, "user", &config, &state, euid(), &record(&rec)).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("符号链接"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(rec.0.lock().unwrap().is_empty());
    }

    #[test]
    fn unit_text_matches_python_and_rejects_a_newline() {
        let root = Path::new("/opt/nmd spaces $literal%name");
        let config = Path::new("/etc/nmd/monitor.json");
        let state = Path::new("/var/lib/nmd-monitor");
        let rust_user = unit_text(
            Path::new("/home/alice/.nmd"),
            "user",
            Path::new("/home/alice/.config/nmd/monitor.json"),
            Path::new("/home/alice/.local/state/nmd-monitor"),
        )
        .unwrap();
        let rust_system = unit_text(root, "system", config, state).unwrap();
        let script = r#"
import sys
sys.path.insert(0, sys.argv[1])
import install_scope
from pathlib import Path
kind = sys.argv[2]
if kind == "user":
    text = install_scope._unit_text(Path("/home/alice/.nmd"), "user", Path("/home/alice/.config/nmd/monitor.json"), Path("/home/alice/.local/state/nmd-monitor"))
else:
    text = install_scope._unit_text(Path(sys.argv[3]), "system", Path(sys.argv[4]), Path(sys.argv[5]))
sys.stdout.write(text)
"#;
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        for (kind, expected) in [("user", rust_user), ("system", rust_system)] {
            let output = std::process::Command::new("python3")
                .arg("-c")
                .arg(script)
                .arg(&scripts)
                .arg(kind)
                .arg(root)
                .arg(config)
                .arg(state)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
        }
        let err = unit_text(Path::new("/opt/nmd\nUser=root"), "system", config, state).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("绝对路径"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn account_policy_rejects_root_shell_and_group_mismatch_without_useradd() {
        let rec = Rec(Mutex::new(Vec::new()));
        for (uid, gid, shell) in [
            (0, 999, "/usr/sbin/nologin"),
            (999, 0, "/bin/false"),
            (999, 999, "/bin/bash"),
        ] {
            let accounts = FakeAccounts {
                user: Mutex::new(vec![Some(Account {
                    uid,
                    gid,
                    shell: shell.into(),
                })]),
                group: Some(gid),
            };
            let err = ensure_system_account(&accounts, &record(&rec)).unwrap_err();
            match err {
                Fail::Message(message) => assert!(message.contains("未更改该账户"), "{message}"),
                other => panic!("{other:?}"),
            }
        }
        assert!(rec.0.lock().unwrap().is_empty());

        let accounts = FakeAccounts {
            user: Mutex::new(vec![Some(Account {
                uid: 999,
                gid: 998,
                shell: "/usr/sbin/nologin".into(),
            })]),
            group: Some(997),
        };
        let err = ensure_system_account(&accounts, &record(&rec)).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("主组"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(rec.0.lock().unwrap().is_empty());
    }

    #[test]
    fn missing_account_records_useradd_and_does_not_execute_it() {
        let rec = Rec(Mutex::new(Vec::new()));
        let accounts = FakeAccounts {
            user: Mutex::new(vec![
                None,
                Some(Account {
                    uid: 999,
                    gid: 998,
                    shell: "/usr/sbin/nologin".into(),
                }),
            ]),
            group: Some(998),
        };
        let account = ensure_system_account(&accounts, &record(&rec)).unwrap();
        assert_eq!(account.uid, 999);
        assert_eq!(account.gid, 998);
        assert_eq!(
            rec.0.lock().unwrap().clone(),
            vec![vec![
                "useradd".to_string(),
                "--system".to_string(),
                "--user-group".to_string(),
                "--no-create-home".to_string(),
                "--home-dir".to_string(),
                "/nonexistent".to_string(),
                "--shell".to_string(),
                "/usr/sbin/nologin".to_string(),
                "nmd-monitor".to_string(),
            ]]
        );
    }

    #[test]
    fn service_access_rejects_a_private_directory() {
        let temp = Temp::new();
        std::fs::set_permissions(&temp.0, std::fs::Permissions::from_mode(0o700)).unwrap();
        let err = service_access(&temp.0, 999, 998, true, &RealFs).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("无法"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn entrypoint_requires_a_root_owned_executable() {
        let temp = Temp::new();
        let err = require_root_entrypoint(&temp.0, &RealFs).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("缺少监控入口"), "{message}"),
            other => panic!("{other:?}"),
        }
        let entry = temp.0.join("nmd");
        write_exec(&entry, "#!/bin/sh\n", 0o755);
        let err = require_root_entrypoint(&temp.0, &RealFs).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("system 入口"), "{message}"),
            other => panic!("{other:?}"),
        }
    }
}
