//! Linux lifecycle and macOS manager-only installation and release updates.
//!
//! Personal and system directories stay where `install_scope.py` put them.
//! Linux apply and verify call `local-setup.sh`. macOS reload uses macos/control.rs.

use crate::output::{display_path, errno_text, shlex_quote, spawn_error, Channel, Fail};
use crate::scope_install::{self, paths};
use std::collections::HashMap;
use std::ffi::{CString, OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

const REPOSITORY: &str = "https://github.com/zzzhty/network-monitor-and-diagnostics.git";
const ASSETS: [&str; 3] = ["mihomo.deb", "geoip.metadb", "GeoSite.dat"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BootstrapOptions {
    pub system: bool,
    pub home: Option<PathBuf>,
    pub repository: Option<String>,
    pub bin_dir: Option<PathBuf>,
    pub manager_only: bool,
    pub no_path: bool,
}

struct Call<'a> {
    euid: u32,
    sudo_user: bool,
    profile_home: &'a Path,
    print: &'a dyn Fn(&str),
    external: &'a dyn Fn(&[String]) -> Result<(), Fail>,
}

pub(crate) struct LockGuard {
    file: File,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        // A concurrent fork can retain the open file description until exec,
        // even though the descriptor is close-on-exec. End the lock at the
        // transaction boundary, not when the last inherited descriptor closes.
        unsafe { libc::flock(self.file.as_raw_fd(), libc::LOCK_UN) };
    }
}

#[cfg(target_os = "linux")]
pub fn monitor_cli(root: &Path, action: &str, remove_cli: bool) -> i32 {
    finish((|| {
        crate::managed::require_managed(root, "linux")?;
        let _lock = lock(&root.join(".git/nmd.lock"))?;
        let scope = crate::managed::scope_name(root, "linux")?;
        let config = setting_get(root, "configDir")?;
        scope_install::manage_monitor(
            root,
            &scope,
            Path::new(&config),
            action,
            current_euid_or_max(),
            &live_external,
        )?;
        if action == "uninstall" {
            setting_set(root, "monitorInstalled", "false")?;
            if remove_cli {
                let bin = PathBuf::from(setting_get(root, "binDir")?);
                if !bin.is_absolute() {
                    return Err(msg("命令目录必须是绝对路径。"));
                }
                let link = bin.join("nmd");
                if is_symlink(&link) && link_target(&link)? == root.join("nmd") {
                    fs::remove_file(&link).map_err(|e| py_os(&e, &link))?;
                }
                live_print("已卸载 monitor 和所属命令链接；保留代码、配置与历史，不影响 mihomo/tailscaled。\n");
            }
        }
        Ok(())
    })())
}

#[cfg(target_os = "linux")]
pub fn network_cli(root: &Path, cmd: &str) -> i32 {
    finish((|| {
        crate::managed::require_managed(root, "linux")?;
        let read_only = matches!(cmd, "status" | "check" | "verify" | "logs" | "diagnostics");
        let _guard = if read_only {
            None
        } else {
            Some(lock(&root.join(".git/nmd.lock"))?)
        };
        if cmd == "status" {
            let scope = crate::managed::scope_name(root, "linux")?;
            let remote = git(root, &["remote", "get-url", "origin"])?;
            let head = git(root, &["rev-parse", "--short", "HEAD"])?;
            let applied = setting_get(root, "appliedRevision")?;
            let pending = setting_get(root, "pendingApply")?;
            let state = if git(root, &["status", "--porcelain"])?.is_empty() {
                "干净"
            } else {
                "有修改"
            };
            live_print(&format!("安装范围: {scope}\n管理目录: {}\n远端: {remote}\n管理版本: {head}\n上次部署并验证的版本: {}\n待应用: {}\n工作区: {state}\n",display_path(root),if applied.is_empty(){"尚未记录"}else{&applied},if pending.is_empty(){"true"}else{&pending}));
        }
        network_command(root, cmd)
    })())
}

pub fn apply_cli(root: &Path) -> i32 {
    finish(apply_body(root))
}

pub fn install_cli(root: &Path) -> i32 {
    finish(install_body(root, current_euid_or_max(), &live_external))
}

pub fn update_cli(root: &Path, check_only: bool) -> i32 {
    finish(update_body(root, check_only, &live_print))
}

pub fn adopt_cli(root: &Path, system: bool) -> i32 {
    finish(adopt_body(root, system, current_euid_or_max(), &live_print))
}

pub fn bootstrap_cli(source: &Path, options: &BootstrapOptions) -> i32 {
    #[cfg(target_os = "macos")]
    if options.system || !options.manager_only {
        return msg("macOS 仅支持个人范围 --manager-only 安装；网络部署与采集服务仍仅限 Linux。")
            .render();
    }
    let home = crate::managed::home_dir();
    finish(bootstrap_at(
        source,
        options,
        &Call {
            euid: current_euid_or_max(),
            sudo_user: env_nonempty("SUDO_USER"),
            profile_home: &home,
            print: &live_print,
            external: &live_external,
        },
    ))
}

fn live_print(text: &str) {
    let _ = crate::output::write_stdout(text);
}

fn live_external(argv: &[String]) -> Result<(), Fail> {
    run_argv(argv, false).map(|_| ())
}

fn finish(result: Result<(), Fail>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(err) => err.render(),
    }
}

fn current_euid_or_max() -> u32 {
    crate::output::current_euid().unwrap_or(u32::MAX)
}

fn env_nonempty(key: &str) -> bool {
    std::env::var(key)
        .map(|value| !value.is_empty())
        .unwrap_or(false)
}

fn msg(text: impl Into<String>) -> Fail {
    Fail::Message(text.into())
}

fn py_os(err: &io::Error, path: &Path) -> Fail {
    Fail::Message(errno_text(err, &display_path(path)))
}

fn apply_body(root: &Path) -> Result<(), Fail> {
    let root = resolve_path(root);
    crate::managed::require_managed(&root, "linux")?;
    let _lock = lock(&root.join(".git/nmd.lock"))?;
    apply_locked(&root, || {
        ensure_assets(&root)?;
        network_command(&root, "apply")?;
        network_command(&root, "verify")
    })
}

pub(crate) fn apply_locked(
    root: &Path,
    activate: impl FnOnce() -> Result<(), Fail>,
) -> Result<(), Fail> {
    setting_set(root, "pendingApply", "true")?;
    activate()?;
    let head = git(root, &["rev-parse", "HEAD"])?;
    setting_set(root, "appliedRevision", &head)?;
    setting_set(root, "pendingApply", "false")
}

#[cfg(target_os = "linux")]
pub(crate) fn dashboard_apply(root: &Path, node: Option<&str>) -> crate::jsonutil::Json {
    dashboard_apply_with(root, node, Path::new("/usr/bin/pkexec"))
}

#[cfg(target_os = "linux")]
fn dashboard_apply_with(root: &Path, node: Option<&str>, pkexec: &Path) -> crate::jsonutil::Json {
    use crate::jsonutil::Json;
    let fail = |error: &str, applied: bool| {
        Json::object([
            ("status", Json::String("failed".into())),
            ("applied", Json::Bool(applied)),
            ("error", Json::String(error.into())),
        ])
    };
    if current_euid_or_max() == 0
        || !matches!(crate::managed::linux_scope(root).as_deref(), Ok("user"))
    {
        return fail("deployment_unavailable", false);
    }
    if crate::managed::require_managed(root, "linux").is_err() {
        return fail("deployment_failed", false);
    }
    let _guard = match lock(&root.join(".git/nmd.lock")) {
        Ok(guard) => guard,
        Err(Fail::Message(error)) if error == LOCK_BUSY => return fail("deployment_busy", false),
        Err(_) => return fail("deployment_failed", false),
    };
    let Ok(sources) = source_directory(root) else {
        return fail("deployment_failed", false);
    };
    if let Some(name) = node {
        match crate::egress::deployment::known_node(root, &sources, name) {
            Ok(true) => {}
            Ok(false) => return fail("node_not_found", false),
            Err(_) => return fail("deployment_failed", false),
        }
    }
    // Keep all helper output away from the dashboard process' public streams.
    // Only fixed status codes cross this boundary.
    let mut error = "deployment_failed";
    let result = apply_locked(root, || {
        if ASSETS.iter().any(|name| !root.join(name).is_file()) {
            let status = quiet_status(Command::new("bash").arg(root.join("fetch-assets.sh")))
                .map_err(|_| msg(error))?;
            if !status.success() {
                return Err(msg(error));
            }
        }
        let setup = root.join("local-setup.sh");
        let auth = quiet_status(
            Command::new(pkexec)
                .arg("--disable-internal-agent")
                .arg(&setup)
                .arg("apply")
                .arg("--sources-dir")
                .arg(&sources),
        );
        match auth {
            Ok(status) if status.success() => {}
            Ok(status) if matches!(status.code(), Some(126 | 127)) => {
                error = "deployment_authorization_incomplete";
                return Err(msg(error));
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                error = "deployment_authorization_unavailable";
                return Err(msg(error));
            }
            _ => return Err(msg(error)),
        }
        let verified = quiet_status(
            Command::new("bash")
                .arg(setup)
                .arg("verify")
                .arg("--sources-dir")
                .arg(&sources),
        )
        .map_err(|_| msg(error))?;
        if verified.success() {
            Ok(())
        } else {
            Err(msg(error))
        }
    });
    if result.is_err() {
        return fail(error, false);
    }
    if node
        .is_some_and(|name| crate::egress::deployment::select_node(root, &sources, name).is_err())
    {
        return fail("deployment_selection_failed", true);
    }
    Json::object([
        ("status", Json::String("succeeded".into())),
        ("applied", Json::Bool(true)),
    ])
}

#[cfg(target_os = "linux")]
fn quiet_status(cmd: &mut Command) -> io::Result<ExitStatus> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
}

fn install_body(
    root: &Path,
    euid: u32,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<(), Fail> {
    let root = resolve_path(root);
    crate::managed::require_managed(&root, "linux")?;
    let _lock = lock(&root.join(".git/nmd.lock"))?;
    monitor_install_locked(&root, euid, external)
}

fn monitor_install_locked(
    root: &Path,
    euid: u32,
    external: &dyn Fn(&[String]) -> Result<(), Fail>,
) -> Result<(), Fail> {
    let scope = crate::managed::scope_name(root, "linux")?;
    let config = setting_get(root, "configDir")?;
    let state = setting_get(root, "stateDir")?;
    scope_install::install_monitor(
        root,
        &scope,
        Path::new(&config),
        Path::new(&state),
        euid,
        external,
    )?;
    setting_set(root, "monitorInstalled", "true")
}

fn update_body(root: &Path, check_only: bool, print: &dyn Fn(&str)) -> Result<(), Fail> {
    let root = resolve_path(root);
    let platform = crate::capabilities::host_platform();
    crate::managed::require_managed(&root, platform)?;
    let _lock = lock(&root.join(".git/nmd.lock"))?;
    clean(&root)?;
    git(
        &root,
        &[
            "fetch",
            "--no-tags",
            "origin",
            "refs/heads/main:refs/remotes/origin/main",
        ],
    )?;
    let previous = git(&root, &["rev-parse", "HEAD"])?;
    let target = git(&root, &["rev-parse", "origin/main"])?;
    if !ancestor(&root, &previous, &target)? {
        return Err(msg(
            "本地与远端历史分叉或远端回退；未切换版本，禁止自动 reset。",
        ));
    }
    print(&format!("当前版本: {previous}\n远端版本: {target}\n"));
    if check_only {
        let label = if previous != target {
            "有更新"
        } else {
            "已是最新版本"
        };
        print(&format!("{label}\n"));
        if setting_get(&root, "pendingApply")? == "true" {
            if platform == "macos" {
                print("当前安装仍待应用；运行 nmd apply。已安装常驻守护时，会先做只读预检，通过后才执行 daemon restart。\n");
            } else {
                print("当前安装仍待系统部署；运行 nmd apply 部署配置。它不升级已有的 /usr/bin/mihomo。\n");
            }
        }
        return Ok(());
    }
    if previous != target {
        let temp = TempDir::create("nmd-update-")?;
        let candidate = temp.path.join("candidate");
        git(
            &root,
            &[
                "worktree",
                "add",
                "--detach",
                &display_path(&candidate),
                &target,
            ],
        )?;
        let checked = validate_candidate(&root, &candidate);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let native = candidate.join("apps/nmd/Cargo.toml").is_file();
        git(
            &root,
            &["worktree", "remove", "--force", &display_path(&candidate)],
        )?;
        checked?;
        clean(&root)?;
        if git(&root, &["rev-parse", "HEAD"])? != previous {
            return Err(msg("校验期间安装版本被其他程序修改；未更新。"));
        }
        let previous_pending = setting_get(&root, "pendingApply")?;
        setting_set(&root, "pendingApply", "true")?;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let publication = if native {
            match crate::release::Publication::publish(&root) {
                Ok(change) => Some(change),
                Err(err) => {
                    restore_pending(&root, &previous_pending)?;
                    return Err(err);
                }
            }
        } else {
            None
        };
        if let Err(err) = git(&root, &["merge", "--ff-only", &target]) {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if let Some(change) = publication {
                change.restore()?;
            }
            restore_pending(&root, &previous_pending)?;
            return Err(err);
        }
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if previous == target
        && root.join("apps/nmd/Cargo.toml").is_file()
        && crate::release::can_repair(&root, &target)
    {
        validate_code(&root)?;
        crate::release::Publication::publish(&root)?;
        print("已从同版本发布产物修复安装入口。\n");
    }
    print("代码更新完成。没有部署网络配置，没有更换 mihomo，也没有重启服务。\n");
    #[cfg(target_os = "macos")]
    {
        if setting_get(&root, "desktopInstalled")? == "true" {
            print("桌面壳仍是已安装的那一份；这次更新没有重装 ~/Applications 里的应用，菜单名和目录大小写也不会变。需要时运行 nmd desktop install（无 sudo，会构建）。\n");
        }
        if matches!(crate::macos::cli::receipt(&root), Ok(Some(_))) {
            print("常驻守护仍在运行旧代码；执行 nmd apply 会先做只读预检，通过后才重载（即 nmd macos daemon restart，先 stop 再 start）。若当时有接管，stop 会回退网络；on_boot 为 true 时，新的一次开机可能开始接管。\n");
        }
    }
    #[cfg(not(target_os = "macos"))]
    print(
        "要部署当前配置，运行 nmd apply。要升级本机核心和地理数据，运行 nmd mihomo-update。要只升级地理数据，运行 nmd geo-update。\n",
    );
    Ok(())
}

fn validate_candidate(root: &Path, candidate: &Path) -> Result<(), Fail> {
    validate_code(candidate)?;
    if crate::managed::scope_name(root, crate::capabilities::host_platform())? == "system" {
        crate::managed::trusted_system_tree(candidate, false)?;
    }
    Ok(())
}

fn adopt_body(root: &Path, system: bool, euid: u32, print: &dyn Fn(&str)) -> Result<(), Fail> {
    let root = resolve_path(root);
    let scope = if system { "system" } else { "user" };
    if !crate::managed::recorded_home(&root)? {
        return Err(msg(
            "adopt 只适用于路径未变化的旧管理安装；不能直接 mv 安装目录。",
        ));
    }
    if file_uid(&root)? != euid {
        return Err(msg("必须由安装所属用户执行 adopt。"));
    }
    let old = setting_get(&root, "scope")?;
    if !old.is_empty() && old != scope {
        return Err(msg(
            "adopt 不能切换 scope；请卸载旧 monitor 后在新路径显式安装。",
        ));
    }
    let defaults = paths(scope, None)?;
    if scope == "system" && (euid != 0 || !same_path(&root, &defaults.home)) {
        return Err(msg(
            "系统 adopt 要求 root-owned /opt/nmd；旧个人目录不能直接改为系统模式。",
        ));
    }
    if scope == "system" {
        crate::managed::trusted_system_tree(&root, true)?;
    }
    let _lock = lock(&root.join(".git/nmd.lock"))?;
    setting_set(&root, "scope", scope)?;
    if setting_get(&root, "configDir")?.is_empty() {
        setting_set(&root, "configDir", &display_path(&defaults.config_dir))?;
    }
    if setting_get(&root, "stateDir")?.is_empty() {
        setting_set(&root, "stateDir", &display_path(&defaults.state_dir))?;
    }
    print("已明确记录 scope；现有网络与监控数据未改变。\n");
    Ok(())
}

fn bootstrap_at(source: &Path, options: &BootstrapOptions, call: &Call<'_>) -> Result<(), Fail> {
    let scope = if options.system { "system" } else { "user" };
    if scope == "user" && call.sudo_user {
        return Err(msg(
            "个人安装请去掉 sudo；sudo 不会选择系统模式。系统安装需显式 --system。",
        ));
    }
    if scope == "system" && call.euid != 0 {
        return Err(msg("--system 需要管理员显式以 root 运行安装器。"));
    }
    let defaults = paths(scope, None)?;
    let home = options
        .home
        .clone()
        .unwrap_or_else(|| defaults.home.clone());
    let bin_dir = options
        .bin_dir
        .clone()
        .unwrap_or_else(|| defaults.bin_dir.clone());
    if scope == "system"
        && (!same_path(&home, &defaults.home) || !same_path(&bin_dir, &defaults.bin_dir))
    {
        return Err(msg(
            "系统安装固定使用 /opt/nmd 和 /usr/local/bin，不能指向个人可写路径。",
        ));
    }
    let home_arg = expand_user(&home);
    if is_symlink(&home_arg) {
        return Err(msg(format!(
            "安装目录必须是独立克隆，不能是符号链接: {}",
            display_path(&home_arg)
        )));
    }
    let root = resolve_path(&home_arg);
    let source = resolve_path(source);
    if root == source || root.starts_with(&source) {
        return Err(msg("安装目录必须独立于当前源码仓库。"));
    }
    let bindir = resolve_path(&expand_user(&bin_dir));
    if scope == "system" {
        reject_system_parents(&root, &bindir)?;
    }
    preflight_links(&root, &bindir)?;
    let _outer = lock(&install_lock(&root)?)?;
    if path_exists(&root) {
        let platform = crate::capabilities::host_platform();
        crate::managed::require_managed(&root, platform)?;
        if crate::managed::scope_name(&root, platform)? != scope {
            return Err(msg(
                "不能原地切换 scope；先卸载旧 monitor，再显式迁移到新安装。",
            ));
        }
        clean(&root)?;
        if git(&root, &["remote", "get-url", "origin"])? != repository_url(options) {
            return Err(msg("安装目录的 origin 与请求仓库不同；未修改。"));
        }
        (call.print)("已有管理安装，保留当前版本；拉取新版本请使用 nmd update。\n");
    } else {
        if let Some(parent) = root.parent() {
            fs::create_dir_all(parent).map_err(|err| py_os(&err, parent))?;
        }
        let parent = root.parent().unwrap_or(Path::new("/"));
        let temp = unique_dir(parent, ".nmd-clone-")?;
        let stage = temp.path.join("repo");
        let cloned = clone_repository(&repository_url(options), &stage);
        let validated = cloned.and_then(|()| {
            validate_code(&stage)?;
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if stage.join("apps/nmd/Cargo.toml").is_file() {
                crate::release::Publication::publish(&stage)?;
            }
            Ok(())
        });
        let renamed =
            validated.and_then(|()| fs::rename(&stage, &root).map_err(|err| py_os(&err, &root)));
        drop(temp);
        renamed?;
        setting_set(&root, "home", &display_path(&root))?;
        setting_set(&root, "scope", scope)?;
        setting_set(&root, "configDir", &display_path(&defaults.config_dir))?;
        setting_set(&root, "stateDir", &display_path(&defaults.state_dir))?;
        setting_set(&root, "pendingApply", "true")?;
    }
    if scope == "system" {
        crate::managed::trusted_system_tree(&root, true)?;
    }
    let _inner = lock(&root.join(".git/nmd.lock"))?;
    install_links(
        &root,
        &bindir,
        scope == "user" && !options.no_path,
        call.profile_home,
        call.print,
    )?;
    if options.manager_only {
        #[cfg(target_os = "macos")]
        (call.print)("管理安装已就绪。常驻守护要先写入真实地址的 daemon.json，顺序见 docs/macos.md。可选：nmd desktop install 安装桌面壳。不部署网络。\n");
        #[cfg(not(target_os = "macos"))]
        (call.print)(
            "管理安装已就绪；运行 nmd monitor install 安装采集服务。网络配置仅由 nmd apply 显式应用。\n",
        );
    } else {
        monitor_install_locked(&root, call.euid, call.external)?;
    }
    Ok(())
}

fn repository_url(options: &BootstrapOptions) -> String {
    if let Some(value) = &options.repository {
        return value.clone();
    }
    match std::env::var("NMD_REPOSITORY") {
        Ok(value) => value,
        Err(_) => REPOSITORY.to_string(),
    }
}

fn clone_repository(url: &str, stage: &Path) -> Result<(), Fail> {
    run_argv(
        &[
            "git".into(),
            "clone".into(),
            "--branch".into(),
            "main".into(),
            "--single-branch".into(),
            "--".into(),
            url.into(),
            display_path(stage),
        ],
        false,
    )
    .map(|_| ())
}

fn restore_pending(root: &Path, previous: &str) -> Result<(), Fail> {
    if !previous.is_empty() {
        return setting_set(root, "pendingApply", previous);
    }
    match run_cmd(
        &[
            "git".into(),
            "config".into(),
            "--file".into(),
            display_path(&root.join(".git/config")),
            "--unset".into(),
            "nmd.pendingApply".into(),
        ],
        false,
    ) {
        Ok(_) | Err(Fail::Command { .. }) => Ok(()),
        Err(err) => Err(err),
    }
}

fn clean(root: &Path) -> Result<(), Fail> {
    if !git(root, &["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
        return Err(msg(
            "管理安装中存在未提交的修改；请先保存并处理这些修改，更新不会覆盖它们。",
        ));
    }
    if git(root, &["branch", "--show-current"])? != "main" {
        return Err(msg("管理安装必须位于 main 分支；请先检查本地分支状态。"));
    }
    Ok(())
}

pub(crate) fn ensure_assets(root: &Path) -> Result<(), Fail> {
    let missing = ASSETS.iter().any(|name| !root.join(name).is_file());
    if missing {
        run_argv(
            &["bash".into(), display_path(&root.join("fetch-assets.sh"))],
            false,
        )?;
    }
    Ok(())
}

fn source_directory(root: &Path) -> Result<PathBuf, Fail> {
    if crate::managed::recorded_home(root)? {
        let _ = crate::managed::scope_name(root, "linux")?;
        let config = setting_get(root, "configDir")?;
        return Ok(PathBuf::from(config).join("egress"));
    }
    Ok(paths("user", None)?.config_dir.join("egress"))
}

fn network_command(root: &Path, command: &str) -> Result<(), Fail> {
    let sources = source_directory(root)?;
    run_argv(
        &[
            "bash".into(),
            display_path(&root.join("local-setup.sh")),
            command.into(),
            "--sources-dir".into(),
            display_path(&sources),
        ],
        false,
    )
    .map(|_| ())
}

fn validate_code(root: &Path) -> Result<(), Fail> {
    for name in ["install.sh", "nmd", "local-setup.sh"] {
        run_argv(
            &["bash".into(), "-n".into(), display_path(&root.join(name))],
            false,
        )?;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if root.join("apps/nmd/Cargo.toml").is_file()
        || !python_files(root)?.is_empty()
        || cfg!(target_os = "macos") && crate::release::validated_build()
    {
        if root.join("scripts/nmd-admin.sh").is_file() {
            run_argv(
                &[
                    "bash".into(),
                    "-n".into(),
                    display_path(&root.join("scripts/nmd-admin.sh")),
                ],
                false,
            )?;
        }
        if !git(root, &["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
            return Err(msg("候选检出含本地改动，未安装。"));
        }
        crate::release::validate(root, &git(root, &["rev-parse", "HEAD"])?)?;
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn python_files(root: &Path) -> Result<Vec<PathBuf>, Fail> {
    let dir = root.join("scripts");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|err| py_os(&err, &dir))? {
        let entry = entry.map_err(|err| py_os(&err, &dir))?;
        if entry.file_name().to_string_lossy().ends_with(".py") {
            files.push(entry.path());
        }
    }
    Ok(files)
}

fn preflight_links(root: &Path, bindir: &Path) -> Result<(), Fail> {
    let path = bindir.join("nmd");
    if !exists_or_symlink(&path) {
        return Ok(());
    }
    if !is_symlink(&path) || link_target(&path)? != root.join("nmd") {
        return Err(msg(format!(
            "命令路径已被占用，未覆盖: {}",
            display_path(&path)
        )));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn repair_links(root: &Path) -> Result<(), Fail> {
    crate::managed::require_managed(root, "linux")?;
    let _lock = lock(&root.join(".git/nmd.lock"))?;
    install_links(
        root,
        Path::new(&setting_get(root, "binDir")?),
        crate::managed::linux_scope(root)? == "user",
        &crate::managed::home_dir(),
        &live_print,
    )
}

fn install_links(
    root: &Path,
    bindir: &Path,
    register_path: bool,
    profile_home: &Path,
    print: &dyn Fn(&str),
) -> Result<(), Fail> {
    preflight_links(root, bindir)?;
    fs::create_dir_all(bindir).map_err(|err| py_os(&err, bindir))?;
    let path = bindir.join("nmd");
    let target = root.join("nmd");
    if is_symlink(&path) && link_target(&path)? != target {
        fs::remove_file(&path).map_err(|err| py_os(&err, &path))?;
    }
    if !is_symlink(&path) {
        std::os::unix::fs::symlink(&target, &path).map_err(|err| py_os(&err, &path))?;
    }
    let executable = access_x(&path);
    let is_file = fs::metadata(&path)
        .map(|meta| meta.is_file())
        .unwrap_or(false);
    if !is_file || !executable || resolve_path(&path) != target {
        return Err(msg(format!(
            "新命令入口校验失败，未清理旧命令: {}",
            display_path(&path)
        )));
    }
    if register_path && !path_contains(&display_path(bindir)) {
        register_profile(bindir, profile_home, print)?;
    }
    setting_set(root, "binDir", &display_path(bindir))?;
    print(&format!(
        "命令入口: {}/nmd -> {}/nmd\n",
        display_path(bindir),
        display_path(root)
    ));
    Ok(())
}

fn register_profile(bindir: &Path, profile_home: &Path, print: &dyn Fn(&str)) -> Result<(), Fail> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let name = Path::new(&shell)
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("");
    let file = match name {
        "zsh" => ".zshrc",
        "bash" => ".bashrc",
        _ => ".profile",
    };
    let profile = profile_home.join(file);
    let line = format!(
        "export PATH={}:\"$PATH\"",
        shlex_quote(&display_path(bindir))
    );
    let previous = if profile.exists() {
        fs::read_to_string(&profile).map_err(|err| py_os(&err, &profile))?
    } else {
        String::new()
    };
    if !contains_line(&previous, &line) {
        let mut handle = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&profile)
            .map_err(|err| py_os(&err, &profile))?;
        write!(handle, "\n# NMD commands\n{line}\n").map_err(|err| py_os(&err, &profile))?;
    }
    print(&format!(
        "已注册 PATH: {}；当前终端执行：{line}\n",
        display_path(&profile)
    ));
    Ok(())
}

fn contains_line(text: &str, line: &str) -> bool {
    text.split(['\n', '\r']).any(|item| item == line)
}

fn path_contains(bindir: &str) -> bool {
    std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).any(|item| item.as_os_str() == OsStr::new(bindir)))
        .unwrap_or(false)
}

fn link_target(path: &Path) -> Result<PathBuf, Fail> {
    let raw = fs::read_link(path).map_err(|err| py_os(&err, path))?;
    let joined = if raw.is_absolute() {
        raw
    } else {
        path.parent().unwrap_or(Path::new("/")).join(raw)
    };
    Ok(absolute_lexical(&joined))
}

fn access_x(path: &Path) -> bool {
    let Ok(text) = CString::new(path.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    // SAFETY: access(2) only checks the real user's permission and does not follow the pointer after return.
    unsafe { libc::access(text.as_ptr(), libc::X_OK) == 0 }
}

fn reject_system_parents(root: &Path, bindir: &Path) -> Result<(), Fail> {
    let mut chain = parents_of(root);
    chain.push(bindir.to_path_buf());
    chain.extend(parents_of(bindir));
    for path in chain {
        if !path_exists(&path) {
            continue;
        }
        let meta = fs::symlink_metadata(&path).map_err(|err| py_os(&err, &path))?;
        let mode = mode_bits(meta_mode(&meta));
        if meta.file_type().is_symlink() || meta_uid(&meta) != 0 || mode & 0o022 != 0 {
            return Err(msg(format!(
                "系统安装父目录不可信: {}",
                display_path(&path)
            )));
        }
    }
    Ok(())
}

fn parents_of(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut current = path.parent().map(Path::to_path_buf);
    while let Some(path) = current {
        let next = if path.as_os_str() == "/" {
            None
        } else {
            path.parent().map(Path::to_path_buf)
        };
        out.push(path);
        current = next;
    }
    out
}

fn install_lock(root: &Path) -> Result<PathBuf, Fail> {
    let parent = root
        .parent()
        .ok_or_else(|| msg("安装目录必须是独立克隆，不能是符号链接: /"))?;
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    let stripped = name.trim_start_matches('.');
    Ok(parent.join(format!(".{stripped}.install.lock")))
}

const LOCK_BUSY: &str = "另一个安装/更新/管理操作正在运行，请稍后重试。";

pub(crate) fn lock(path: &Path) -> Result<LockGuard, Fail> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| py_os(&err, parent))?;
    }
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(path)
        .map_err(|err| py_os(&err, path))?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        let err = io::Error::last_os_error();
        if is_lock_busy(&err) {
            return Err(msg(LOCK_BUSY));
        }
        return Err(py_os(&err, path));
    }
    Ok(LockGuard { file })
}

fn is_lock_busy(err: &io::Error) -> bool {
    let Some(code) = err.raw_os_error() else {
        return false;
    };
    code == libc::EAGAIN || code == libc::EWOULDBLOCK
}

pub(crate) fn setting_get(root: &Path, key: &str) -> Result<String, Fail> {
    crate::managed::git_config_get(root, key, Channel::Version)
}

pub(crate) fn setting_set(root: &Path, key: &str, value: &str) -> Result<(), Fail> {
    run_argv(
        &[
            "git".into(),
            "config".into(),
            "--file".into(),
            display_path(&root.join(".git/config")),
            format!("nmd.{key}"),
            value.into(),
        ],
        false,
    )
    .map(|_| ())
}

fn git(root: &Path, args: &[&str]) -> Result<String, Fail> {
    let mut argv = vec!["git".to_string(), "-C".to_string(), display_path(root)];
    argv.extend(args.iter().copied().map(str::to_string));
    run_argv(&argv, true)
}

fn ancestor(root: &Path, previous: &str, target: &str) -> Result<bool, Fail> {
    let ran = run_cmd(
        &[
            "git".into(),
            "-C".into(),
            display_path(root),
            "merge-base".into(),
            "--is-ancestor".into(),
            previous.into(),
            target.into(),
        ],
        false,
    )?;
    Ok(ran.status.success())
}

struct Ran {
    status: ExitStatus,
    stdout: String,
}

fn run_argv(argv: &[String], capture: bool) -> Result<String, Fail> {
    let ran = run_cmd(argv, capture)?;
    if ran.status.success() {
        return Ok(ran.stdout);
    }
    Err(Fail::Command {
        code: exit_code(&ran.status),
        argv: argv.to_vec(),
    })
}

fn run_cmd(argv: &[String], capture: bool) -> Result<Ran, Fail> {
    if argv.is_empty() {
        return Err(msg("命令失败"));
    }
    let mut command = Command::new(&argv[0]);
    command.args(&argv[1..]);
    if capture {
        command.stdout(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .map_err(|err| spawn_error(&argv[0], &err, Channel::Version))?;
    let mut stdout = String::new();
    if capture {
        if let Some(mut pipe) = child.stdout.take() {
            let mut buf = Vec::new();
            let _ = io::copy(&mut pipe, &mut buf);
            stdout = String::from_utf8_lossy(&buf).trim().to_string();
        }
    }
    let status = child
        .wait()
        .map_err(|err| spawn_error(&argv[0], &err, Channel::Version))?;
    Ok(Ran { status, stdout })
}

fn exit_code(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    use std::os::unix::process::ExitStatusExt;
    if let Some(signal) = status.signal() {
        return -signal;
    }
    1
}

fn file_uid(path: &Path) -> Result<u32, Fail> {
    Ok(meta_uid(
        &fs::metadata(path).map_err(|err| py_os(&err, path))?,
    ))
}

fn meta_uid(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    meta.uid()
}

fn meta_mode(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    meta.mode()
}

fn mode_bits(mode: u32) -> u32 {
    mode & 0o7777
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
}

fn exists_or_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn path_exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

fn same_path(left: &Path, right: &Path) -> bool {
    normalize_components(left) == normalize_components(right)
}

fn normalize_components(path: &Path) -> Vec<OsString> {
    path.components()
        .filter_map(|component| match component {
            Component::CurDir => None,
            other => Some(other.as_os_str().to_os_string()),
        })
        .collect()
}

fn expand_user(path: &Path) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    let bytes = path.as_os_str().as_bytes();
    if !bytes.starts_with(b"~") {
        return path.to_path_buf();
    }
    let rest = &bytes[1..];
    let slash = rest
        .iter()
        .position(|byte| *byte == b'/')
        .unwrap_or(rest.len());
    let name = &rest[..slash];
    let tail = if slash < rest.len() {
        &rest[slash + 1..]
    } else {
        b""
    };
    let base = if name.is_empty() {
        crate::managed::home_dir()
    } else {
        match named_home(name) {
            Some(dir) => dir,
            None => return path.to_path_buf(),
        }
    };
    if tail.is_empty() {
        base
    } else {
        base.join(OsStr::from_bytes(tail))
    }
}

fn named_home(name: &[u8]) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let c_name = CString::new(name).ok()?;
    // SAFETY: getpwnam returns a thread-local record. Only pw_dir is copied out.
    let record = unsafe { libc::getpwnam(c_name.as_ptr()) };
    if record.is_null() {
        return None;
    }
    let dir = unsafe { std::ffi::CStr::from_ptr((*record).pw_dir) };
    Some(PathBuf::from(OsStr::from_bytes(dir.to_bytes())))
}

fn resolve_path(path: &Path) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    // Same order as pathlib.Path.expanduser().resolve(): follow each symlink
    // before applying `..`, and keep a missing tail. Lexical collapse first
    // would turn `alias/../nmd` into the wrong directory.
    let path = expand_user(path);
    let mut seen = HashMap::new();
    let (resolved, _) = join_realpath(b"", path.as_os_str().as_bytes(), &mut seen);
    PathBuf::from(OsStr::from_bytes(&py_abspath(&resolved)))
}

fn join_realpath(
    path: &[u8],
    rest_in: &[u8],
    seen: &mut HashMap<Vec<u8>, Option<Vec<u8>>>,
) -> (Vec<u8>, bool) {
    use std::os::unix::ffi::OsStrExt;
    let mut path = path.to_vec();
    let mut rest = rest_in.to_vec();
    if rest.starts_with(b"/") {
        rest.remove(0);
        path = b"/".to_vec();
    }
    while !rest.is_empty() {
        let name = if let Some(index) = rest.iter().position(|byte| *byte == b'/') {
            let name = rest[..index].to_vec();
            rest.drain(..=index);
            name
        } else {
            std::mem::take(&mut rest)
        };
        if name.is_empty() || name == b"." {
            continue;
        }
        if name == b".." {
            if path.is_empty() {
                path = b"..".to_vec();
            } else {
                let (head, tail) = py_split(&path);
                path = if tail == b".." {
                    py_join(&[&head, b"..", b".."])
                } else {
                    head
                };
            }
            continue;
        }
        let newpath = py_join(&[&path, &name]);
        let linked = fs::symlink_metadata(OsStr::from_bytes(&newpath))
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(false);
        if !linked {
            path = newpath;
            continue;
        }
        if let Some(cached) = seen.get(&newpath).cloned() {
            match cached {
                Some(resolved) => {
                    path = resolved;
                    continue;
                }
                None => return (py_join(&[&newpath, &rest]), false),
            }
        }
        seen.insert(newpath.clone(), None);
        let Ok(target) = fs::read_link(OsStr::from_bytes(&newpath)) else {
            path = newpath;
            continue;
        };
        let (resolved, ok) = join_realpath(&path, target.as_os_str().as_bytes(), seen);
        if !ok {
            return (py_join(&[&resolved, &rest]), false);
        }
        seen.insert(newpath, Some(resolved.clone()));
        path = resolved;
    }
    (path, true)
}

fn py_join(parts: &[&[u8]]) -> Vec<u8> {
    let mut path = parts.first().copied().unwrap_or_default().to_vec();
    for part in parts.iter().skip(1) {
        if part.starts_with(b"/") {
            path = part.to_vec();
        } else if path.is_empty() || path.ends_with(b"/") {
            path.extend_from_slice(part);
        } else {
            path.push(b'/');
            path.extend_from_slice(part);
        }
    }
    path
}

fn py_split(path: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let index = path
        .iter()
        .rposition(|byte| *byte == b'/')
        .map(|index| index + 1)
        .unwrap_or(0);
    let mut head = path[..index].to_vec();
    let tail = path[index..].to_vec();
    if !head.is_empty() && head.iter().any(|byte| *byte != b'/') {
        while head.ends_with(b"/") {
            head.pop();
        }
    }
    (head, tail)
}

fn py_abspath(path: &[u8]) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let absolute = if path.starts_with(b"/") {
        path.to_vec()
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        py_join(&[cwd.as_os_str().as_bytes(), path])
    };
    py_normpath(&absolute)
}

fn py_normpath(path: &[u8]) -> Vec<u8> {
    if path.is_empty() {
        return b".".to_vec();
    }
    let (initial, tail) = py_splitroot(path);
    let mut comps: Vec<&[u8]> = Vec::new();
    for comp in tail.split(|byte| *byte == b'/') {
        if comp.is_empty() || comp == b"." {
            continue;
        }
        let dotdot = comp == b"..";
        if !dotdot
            || (initial.is_empty() && comps.is_empty())
            || comps.last().is_some_and(|item| *item == b"..")
        {
            comps.push(comp);
        } else if !comps.is_empty() {
            comps.pop();
        }
    }
    let mut out = initial;
    if !out.is_empty() && !out.ends_with(b"/") && !comps.is_empty() {
        out.push(b'/');
    }
    for (index, comp) in comps.iter().enumerate() {
        if index > 0 {
            out.push(b'/');
        }
        out.extend_from_slice(comp);
    }
    if out.is_empty() {
        b".".to_vec()
    } else {
        out
    }
}

fn py_splitroot(path: &[u8]) -> (Vec<u8>, &[u8]) {
    if !path.starts_with(b"/") {
        (Vec::new(), path)
    } else if path.get(1) != Some(&b'/') || path.get(2) == Some(&b'/') {
        (b"/".to_vec(), &path[1..])
    } else {
        (b"//".to_vec(), &path[2..])
    }
}

fn absolute_lexical(path: &Path) -> PathBuf {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    };
    let mut out = PathBuf::from("/");
    for component in path.components() {
        match component {
            Component::RootDir => out = PathBuf::from("/"),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
                if out.as_os_str().is_empty() {
                    out = PathBuf::from("/");
                }
            }
            Component::Normal(part) => out.push(part),
            Component::Prefix(_) => {}
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from("/")
    } else {
        out
    }
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn create(prefix: &str) -> Result<Self, Fail> {
        unique_dir(&std::env::temp_dir(), prefix)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn unique_dir(parent: &Path, prefix: &str) -> Result<TempDir, Fail> {
    let path = parent.join(format!(
        "{prefix}{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir(&path).map_err(|err| py_os(&err, &path))?;
    Ok(TempDir { path })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;

    static SEQ: AtomicU64 = AtomicU64::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "nmd-life-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            let path = path.canonicalize().unwrap_or(path);
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Fix {
        root_dir: Temp,
        source: PathBuf,
        install: PathBuf,
        bin: PathBuf,
        remote: PathBuf,
        events: PathBuf,
        fail_apply: PathBuf,
        fail_verify: PathBuf,
    }

    impl Fix {
        fn new() -> Self {
            let root_dir = Temp::new();
            let source = root_dir.0.join("source");
            let install = root_dir.0.join("install");
            let bin = root_dir.0.join("bin");
            let remote = root_dir.0.join("origin.git");
            let events = root_dir.0.join("events");
            let fail_apply = root_dir.0.join("fail-apply");
            let fail_verify = root_dir.0.join("fail-verify");
            fs::create_dir_all(source.join("scripts")).unwrap();
            fs::create_dir_all(source.join("examples")).unwrap();
            let template = fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/monitor-local.json"),
            )
            .unwrap();
            fs::write(source.join("examples/monitor-local.json"), template).unwrap();
            write_exec(&source.join("install.sh"), "#!/bin/bash\nexit 0\n");
            write_exec(&source.join("nmd"), "#!/bin/bash\nexit 0\n");
            let setup = format!(
                "#!/bin/bash\nset -euo pipefail\nprintf '%s\\n' \"$1\" >> '{}'\nif [[ $1 == verify && -f '{}' ]]; then exit 44; fi\nif [[ $1 == apply && -f '{}' ]]; then exit 42; fi\n",
                events.display(),
                fail_verify.display(),
                fail_apply.display()
            );
            write_exec(&source.join("local-setup.sh"), &setup);
            let fetch = format!(
                "#!/bin/bash\nset -eu\ncd \"$(dirname \"$0\")\"\nprintf '%s\\n' assets >> '{}'\ntouch mihomo.deb geoip.metadb GeoSite.dat\n",
                events.display()
            );
            write_exec(&source.join("fetch-assets.sh"), &fetch);
            fs::write(source.join("scripts/README"), "fixture\n").unwrap();
            fs::write(
                source.join(".gitignore"),
                "mihomo.deb\ngeoip.metadb\nGeoSite.dat\n",
            )
            .unwrap();
            git_ok(&source, &["init", "-b", "main"]);
            git_ok(&source, &["config", "user.name", "Test"]);
            git_ok(&source, &["config", "user.email", "test@example.invalid"]);
            git_ok(&source, &["config", "commit.gpgsign", "false"]);
            git_ok(&source, &["add", "."]);
            git_ok(&source, &["commit", "-m", "initial"]);
            let remote_text = display_path(&remote);
            git_ok(&root_dir.0, &["init", "--bare", &remote_text]);
            git_ok(&source, &["remote", "add", "origin", &remote_text]);
            git_ok(&source, &["push", "origin", "main"]);
            Self {
                root_dir,
                source,
                install,
                bin,
                remote,
                events,
                fail_apply,
                fail_verify,
            }
        }

        fn options(&self, manager_only: bool) -> BootstrapOptions {
            BootstrapOptions {
                system: false,
                home: Some(self.install.clone()),
                repository: Some(display_path(&self.remote)),
                bin_dir: Some(self.bin.clone()),
                manager_only,
                no_path: true,
            }
        }

        fn bootstrap(&self, manager_only: bool) {
            let home = self.root_dir.0.clone();
            bootstrap_at(
                &self.source,
                &self.options(manager_only),
                &quiet(current_euid_or_max(), false, &home),
            )
            .unwrap();
            git_ok(&self.install, &["config", "user.name", "Test"]);
            git_ok(
                &self.install,
                &["config", "user.email", "test@example.invalid"],
            );
            git_ok(&self.install, &["config", "commit.gpgsign", "false"]);
        }

        fn head(&self, root: &Path) -> String {
            git_out(root, &["rev-parse", "HEAD"])
        }

        fn config(&self, key: &str) -> String {
            git_out(&self.install, &["config", "--get", &format!("nmd.{key}")])
        }

        fn events(&self) -> String {
            if self.events.exists() {
                fs::read_to_string(&self.events).unwrap()
            } else {
                String::new()
            }
        }

        fn advance(&self, kind: &str) -> String {
            match kind {
                "python" => {
                    fs::write(
                        self.source.join("scripts/invalid_candidate.py"),
                        "def broken(:\n",
                    )
                    .unwrap();
                }
                "shell" => {
                    fs::write(self.source.join("local-setup.sh"), "#!/bin/bash\nif then\n")
                        .unwrap();
                }
                _ => fs::write(self.source.join("release.txt"), "next\n").unwrap(),
            }
            git_ok(&self.source, &["add", "."]);
            git_ok(&self.source, &["commit", "-m", kind]);
            git_ok(&self.source, &["push", "origin", "main"]);
            self.head(&self.source)
        }
    }

    fn quiet(euid: u32, sudo_user: bool, home: &Path) -> Call<'_> {
        Call {
            euid,
            sudo_user,
            profile_home: home,
            print: &|_| {},
            external: &|argv| {
                Err(msg(format!(
                    "unexpected command: {}",
                    crate::output::shlex_join(argv)
                )))
            },
        }
    }

    fn write_exec(path: &Path, text: &str) {
        fs::write(path, text).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn git_ok(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} in {}", display_path(root));
    }

    fn git_out(root: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    trait DisplayPath {
        fn display_path(&self) -> String;
    }

    impl DisplayPath for Path {
        fn display_path(&self) -> String {
            display_path(self)
        }
    }

    #[test]
    fn resolve_follows_symlinks_before_dotdot_even_with_missing_components() {
        use std::os::unix::fs::symlink;
        let temp = Temp::new();
        let child = temp.0.join("store/child");
        fs::create_dir_all(&child).unwrap();
        symlink(&child, temp.0.join("alias")).unwrap();
        symlink("store/child", temp.0.join("rel")).unwrap();
        symlink(
            temp.0.join("missing").join("..").join("child"),
            temp.0.join("absdot"),
        )
        .unwrap();
        symlink("store/child/../../store", temp.0.join("weird")).unwrap();
        symlink(temp.0.join("alias"), temp.0.join("mid")).unwrap();
        symlink(temp.0.join("nope"), temp.0.join("broken")).unwrap();
        for (path, expected) in [
            ("no-such/child", "no-such/child"),
            ("alias/../nmd", "store/nmd"),
            ("alias/no-such/../kept", "store/child/kept"),
            ("alias/../no-such", "store/no-such"),
            ("alias/./../nmd", "store/nmd"),
            ("rel/../nmd", "store/nmd"),
            ("absdot/z", "child/z"),
            ("weird/child", "store/child"),
            ("mid/../nmd", "store/nmd"),
            ("broken", "nope"),
            ("broken/child", "nope/child"),
            (".", ""),
        ] {
            assert_eq!(
                resolve_path(&temp.0.join(path)),
                temp.0.join(expected),
                "{path}"
            );
        }
        assert_eq!(
            resolve_path(Path::new("..")),
            fs::canonicalize("..").unwrap()
        );
    }

    #[test]
    fn system_bootstrap_rejects_non_root_before_touching_paths() {
        let temp = Temp::new();
        let home = temp.0.join("should-not-exist");
        let err = bootstrap_at(
            &temp.0,
            &BootstrapOptions {
                system: true,
                home: Some(home.clone()),
                repository: None,
                bin_dir: None,
                manager_only: true,
                no_path: true,
            },
            &quiet(1000, false, &temp.0),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("需要管理员"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(!home.exists());
    }

    #[test]
    fn system_bootstrap_rejects_a_personal_home_when_root() {
        let temp = Temp::new();
        let err = bootstrap_at(
            &temp.0,
            &BootstrapOptions {
                system: true,
                home: Some(temp.0.join("personal")),
                repository: None,
                bin_dir: Some(PathBuf::from("/usr/local/bin")),
                manager_only: true,
                no_path: true,
            },
            &quiet(0, false, &temp.0),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("/opt/nmd"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn user_owned_system_parent_is_rejected() {
        let temp = Temp::new();
        let root = temp.0.join("opt/nmd");
        let bin = temp.0.join("bin");
        let err = reject_system_parents(&root, &bin).unwrap_err();
        match err {
            Fail::Message(message) => {
                assert!(message.contains("父目录不可信"), "{message}");
                assert!(message.contains(&display_path(&temp.0)), "{message}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn symlink_install_home_is_rejected() {
        let temp = Temp::new();
        let target = temp.0.join("real");
        fs::create_dir(&target).unwrap();
        let link = temp.0.join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let err = bootstrap_at(
            &temp.0,
            &BootstrapOptions {
                system: false,
                home: Some(link),
                repository: Some(temp.0.display_path()),
                bin_dir: Some(temp.0.join("bin")),
                manager_only: true,
                no_path: true,
            },
            &quiet(current_euid_or_max(), false, &temp.0),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("符号链接"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn foreign_command_is_not_overwritten() {
        let fix = Fix::new();
        fs::create_dir_all(&fix.bin).unwrap();
        fs::write(fix.bin.join("nmd"), "operator-owned").unwrap();
        let err = bootstrap_at(
            &fix.source,
            &fix.options(true),
            &quiet(current_euid_or_max(), false, &fix.root_dir.0),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("已被占用"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(
            fs::read_to_string(fix.bin.join("nmd")).unwrap(),
            "operator-owned"
        );
        assert!(!fix.install.exists());
    }

    #[test]
    fn sudo_user_does_not_select_system_scope() {
        let temp = Temp::new();
        let home = temp.0.join("home");
        let err = bootstrap_at(
            &temp.0,
            &BootstrapOptions {
                system: false,
                home: Some(home.clone()),
                repository: None,
                bin_dir: Some(temp.0.join("bin")),
                manager_only: true,
                no_path: true,
            },
            &quiet(current_euid_or_max(), true, &temp.0),
        )
        .unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("去掉 sudo"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert!(!home.exists());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn graphical_deployment_authorization_verification_and_busy_fail_closed() {
        use crate::jsonutil::{object_get, Json};
        let fix = Fix::new();
        fix.bootstrap(true);
        let helper = fix.root_dir.0.join("fake-pkexec");
        let apply = |node| dashboard_apply_with(&fix.install, node, &helper);
        let failed = |result: Json, code: &str| {
            assert_eq!(
                object_get(&result, "error").and_then(Json::as_str),
                Some(code),
                "{result:?}"
            );
            assert_eq!(object_get(&result, "applied"), Some(&Json::Bool(false)));
        };
        {
            let _busy = lock(&fix.install.join(".git/nmd.lock")).unwrap();
            failed(apply(None), "deployment_busy");
        }
        failed(apply(Some("missing")), "node_not_found");
        failed(apply(None), "deployment_authorization_unavailable");
        write_exec(
            &helper,
            "#!/bin/bash
echo untrusted
exit 126
",
        );
        failed(apply(None), "deployment_authorization_incomplete");
        assert_eq!(fix.config("pendingApply"), "true");
        write_exec(
            &helper,
            r#"#!/bin/bash
[[ $1 == --disable-internal-agent && $3 == apply && $4 == --sources-dir ]] || exit 2
shift
echo deployment-output
exec "$@"
"#,
        );
        fs::write(&fix.fail_verify, "1").unwrap();
        failed(apply(None), "deployment_failed");
        assert_eq!(fix.config("pendingApply"), "true");
        fs::remove_file(&fix.fail_verify).unwrap();
        let result = apply(None);
        assert_eq!(object_get(&result, "applied"), Some(&Json::Bool(true)));
        assert_eq!(fix.config("pendingApply"), "false");
        assert_eq!(fix.config("appliedRevision"), fix.head(&fix.install));
        assert_eq!(fix.events(), "assets\napply\nverify\napply\nverify\n");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn apply_with_daemon_receipt_leaves_activation_to_restart() {
        let fix = Fix::new();
        fix.bootstrap(true);
        setting_set(&fix.install, "daemonReceipt", r#"{"version":1,"paths":{"root_plist":"/root","user_plist":"/user"},"files":{"root_plist":{},"user_plist":{}}}"#).unwrap();
        let called = std::cell::Cell::new(false);
        assert_eq!(
            crate::macos::cli::apply_with(&fix.install, || {
                called.set(true);
                1
            }),
            1
        );
        assert!(called.get());
        assert_eq!(fix.config("pendingApply"), "true");
        assert!(setting_get(&fix.install, "appliedRevision")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn manager_only_bootstrap_update_and_apply_use_recorded_commands() {
        let fix = Fix::new();
        let printed = Mutex::new(String::new());
        let home = fix.root_dir.0.clone();
        let print = |text: &str| printed.lock().unwrap().push_str(text);
        bootstrap_at(
            &fix.source,
            &fix.options(true),
            &Call {
                euid: current_euid_or_max(),
                sudo_user: false,
                profile_home: &home,
                print: &print,
                external: &|argv| {
                    Err(msg(format!(
                        "unexpected {}",
                        crate::output::shlex_join(argv)
                    )))
                },
            },
        )
        .unwrap();
        assert_eq!(fix.config("home"), display_path(&fix.install));
        assert_eq!(fix.config("scope"), "user");
        assert_eq!(fix.config("pendingApply"), "true");
        assert!(
            fix.root_dir.0.join(".install.install.lock").is_file()
                || install_lock(&fix.install).unwrap().is_file()
        );
        assert_eq!(
            fs::read_link(fix.bin.join("nmd")).unwrap(),
            fix.install.join("nmd")
        );
        apply_body(&fix.install).unwrap();
        assert_eq!(fix.config("pendingApply"), "false");
        assert_eq!(fix.config("appliedRevision"), fix.head(&fix.install));
        assert_eq!(fix.events(), "assets\napply\nverify\n");
        for name in ASSETS {
            fs::remove_file(fix.install.join(name)).unwrap();
        }
        let before = fix.events();
        let old = fix.head(&fix.install);
        printed.lock().unwrap().clear();
        update_body(&fix.install, true, &print).unwrap();
        let check = printed.lock().unwrap().clone();
        assert!(
            check.contains(&format!("当前版本: {old}\n远端版本: {old}\n")),
            "{check}"
        );
        assert!(check.contains("已是最新版本\n"), "{check}");
        assert!(!check.contains("待系统部署"), "{check}");
        assert_eq!(fix.head(&fix.install), old);
        let target = fix.advance("next");
        printed.lock().unwrap().clear();
        update_body(&fix.install, true, &print).unwrap();
        let check = printed.lock().unwrap().clone();
        assert!(check.contains("有更新\n"), "{check}");
        assert_eq!(fix.head(&fix.install), old);
        assert_eq!(fix.config("pendingApply"), "false");
        printed.lock().unwrap().clear();
        update_body(&fix.install, false, &print).unwrap();
        let updated = printed.lock().unwrap().clone();
        assert!(updated.contains("代码更新完成"), "{updated}");
        if cfg!(target_os = "macos") {
            assert!(
                !updated.contains("nmd mihomo-update") && !updated.contains("nmd geo-update"),
                "{updated}"
            );
        } else {
            assert!(updated.contains("nmd mihomo-update"), "{updated}");
            assert!(updated.contains("nmd geo-update"), "{updated}");
        }
        assert_eq!(fix.head(&fix.install), target);
        assert_eq!(fix.config("pendingApply"), "true");
        assert_eq!(fix.config("appliedRevision"), old);
        assert_eq!(fix.events(), before);
        for name in ASSETS {
            assert!(!fix.install.join(name).exists());
        }
        update_body(&fix.install, false, &|_| {}).unwrap();
        assert_eq!(fix.events(), before);
        assert_eq!(fix.config("pendingApply"), "true");
        fs::write(&fix.fail_apply, "1").unwrap();
        let err = apply_body(&fix.install).unwrap_err();
        match err {
            Fail::Command { code, .. } => assert_eq!(code, 42),
            other => panic!("{other:?}"),
        }
        assert_eq!(apply_cli(&fix.install), 42);
        assert_eq!(fix.config("pendingApply"), "true");
        assert_eq!(fix.config("appliedRevision"), old);
        assert_eq!(fix.events(), format!("{before}assets\napply\napply\n"));
        fs::remove_file(&fix.fail_apply).unwrap();
        apply_body(&fix.install).unwrap();
        assert_eq!(fix.config("pendingApply"), "false");
        assert_eq!(fix.config("appliedRevision"), target);
    }

    #[test]
    fn verify_failure_does_not_record_a_revision() {
        let fix = Fix::new();
        fix.bootstrap(true);
        fs::write(&fix.fail_verify, "1").unwrap();
        let err = apply_body(&fix.install).unwrap_err();
        match err {
            Fail::Command { code, .. } => assert_eq!(code, 44),
            other => panic!("{other:?}"),
        }
        assert_eq!(fix.config("pendingApply"), "true");
        let absent = Command::new("git")
            .arg("-C")
            .arg(&fix.install)
            .args(["config", "--get", "nmd.appliedRevision"])
            .output()
            .unwrap();
        assert!(!absent.status.success());
        assert!(absent.stdout.is_empty());
        fs::remove_file(&fix.fail_verify).unwrap();
        apply_body(&fix.install).unwrap();
        assert_eq!(fix.config("pendingApply"), "false");
        assert_eq!(fix.events(), "assets\napply\nverify\napply\nverify\n");
    }

    #[test]
    fn dirty_or_diverged_installation_is_not_overwritten() {
        let fix = Fix::new();
        fix.bootstrap(true);
        let old = fix.head(&fix.install);
        fix.advance("next");
        let user_file = fix.install.join("user-work.txt");
        fs::write(&user_file, "keep this").unwrap();
        let err = update_body(&fix.install, false, &|_| {}).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("未提交"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(fs::read_to_string(&user_file).unwrap(), "keep this");
        assert_eq!(fix.head(&fix.install), old);
        git_ok(&fix.install, &["add", "user-work.txt"]);
        git_ok(&fix.install, &["commit", "-m", "local work"]);
        let diverged = fix.head(&fix.install);
        let err = update_body(&fix.install, false, &|_| {}).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("分叉"), "{message}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(fix.head(&fix.install), diverged);
    }

    #[test]
    fn invalid_candidates_and_a_missing_remote_keep_the_old_installation() {
        for kind in ["python", "shell"] {
            let fix = Fix::new();
            fix.bootstrap(true);
            apply_body(&fix.install).unwrap();
            let old = fix.head(&fix.install);
            let before = fix.events();
            fix.advance(kind);
            let err = update_body(&fix.install, false, &|_| {}).unwrap_err();
            assert!(err_is_failure(&err), "{err:?}");
            assert_eq!(fix.head(&fix.install), old);
            assert_eq!(fix.config("pendingApply"), "false");
            assert_eq!(fix.config("appliedRevision"), old);
            assert_eq!(fix.events(), before);
            let listed = git_out(&fix.install, &["worktree", "list", "--porcelain"]);
            assert_eq!(listed.matches("worktree ").count(), 1, "{listed}");
            git_ok(
                &fix.install,
                &[
                    "remote",
                    "set-url",
                    "origin",
                    &fix.root_dir.0.join("missing.git").display_path(),
                ],
            );
            let err = update_body(&fix.install, false, &|_| {}).unwrap_err();
            assert!(matches!(err, Fail::Command { .. }), "{err:?}");
            assert_eq!(fix.head(&fix.install), old);
            assert_eq!(fix.events(), before);
        }
    }

    fn err_is_failure(err: &Fail) -> bool {
        matches!(err, Fail::Message(_) | Fail::Command { .. })
    }

    #[test]
    fn failed_fast_forward_restores_the_previous_pending_flag() {
        let fix = Fix::new();
        fix.bootstrap(true);
        let head = fix.head(&fix.install);
        git_ok(&fix.install, &["config", "nmd.appliedRevision", &head]);
        let scripts = fix.install.join("scripts");
        for previous in ["unset", "false", "true"] {
            if previous == "unset" {
                let _ = Command::new("git")
                    .arg("-C")
                    .arg(&fix.install)
                    .args(["config", "--unset", "nmd.pendingApply"])
                    .status();
            } else {
                git_ok(&fix.install, &["config", "nmd.pendingApply", previous]);
            }
            let marker = fix.source.join("scripts/README");
            let mut text = fs::read_to_string(&marker).unwrap();
            text.push_str(&format!("\n# {previous}\n"));
            fs::write(&marker, text).unwrap();
            git_ok(&fix.source, &["add", "."]);
            git_ok(&fix.source, &["commit", "-m", previous]);
            git_ok(&fix.source, &["push", "origin", "main"]);
            let before = fs::read_to_string(scripts.join("README")).unwrap();
            fs::set_permissions(&scripts, fs::Permissions::from_mode(0o555)).unwrap();
            let result = update_body(&fix.install, false, &|_| {});
            fs::set_permissions(&scripts, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(result.is_err(), "{result:?}");
            assert_eq!(fix.head(&fix.install), head);
            assert_eq!(fs::read_to_string(scripts.join("README")).unwrap(), before);
            assert_eq!(git_out(&fix.install, &["status", "--porcelain"]), "");
            let got = Command::new("git")
                .arg("-C")
                .arg(&fix.install)
                .args(["config", "--get", "nmd.pendingApply"])
                .output()
                .unwrap();
            if previous == "unset" {
                assert!(!got.status.success());
                assert!(String::from_utf8_lossy(&got.stdout).trim().is_empty());
            } else {
                assert_eq!(String::from_utf8_lossy(&got.stdout).trim(), previous);
            }
            assert_eq!(fix.config("appliedRevision"), head);
        }
    }

    #[test]
    fn lock_is_released_while_an_inherited_description_is_still_open() {
        let temp = Temp::new();
        let path = temp.0.join("duplicated.lock");
        let guard = lock(&path).unwrap();
        // A clone retains the same open file description, as does fork.
        let inherited = guard.file.try_clone().unwrap();
        let busy = matches!(lock(&path), Err(Fail::Message(message)) if message == LOCK_BUSY);
        assert!(busy);
        drop(guard);
        let next = lock(&path);
        drop(inherited);
        assert!(next.is_ok(), "the lock must end with its guard");
    }

    #[test]
    fn a_second_process_holding_the_lock_is_busy() {
        if let Some(path) = std::env::var_os("NMD_TEST_HOLD_LOCK") {
            let lock = std::fs::File::options()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            assert_eq!(
                unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
                0
            );
            println!("lock acquired");
            std::io::Write::flush(&mut std::io::stdout()).unwrap();
            let mut byte = [0];
            std::io::Read::read_exact(&mut std::io::stdin(), &mut byte).unwrap_err();
            drop(lock);
            return;
        }
        let fix = Fix::new();
        fix.bootstrap(true);
        let lock_path = fix.install.join(".git/nmd.lock");
        // Re-enter only this test in the second process. The pipe keeps the
        // lock alive until the parent has observed the rejected update.
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "lifecycle::tests::a_second_process_holding_the_lock_is_busy",
                "--nocapture",
            ])
            .env("NMD_TEST_HOLD_LOCK", &lock_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::BufRead;
        let reader = std::io::BufReader::new(child.stdout.as_mut().unwrap());
        assert!(reader.lines().any(|line| line.unwrap() == "lock acquired"));
        let err = update_body(&fix.install, false, &|_| {});
        drop(child.stdin.take());
        assert!(child.wait_with_output().unwrap().status.success());
        let err = err.unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("另一个"), "{message}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn adopt_records_scope_without_replacing_paths() {
        let fix = Fix::new();
        fix.bootstrap(true);
        let config = fix.config("configDir");
        let state = fix.config("stateDir");
        let printed = Mutex::new(String::new());
        let print = |text: &str| printed.lock().unwrap().push_str(text);
        let err = adopt_body(&fix.install, true, current_euid_or_max(), &print).unwrap_err();
        match err {
            Fail::Message(message) => assert!(message.contains("不能切换 scope"), "{message}"),
            other => panic!("{other:?}"),
        }
        let _ = Command::new("git")
            .arg("-C")
            .arg(&fix.install)
            .args(["config", "--unset", "nmd.scope"])
            .status();
        let err = adopt_body(&fix.install, true, current_euid_or_max(), &print).unwrap_err();
        match err {
            Fail::Message(message) => {
                assert!(message.contains("不能直接改为系统模式"), "{message}")
            }
            other => panic!("{other:?}"),
        }
        adopt_body(&fix.install, false, current_euid_or_max(), &print).unwrap();
        assert_eq!(fix.config("scope"), "user");
        assert_eq!(fix.config("configDir"), config);
        assert_eq!(fix.config("stateDir"), state);
        assert_eq!(
            printed.lock().unwrap().as_str(),
            "已明确记录 scope；现有网络与监控数据未改变。\n"
        );
    }

    #[test]
    fn user_monitor_install_records_systemctl_without_running_it() {
        let fix = Fix::new();
        fix.bootstrap(true);
        let config = fix.root_dir.0.join("config/nmd");
        let state = fix.root_dir.0.join("state/nmd-monitor");
        git_ok(
            &fix.install,
            &["config", "nmd.configDir", &config.display_path()],
        );
        git_ok(
            &fix.install,
            &["config", "nmd.stateDir", &state.display_path()],
        );
        let recorded = Mutex::new(Vec::new());
        let external = |argv: &[String]| {
            recorded.lock().unwrap().push(argv.to_vec());
            Ok(())
        };
        install_body(&fix.install, current_euid_or_max(), &external).unwrap();
        assert_eq!(
            recorded.lock().unwrap().clone(),
            vec![vec![
                "systemctl".to_string(),
                "--user".to_string(),
                "daemon-reload".to_string()
            ]]
        );
        assert_eq!(fix.config("monitorInstalled"), "true");
        assert!(config.join("monitor.json").is_file());
        assert!(state.is_dir());
    }

    #[test]
    fn path_registration_writes_the_profile_under_the_given_home() {
        let fix = Fix::new();
        let profile_home = fix.root_dir.0.join("profile-home");
        fs::create_dir(&profile_home).unwrap();
        let mut options = fix.options(true);
        options.no_path = false;
        let printed = Mutex::new(String::new());
        let print = |text: &str| printed.lock().unwrap().push_str(text);
        bootstrap_at(
            &fix.source,
            &options,
            &Call {
                euid: current_euid_or_max(),
                sudo_user: false,
                profile_home: &profile_home,
                print: &print,
                external: &|argv| {
                    Err(msg(format!(
                        "unexpected {}",
                        crate::output::shlex_join(argv)
                    )))
                },
            },
        )
        .unwrap();
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let name = Path::new(&shell)
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("");
        let file = match name {
            "zsh" => ".zshrc",
            "bash" => ".bashrc",
            _ => ".profile",
        };
        let profile = fs::read_to_string(profile_home.join(file)).unwrap();
        let line = format!(
            "export PATH={}:\"$PATH\"",
            shlex_quote(&display_path(&fix.bin))
        );
        assert!(profile.contains(&line), "{profile}");
        assert!(
            printed.lock().unwrap().contains("已注册 PATH"),
            "{}",
            printed.lock().unwrap()
        );
    }
}
