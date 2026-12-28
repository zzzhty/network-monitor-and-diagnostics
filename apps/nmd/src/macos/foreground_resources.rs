//! Preparation contract for native foreground takeover. The legacy public
//! route is unchanged until the installed lifecycle is verified.
use std::ffi::{CStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use crate::jsonutil::{dumps, object_get, parse_json, upsert, Json};

use super::setup::geodata;
use super::{prepare, profile, rollback, trust};

struct Caller {
    uid: u32,
    home: PathBuf,
}

fn caller_identity(uid: Option<&str>, user: Option<&str>) -> Result<Caller, &'static str> {
    let uid = uid
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|uid| *uid > 0)
        .ok_or("foreground_sudo_caller_required")?;
    let user = user
        .filter(|name| !name.is_empty())
        .ok_or("foreground_sudo_caller_required")?;
    let account = unsafe { libc::getpwuid(uid) };
    if account.is_null() {
        return Err("foreground_sudo_caller_unknown");
    }
    // Copy account data before another libc account lookup can reuse it.
    let account = unsafe { &*account };
    if account.pw_name.is_null()
        || account.pw_dir.is_null()
        || unsafe { CStr::from_ptr(account.pw_name) }.to_bytes() != user.as_bytes()
    {
        return Err("foreground_sudo_caller_mismatch");
    }
    let home = unsafe { CStr::from_ptr(account.pw_dir) }
        .to_str()
        .map_err(|_| "foreground_sudo_caller_unknown")?;
    let home = absolute(Path::new(home))?;
    Ok(Caller { uid, home })
}

fn root_caller() -> Result<Caller, &'static str> {
    if crate::output::current_euid() != Some(0) {
        return Err("not_authorized");
    }
    caller_identity(
        std::env::var("SUDO_UID").ok().as_deref(),
        std::env::var("SUDO_USER").ok().as_deref(),
    )
}

// Explicit user-side preparation, no sudo here. Return a normalized
// argument vector; the trusted installed root entry re-reads all resources.
pub(crate) fn user_prepare(args: &[OsString]) -> i32 {
    let result = (|| {
        let uid = crate::output::current_euid()
            .filter(|uid| *uid != 0)
            .ok_or("root_download_forbidden")?;
        let account = unsafe { libc::getpwuid(uid) };
        if account.is_null() || unsafe { (*account).pw_name.is_null() } {
            return Err("foreground_sudo_caller_unknown");
        }
        let name = unsafe { CStr::from_ptr((*account).pw_name) }
            .to_str()
            .map_err(|_| "foreground_sudo_caller_unknown")?
            .to_owned();
        let caller = caller_identity(Some(&uid.to_string()), Some(&name))?;
        let (command, tail) = args.split_first().ok_or("invalid_arguments")?;
        let action = command.to_str().ok_or("invalid_arguments")?;
        let trial = super::foreground::Trial::parse(action, tail)?;
        let production = [
            caller.home.join(".local/state/nmd-monitor"),
            PathBuf::from("/var/root/.local/state/nmd-monitor"),
        ];
        let resources = Resources::load(&trial, caller.uid, &caller.home, &production)?;
        let handoff = resources.prepare_handoff(&trial, super::setup::download::fetch)?;
        if let Some(code) = super::setup::foreground_gate(
            action,
            &resources.doc,
            &resources.state,
            &resources.geodata,
        )? {
            return Ok(code);
        }
        let text = dumps(&handoff, Some(2)).map_err(|_| "foreground_handoff_invalid")?;
        Ok::<_, &'static str>(crate::output::print_line(&text))
    })();
    match result {
        Ok(code) => code,
        Err(error) => crate::output::error_line(error),
    }
}

// Only trusted installed commands enter this module. The preparation
// entry does not mutate network state or launch services.
pub(super) fn check_installed(args: &[OsString], stage: bool) -> i32 {
    let result = (|| {
        let (caller, _, resources) = load_installed(args)?;
        if stage {
            let _controller = prepare_installed(&caller, &resources)?;
        } else {
            check_legacy(&resources.state)?;
            resources.check_assets(caller.uid, 0)?;
        }
        Ok::<_, &'static str>(())
    })();
    match result {
        Ok(()) => crate::output::print_line(if stage {
            r#"{"result":"native_foreground_resources_staged","network_changed":false}"#
        } else {
            r#"{"result":"native_foreground_resources_ready","network_changed":false}"#
        }),
        Err(error) => crate::output::error_line(error),
    }
}

fn load_installed(
    args: &[OsString],
) -> Result<(Caller, super::foreground::Trial, Resources), &'static str> {
    let caller = root_caller()?;
    let (command, tail) = args.split_first().ok_or("invalid_arguments")?;
    let trial =
        super::foreground::Trial::parse(command.to_str().ok_or("invalid_arguments")?, tail)?;
    let root_home = PathBuf::from("/var/root");
    let production = [
        caller.home.join(".local/state/nmd-monitor"),
        root_home.join(".local/state/nmd-monitor"),
    ];
    let resources = Resources::load(&trial, caller.uid, &caller.home, &production)?;
    Ok((caller, trial, resources))
}

fn check_legacy(state: &Path) -> Result<(), &'static str> {
    legacy_conflicts(state, Path::new(super::plist::SOCKET_PATH), process_alive)?;
    // Known legacy controller names in other state directories. This is
    // discovery, not exclusion against arbitrarily renamed controllers.
    let (code, table) = super::installed::bounded_output(
        &["/bin/ps", "-axo", "pid=,args="].map(String::from),
        std::time::Duration::from_secs(5),
        1024 * 1024,
    )
    .map_err(|_| "legacy_processes_unknown")?;
    if code != 0 {
        return Err("legacy_processes_unknown");
    }
    legacy_process_conflict(&table)
}

fn prepare_installed(caller: &Caller, resources: &Resources) -> Result<fs::File, &'static str> {
    if !super::live::enabled() {
        return Err("prepare_unavailable");
    }
    let controller = super::installed::installed_operation_lock()?;
    super::authority::Authority::installed()?.admit(&resources.state, false)?;
    check_legacy(&resources.state)?;
    resources.read_assets(caller.uid)?;
    if super::phase::recoverable(&super::session::current(&resources.state, 0)?.phase) {
        return Err("rollback_pending");
    }
    provision_state(&resources.state, 0, |path| {
        require_state_location(path)?;
        super::plist::ancestors_trusted(&super::installed::ancestor_metas(path)?)
    })?;
    resources.stage_assets(caller.uid, 0)?;
    check_legacy(&resources.state)?;
    Ok(controller)
}

// This is a separately enabled manual-only experiment, not the public
// foreground route. An administrator must retire old mutation entry points
// and resolve their state before authorizing a bounded trial.
const TRIAL_MARKER: &str = "native-foreground.experimental";

// Presence, including an unreadable marker, reserves this experiment for
// the explicit foreground route. Independent recovery remains available.
pub(super) fn trial_reserved() -> bool {
    let marker = Path::new(super::plist::INSTALLED_DAEMON).with_file_name(TRIAL_MARKER);
    marker_present(&marker)
}

fn marker_present(marker: &Path) -> bool {
    !matches!(fs::symlink_metadata(marker), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
}

fn trial_build() -> bool {
    cfg!(feature = "isolated-cutover")
        && !cfg!(feature = "isolated-on-boot")
        && !cfg!(feature = "macos-resident")
}

fn trial_marker(path: &Path, owner: u32, expected: &str) -> Result<(), &'static str> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "foreground_trial_not_authorized")?;
    let meta = file
        .metadata()
        .map_err(|_| "foreground_trial_not_authorized")?;
    if !meta.is_file()
        || meta.uid() != owner
        || meta.nlink() != 1
        || meta.mode() & 0o077 != 0
        || meta.len() > 1024
    {
        return Err("foreground_trial_not_authorized");
    }
    let mut value = String::new();
    file.take(1025)
        .read_to_string(&mut value)
        .map_err(|_| "foreground_trial_not_authorized")?;
    if value != expected {
        return Err("foreground_trial_not_authorized");
    }
    Ok(())
}

fn marker_contents(uid: u32, state: &Path) -> Result<String, &'static str> {
    let leaf = state
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("foreground_state_location_required")?;
    Ok(format!("nmd-foreground-trial-v1\nrevision={}\nuid={uid}\nstate={leaf}\nlegacy_retired_and_restored=yes\n",
        env!("NMD_BUILD_REVISION")))
}

// Legacy pins are not generation-ticketed. A stale success or an absent
// process cannot prove these states were restored. Require the administrator
// to archive resolved old state (not delete its evidence). Unknown custom
// directories remain an explicit administrative prerequisite.
fn legacy_state_clear(state: &Path) -> Result<(), &'static str> {
    trust::assert_private_ancestors(state, &trust::RealFs, trust::default_aliases())
        .map_err(|_| "legacy_state_unknown")?;
    match fs::symlink_metadata(state) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Ok(meta) if meta.is_dir() => {}
        _ => return Err("legacy_state_unknown"),
    }
    for name in [
        "rollback-pin.json",
        "rollback-engaged",
        "owned-mihomo.json",
        "rollback-watch-ready.json",
        "rollback-sentinel-ready.json",
        "daemon-session.json",
    ] {
        match fs::symlink_metadata(state.join(name)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Ok(_) => return Err("legacy_state_requires_retirement"),
            Err(_) => return Err("legacy_state_unknown"),
        }
    }
    Ok(())
}

// Some Macs have root:wheel 0770 on both .local and state. They are
// never trusted for reads or writes. Only prove absence of the fixed leaf
// relative to the checked directory, without following a dangling link.
fn root_default_absent(home: &Path, owner: (u32, u32)) -> bool {
    use std::os::fd::AsRawFd;

    let local = home.join(".local");
    let state = local.join("state");
    let checked = |path: &Path| {
        let dir = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW_ANY)
            .open(path)
            .ok()?;
        let meta = dir.metadata().ok()?;
        ((meta.uid(), meta.gid()) == owner && meta.mode() & 0o7777 == 0o770).then_some(dir)
    };
    if checked(&local).is_none() {
        return false;
    }
    let Some(state) = checked(&state) else {
        return false;
    };
    let mut stat = std::mem::MaybeUninit::uninit();
    // SAFETY: the fd remains open, the name is a single NUL-terminated
    // component, and the output buffer is never read.
    let rc = unsafe {
        libc::fstatat(
            state.as_raw_fd(),
            c"nmd-monitor".as_ptr(),
            stat.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    rc == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT)
}

fn trial_admission(caller: &Caller, resources: &Resources) -> Result<(), &'static str> {
    require_state_location(&resources.state)?;
    let path = Path::new(super::plist::INSTALLED_DAEMON).with_file_name(TRIAL_MARKER);
    super::plist::ancestors_trusted(&super::installed::ancestor_metas(&path)?)?;
    trial_marker(&path, 0, &marker_contents(caller.uid, &resources.state)?)?;
    let user_state = caller.home.join(".local/state/nmd-monitor");
    legacy_state_clear(&user_state)?;
    // Socket and process discovery must run even if the root leaf is absent.
    check_legacy(&user_state)?;

    let root = Path::new("/var/root");
    let physical = Path::new("/private/var/root");
    let state = root.join(".local/state/nmd-monitor");
    if trust::assert_private_ancestors(&state, &trust::RealFs, trust::default_aliases())
        .is_err_and(|error| error.code == "unsafe_path_parent")
        && root.canonicalize().is_ok_and(|path| path == physical)
        && super::installed::ancestor_metas(&physical.join(".local"))
            .and_then(|dirs| super::plist::ancestors_trusted(&dirs))
            .is_ok()
        && root_default_absent(physical, (0, 0))
    {
        return Ok(());
    }
    legacy_state_clear(&state)?;
    check_legacy(&state)
}

pub(super) fn run_installed(args: &[OsString]) -> i32 {
    let result = (|| {
        if !trial_build() {
            return Err("foreground_execution_unverified");
        }
        let (caller, trial, resources) = load_installed(args)?;
        if !trial.accept {
            return Err("foreground_trial_accept_only");
        }
        trial_admission(&caller, &resources)?;
        let _controller = prepare_installed(&caller, &resources)?;
        super::installed::run_foreground(
            &resources.state,
            &resources.doc,
            &trial.rollback_request(),
            true,
            // The current trial's own native ready receipts are expected
            // after arming; only inspect old legacy locations here.
            || trial_admission(&caller, &resources),
        )
    })();
    match result {
        Ok(code) => code,
        Err(error) => crate::output::error_line(error),
    }
}

fn require_state_location(path: &Path) -> Result<(), &'static str> {
    let parent = Path::new(super::plist::INSTALLED_DAEMON)
        .parent()
        .ok_or("foreground_state_untrusted")?;
    if path.parent() != Some(parent)
        || !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.starts_with("foreground-")
                    && name.len() > "foreground-".len()
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            })
    {
        return Err("foreground_state_location_required");
    }
    Ok(())
}

fn provision_state(
    state: &Path,
    owner: u32,
    check_parent: impl FnOnce(&Path) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let state = absolute(state)?;
    check_parent(&state)?;
    match fs::symlink_metadata(&state) {
        Ok(info) if info.is_dir() && info.uid() == owner && info.mode() & 0o077 == 0 => Ok(()),
        Ok(_) => Err("foreground_state_untrusted"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&state)
                .map_err(|_| "foreground_state_provision_failed")?;
            let info =
                fs::symlink_metadata(&state).map_err(|_| "foreground_state_provision_failed")?;
            if !info.is_dir() || info.uid() != owner || info.mode() & 0o077 != 0 {
                return Err("foreground_state_untrusted");
            }
            fs::File::open(state.parent().ok_or("foreground_state_untrusted")?)
                .and_then(|parent| parent.sync_all())
                .map_err(|_| "foreground_state_provision_failed")
        }
        Err(_) => Err("foreground_state_untrusted"),
    }
}

fn legacy_process_conflict(text: &str) -> Result<(), &'static str> {
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (pid, argv) = line
            .trim_start()
            .split_once(char::is_whitespace)
            .ok_or("legacy_processes_unknown")?;
        if pid.parse::<u32>().ok().filter(|pid| *pid > 0).is_none() || argv.trim().is_empty() {
            return Err("legacy_processes_unknown");
        }
        if argv.contains("macos_takeover.py")
            || argv.contains("macos_coexist.py")
            || argv.contains("nmd_daemon.py")
        {
            return Err("legacy_controller_conflict");
        }
    }
    if text.trim().is_empty() {
        return Err("legacy_processes_unknown");
    }
    Ok(())
}

fn process_alive(pid: i64) -> Option<bool> {
    let pid = libc::pid_t::try_from(pid).ok()?;
    if pid <= 1 {
        return None;
    }
    if unsafe { libc::kill(pid, 0) } == 0 {
        return Some(true);
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::ESRCH) => Some(false),
        Some(libc::EPERM) => Some(true),
        _ => None,
    }
}

pub(super) struct Resources {
    pub(super) doc: Json,
    pub(super) state: PathBuf,
    pub(super) geodata: PathBuf,
}

fn absolute(path: &Path) -> Result<PathBuf, &'static str> {
    let path = std::path::absolute(path).map_err(|_| "foreground_path_invalid")?;
    trust::assert_private_ancestors(&path, &trust::RealFs, trust::default_aliases())
        .map_err(|_| "foreground_path_untrusted")?;
    Ok(path)
}

fn owned_json(path: &Path, caller: u32) -> Result<Json, &'static str> {
    let path = absolute(path)?;
    let uid = fs::symlink_metadata(&path)
        .map_err(|_| "config_unreadable")?
        .uid();
    if uid != 0 && uid != caller {
        return Err("config_owner_changed");
    }
    prepare::load_config_for_uid(&path, Some(uid))
}

impl Resources {
    pub(super) fn load(
        trial: &super::foreground::Trial,
        caller: u32,
        home: &Path,
        production: &[PathBuf],
    ) -> Result<Self, &'static str> {
        Self::load_with(trial, caller, home, production, |doc| {
            super::mihomo::selected_executable(doc).map(|_| ())
        })
    }

    fn load_with(
        trial: &super::foreground::Trial,
        caller: u32,
        home: &Path,
        production: &[PathBuf],
        executable: impl FnOnce(&Json) -> Result<(), &'static str>,
    ) -> Result<Self, &'static str> {
        let raw = owned_json(&trial.inputs, caller)?;
        let inputs = prepare::inputs(&raw)?;
        if inputs.server == prepare::PLACEHOLDER {
            return Err("placeholder_inputs");
        }
        let custom = trial
            .profile
            .as_ref()
            .map(|path| owned_json(path, caller))
            .transpose()?
            .unwrap_or(Json::Null);
        profile::load(&custom, inputs.name)?;
        let state = absolute(
            &trial
                .state
                .clone()
                .unwrap_or_else(|| home.join(".local/state/nmd-monitor")),
        )?;
        if trial.accept
            && production.iter().any(|path| {
                path == &state
                    || path
                        .canonicalize()
                        .ok()
                        .is_some_and(|path| state.canonicalize().ok().as_ref() == Some(&path))
            })
        {
            return Err("production_state_forbidden");
        }
        let data = trial
            .geodata
            .clone()
            .unwrap_or_else(|| home.join(".config/mihomo"));
        if !data.is_absolute() {
            return Err("invalid_geodata_dir");
        }
        let data = absolute(&data)?;
        let mihomo = trial
            .mihomo
            .as_ref()
            .map(|path| absolute(path))
            .transpose()?;
        let mihomo = mihomo
            .as_ref()
            .map(|path| path.to_str().ok_or("invalid_mihomo_path"))
            .transpose()?;
        let mut doc = super::cli::new_config(&inputs, mihomo)?;
        let Json::Object(ref mut top) = doc else {
            unreachable!()
        };
        let Some((_, Json::Object(ref mut fields))) = top.iter_mut().find(|(k, _)| k == "takeover")
        else {
            unreachable!()
        };
        upsert(fields, "profile", custom);
        upsert(
            fields,
            "state_dir",
            Json::String(state.to_str().ok_or("invalid_state_dir")?.into()),
        );
        prepare::takeover_config(&doc)?;
        // Native privileged execution only accepts the installed root-owned
        // executable, or an explicitly supplied equally trusted binary.
        executable(&doc)?;
        Ok(Self {
            doc,
            state,
            geodata: data,
        })
    }

    fn handoff_args(&self, trial: &super::foreground::Trial) -> Result<Vec<String>, &'static str> {
        require_state_location(&self.state)?;
        self.handoff_args_checked(trial)
    }

    fn handoff_args_checked(
        &self,
        trial: &super::foreground::Trial,
    ) -> Result<Vec<String>, &'static str> {
        let state = &self.state;
        let mut args = vec![
            "macos".into(),
            "foreground-stage".into(),
            if trial.accept {
                "accept".into()
            } else {
                "takeover".into()
            },
        ];
        let mut path_arg = |flag: &str, path: &Path| -> Result<(), &'static str> {
            args.push(flag.into());
            args.push(
                absolute(path)?
                    .to_str()
                    .ok_or("foreground_path_invalid")?
                    .into(),
            );
            Ok(())
        };
        path_arg("--inputs", &trial.inputs)?;
        if let Some(path) = &trial.profile {
            path_arg("--profile", path)?;
        }
        if let Some(path) = &trial.mihomo {
            path_arg("--mihomo", path)?;
        }
        path_arg("--state-dir", state)?;
        path_arg("--geodata-dir", &self.geodata)?;
        if !trial.accept {
            args.push("--minutes".into());
            args.push((trial.seconds / 60).to_string());
        }
        Ok(args)
    }

    fn prepare_handoff(
        &self,
        trial: &super::foreground::Trial,
        fetch: impl FnMut(&str, usize) -> Result<Vec<u8>, &'static str>,
    ) -> Result<Json, &'static str> {
        let args = self.handoff_args(trial)?;
        let report = self.ensure_user_assets(fetch);
        if report["ok"] != true {
            return Err("foreground_geodata_prepare_failed");
        }
        // Re-open actual user-side assets now, including the stricter
        // trusted ownership and alias rules enforced by installed staging.
        self.read_assets(crate::output::current_euid().ok_or("not_authorized")?)?;
        Ok(Json::object([
            ("result", Json::String("foreground_handoff_ready".into())),
            ("network_changed", Json::Bool(false)),
            (
                "installed_args",
                Json::Array(args.into_iter().map(Json::String).collect()),
            ),
        ]))
    }

    fn ensure_user_assets(
        &self,
        fetch: impl FnMut(&str, usize) -> Result<Vec<u8>, &'static str>,
    ) -> serde_json::Value {
        let needed = prepare::takeover_config(&self.doc).and_then(|cfg| {
            geodata::needs(
                object_get(cfg, "inputs").ok_or("invalid_inputs")?,
                object_get(cfg, "profile").ok_or("invalid_profile")?,
            )
        });
        if super::super::output::current_euid() == Some(0) {
            return serde_json::json!({"ok":false,"reason":"root_download_forbidden"});
        }
        geodata::ensure(&self.geodata, needed, fetch)
    }

    // The root-side caller re-opens each user asset with O_NOFOLLOW, checks
    // identity, owner, hardlinks, mode and contents, and copies only bytes
    // into already trusted root-owned private state. No download occurs.
    fn checked_assets(
        &self,
        caller: u32,
        owner: u32,
    ) -> Result<Vec<(&'static str, Vec<u8>)>, &'static str> {
        private_dir(&self.state, owner)?;
        if fs::symlink_metadata(&self.state)
            .map_err(|_| "foreground_directory_missing")?
            .mode()
            & 0o077
            != 0
        {
            return Err("foreground_directory_untrusted");
        }
        // Root staging must not traverse a directory owned by an ordinary
        // caller. Native execution requires a root-private state subtree.
        if owner == 0 {
            super::plist::ancestors_trusted(&super::installed::ancestor_metas(&self.state)?)?;
        }
        self.read_assets(caller)
    }

    fn read_assets(&self, caller: u32) -> Result<Vec<(&'static str, Vec<u8>)>, &'static str> {
        private_dir(&self.geodata, caller)?;
        let cfg = prepare::takeover_config(&self.doc)?;
        let needed = geodata::needs(
            object_get(cfg, "inputs").ok_or("invalid_inputs")?,
            object_get(cfg, "profile").ok_or("invalid_profile")?,
        )?;
        needed
            .into_iter()
            .map(|name| read_asset(&self.geodata, name, caller).map(|bytes| (name, bytes)))
            .collect::<Result<Vec<_>, _>>()
    }

    fn check_assets(&self, caller: u32, owner: u32) -> Result<(), &'static str> {
        self.checked_assets(caller, owner).map(|_| ())
    }

    fn stage_assets(&self, caller: u32, owner: u32) -> Result<(), &'static str> {
        let assets = self.checked_assets(caller, owner)?;
        let target = self.state.join("geodata");
        match fs::DirBuilder::new().mode(0o700).create(&target) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return Err("geodata_stage_failed"),
        }
        private_dir(&target, owner)?;
        if fs::symlink_metadata(&target)
            .map_err(|_| "foreground_directory_missing")?
            .mode()
            & 0o077
            != 0
        {
            return Err("foreground_directory_untrusted");
        }
        let assets = assets
            .into_iter()
            .map(|(name, bytes)| {
                let dest = target.join(if name == geodata::IP {
                    "Country.mmdb"
                } else {
                    geodata::SITE
                });
                match fs::symlink_metadata(&dest) {
                    Ok(meta)
                        if meta.is_file()
                            && meta.uid() == owner
                            && meta.nlink() == 1
                            && meta.mode() & 0o077 == 0 => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    _ => return Err("geodata_stage_untrusted"),
                }
                Ok((dest, bytes))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (dest, bytes) in assets {
            use std::io::Write;
            super::mihomo::write_private(&dest, |file| file.write_all(&bytes))
                .map_err(|_| "geodata_stage_failed")?;
        }
        Ok(())
    }
}

fn private_dir(path: &Path, owner: u32) -> Result<(), &'static str> {
    absolute(path)?;
    let info = fs::symlink_metadata(path).map_err(|_| "foreground_directory_missing")?;
    if !info.is_dir() || info.uid() != owner || info.mode() & 0o022 != 0 {
        return Err("foreground_directory_untrusted");
    }
    Ok(())
}

fn read_asset(dir: &Path, name: &str, owner: u32) -> Result<Vec<u8>, &'static str> {
    let mut found = None;
    for path in geodata::candidates(dir, name)? {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&path)
            .map_err(|_| "geodata_source_untrusted")?;
        let meta = file.metadata().map_err(|_| "geodata_source_untrusted")?;
        if !meta.is_file() || meta.uid() != owner || meta.nlink() != 1 || meta.mode() & 0o022 != 0 {
            return Err("geodata_source_untrusted");
        }
        let mut bytes = Vec::new();
        file.take(geodata::MAX as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "geodata_source_unreadable")?;
        if bytes.len() as u64 != meta.len() || !geodata::valid(name, &bytes) {
            continue;
        }
        if found.is_some() {
            return Err("geodata_source_ambiguous");
        }
        found = Some(bytes);
    }
    found.ok_or("geodata_missing")
}

// Legacy acceptance guard readiness is scoped to the private state path;
// a socket inode is a conflict even if the daemon is currently unreachable.
pub(super) fn legacy_conflicts(
    state: &Path,
    socket: &Path,
    alive: impl Fn(i64) -> Option<bool>,
) -> Result<(), &'static str> {
    match fs::symlink_metadata(socket) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Err("daemon_conflict"),
    }
    for (name, conflict) in [
        ("rollback-watch-ready.json", "watchdog_conflict"),
        ("rollback-sentinel-ready.json", "sentinel_conflict"),
    ] {
        let path = state.join(name);
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Ok(meta) if meta.is_file() => {}
            _ => return Err(conflict),
        }
        let text = rollback::read_limited(&path, 8192).map_err(|_| conflict)?;
        let doc = parse_json(&text, true).map_err(|_| conflict)?;
        if object_get(&doc, "ready") != Some(&Json::Bool(false)) {
            let pid = match object_get(&doc, "pid") {
                Some(Json::Int(pid)) if *pid > 1 => *pid,
                _ => return Err(conflict),
            };
            if !matches!(object_get(&doc, "deadline_unix"), Some(Json::Int(_)))
                || alive(pid) != Some(false)
            {
                return Err(conflict);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};

    fn trial(root: &Path) -> super::super::foreground::Trial {
        super::super::foreground::Trial {
            inputs: root.join("inputs.json"),
            profile: None,
            mihomo: Some(root.join("mihomo")),
            state: Some(root.join("state")),
            geodata: Some(root.join("data")),
            seconds: 120,
            accept: true,
        }
    }

    fn room() -> tempfile::TempDir {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(
            root.join("inputs.json"),
            r#"{"server":"100.64.0.1","port":1080}"#,
        )
        .unwrap();
        for dir in [root.join("state"), root.join("data")] {
            fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        }
        temp
    }

    #[test]
    fn pre_sudo_handoff_keeps_exact_paths_and_explicit_window() {
        let temp = room();
        let root = temp.path().canonicalize().unwrap();
        let uid = unsafe { libc::geteuid() };
        let mut request = trial(&root);
        request.accept = false;
        request.seconds = 600;
        let resources = Resources::load_with(&request, uid, &root, &[], |_| Ok(())).unwrap();
        let args = resources.handoff_args_checked(&request).unwrap();
        assert_eq!(&args[..3], ["macos", "foreground-stage", "takeover"]);
        assert_eq!(&args[args.len() - 2..], ["--minutes", "10"]);
        for (flag, expected) in [
            ("--inputs", &request.inputs),
            ("--state-dir", &resources.state),
            ("--geodata-dir", &resources.geodata),
        ] {
            assert_eq!(
                args.windows(2).find(|pair| pair[0] == flag).unwrap()[1],
                expected.to_str().unwrap()
            );
        }
        // The installed route never accepts an arbitrary root path.
        assert_eq!(
            resources.handoff_args(&request),
            Err("foreground_state_location_required")
        );
        assert_eq!(
            resources.prepare_handoff(&request, |_, _| panic!("invalid request cannot fetch")),
            Err("foreground_state_location_required")
        );
        request.accept = true;
        request.seconds = 120;
        let args = resources.handoff_args_checked(&request).unwrap();
        assert_eq!(args[2], "accept");
        assert!(!args.contains(&"--minutes".to_string()));
    }

    #[test]
    fn foreground_trial_is_manual_only_and_empty_invocation_is_refused() {
        assert_eq!(
            trial_build(),
            cfg!(feature = "isolated-cutover")
                && !cfg!(feature = "isolated-on-boot")
                && !cfg!(feature = "macos-resident")
        );
        assert_ne!(run_installed(&[]), 0);
    }

    #[test]
    fn trial_marker_binds_caller_state_revision_and_requires_private_regular_file() {
        let temp = room();
        let marker = temp.path().join(TRIAL_MARKER);
        let owner = unsafe { libc::geteuid() };
        let expected = marker_contents(501, Path::new("/x/foreground-trial")).unwrap();
        assert!(!marker_present(&marker));
        assert!(trial_marker(&marker, owner, &expected).is_err());
        fs::write(&marker, &expected).unwrap();
        assert!(marker_present(&marker));
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(trial_marker(&marker, owner, &expected), Ok(()));
        assert!(trial_marker(
            &marker,
            owner,
            &marker_contents(502, Path::new("/x/foreground-trial")).unwrap()
        )
        .is_err());
        assert!(trial_marker(
            &marker,
            owner,
            &marker_contents(501, Path::new("/x/foreground-other")).unwrap()
        )
        .is_err());
        assert!(trial_marker(
            &marker,
            owner,
            &expected.replace(env!("NMD_BUILD_REVISION"), "old")
        )
        .is_err());
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(trial_marker(&marker, owner, &expected).is_err());
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
        let alias = temp.path().join("alias");
        fs::hard_link(&marker, &alias).unwrap();
        assert!(trial_marker(&marker, owner, &expected).is_err());
        fs::remove_file(&alias).unwrap();
        symlink(&marker, &alias).unwrap();
        assert!(trial_marker(&alias, owner, &expected).is_err());
        fs::remove_file(&marker).unwrap();
        assert!(!marker_present(&marker));
        assert!(marker_present(&alias)); // even a broken link reserves the trial
        assert!(trial_marker(&alias, owner, &expected).is_err());
    }

    #[test]
    fn root_legacy_probe_requires_absence_and_exact_parent_permissions() {
        let temp = room();
        let home = temp.path().canonicalize().unwrap();
        let local = home.join(".local");
        let parent = local.join("state");
        let state = parent.join("nmd-monitor");
        fs::create_dir_all(&parent).unwrap();
        let meta = fs::metadata(&parent).unwrap();
        let owner = (meta.uid(), meta.gid());
        for dir in [&local, &parent] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o770)).unwrap();
        }
        // General path checks must still reject this tree, including for writes.
        assert_eq!(legacy_state_clear(&state), Err("legacy_state_unknown"));
        assert!(root_default_absent(&home, owner));
        assert!(!root_default_absent(&home, (owner.0 + 1, owner.1)));
        assert!(!root_default_absent(&home, (owner.0, owner.1 + 1)));
        fs::create_dir(&state).unwrap();
        assert!(!root_default_absent(&home, owner));
        fs::write(state.join("rollback-pin.json"), "{}").unwrap();
        assert!(!root_default_absent(&home, owner));
        fs::rename(&state, home.join("archive")).unwrap();
        symlink(home.join("missing"), &state).unwrap();
        assert!(!root_default_absent(&home, owner));
        fs::remove_file(&state).unwrap();
        for dir in [&local, &parent] {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o777)).unwrap();
            assert!(!root_default_absent(&home, owner));
            fs::set_permissions(dir, fs::Permissions::from_mode(0o770)).unwrap();
        }
        let moved = home.join("moved");
        fs::rename(&parent, &moved).unwrap();
        symlink(&moved, &parent).unwrap();
        assert!(!root_default_absent(&home, owner));
    }

    #[test]
    fn known_legacy_state_is_not_inferred_safe_from_stale_evidence() {
        let temp = room();
        let state = temp.path().join("state");
        assert_eq!(legacy_state_clear(&state), Ok(()));
        for name in [
            "rollback-pin.json",
            "rollback-engaged",
            "owned-mihomo.json",
            "rollback-watch-ready.json",
            "rollback-sentinel-ready.json",
            "daemon-session.json",
        ] {
            let path = state.join(name);
            fs::write(&path, r#"{"result":"rollback_restored"}"#).unwrap();
            assert_eq!(
                legacy_state_clear(&state),
                Err("legacy_state_requires_retirement")
            );
            fs::remove_file(&path).unwrap();
        }
        assert_eq!(legacy_state_clear(&state), Ok(()));
        fs::rename(&state, temp.path().join("archived-state")).unwrap();
        assert_eq!(legacy_state_clear(&state), Ok(()));
        symlink(temp.path().join("archived-state"), &state).unwrap();
        assert!(legacy_state_clear(&state).is_err());
    }

    #[test]
    fn legacy_process_discovery_rejects_cross_state_controllers_and_unknown_table() {
        assert_eq!(legacy_process_conflict(""), Err("legacy_processes_unknown"));
        assert_eq!(
            legacy_process_conflict("bad line"),
            Err("legacy_processes_unknown")
        );
        assert_eq!(legacy_process_conflict(" 12 /usr/bin/python3 /x/scripts/macos_takeover.py rollback-sentinel --state-dir /other"), Err("legacy_controller_conflict"));
        assert_eq!(
            legacy_process_conflict(" 12 /usr/bin/python3 /x/scripts/macos_coexist.py supervise"),
            Err("legacy_controller_conflict")
        );
        assert_eq!(
            legacy_process_conflict(" 12 /usr/bin/python3 /x/scripts/nmd_daemon.py supervise"),
            Err("legacy_controller_conflict")
        );
        assert_eq!(
            legacy_process_conflict(
                " 12 /usr/bin/true
 13 /bin/ps -axo pid=,args="
            ),
            Ok(())
        );
    }

    #[test]
    fn caller_identity_rejects_missing_root_or_mismatched_user() {
        assert!(matches!(
            caller_identity(None, Some("root")),
            Err("foreground_sudo_caller_required")
        ));
        assert!(matches!(
            caller_identity(Some("0"), Some("root")),
            Err("foreground_sudo_caller_required")
        ));
        let account = unsafe { libc::getpwuid(libc::geteuid()) };
        if unsafe { libc::geteuid() } != 0 && !account.is_null() {
            let uid = unsafe { (*account).pw_uid }.to_string();
            assert!(matches!(
                caller_identity(Some(&uid), Some("definitely-wrong-user")),
                Err("foreground_sudo_caller_mismatch")
            ));
        }
    }

    #[test]
    fn provisioning_is_noclobber_and_refuses_existing_or_untrusted_state() {
        let temp = room();
        let root = temp.path().canonicalize().unwrap();
        let uid = unsafe { libc::geteuid() };
        let state = root.join("new-state");
        assert_eq!(
            provision_state(&state, uid, |_| Err("parent_untrusted")),
            Err("parent_untrusted")
        );
        assert!(!state.exists());
        provision_state(&state, uid, |_| Ok(())).unwrap();
        assert_eq!(fs::metadata(&state).unwrap().mode() & 0o777, 0o700);
        provision_state(&state, uid, |_| Ok(())).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            provision_state(&state, uid, |_| Ok(())),
            Err("foreground_state_untrusted")
        );
        assert_eq!(fs::metadata(&state).unwrap().mode() & 0o777, 0o755);
        let alias = root.join("alias");
        symlink(&state, &alias).unwrap();
        assert!(provision_state(&alias, uid, |_| Ok(())).is_err());
    }

    #[test]
    fn config_ownership_symlink_profile_and_root_executable_fail_before_staging() {
        let temp = room();
        let root = temp.path().canonicalize().unwrap();
        let uid = unsafe { libc::geteuid() };
        let mut request = trial(&root);
        let no_plan = || Resources::load(&request, uid, &root, &[]);
        assert!(matches!(no_plan(), Err("native_mihomo_untrusted")));
        fs::write(root.join("mihomo"), "fake executable").unwrap();
        fs::set_permissions(root.join("mihomo"), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(no_plan(), Err("native_mihomo_untrusted")));
        let build = |request: &super::super::foreground::Trial, owner| {
            Resources::load_with(request, owner, &root, &[], |_| Ok(()))
        };
        assert!(build(&request, uid).is_ok());
        assert!(matches!(
            build(&request, uid.saturating_add(1)),
            Err("config_owner_changed")
        ));
        assert!(matches!(
            Resources::load_with(&request, uid, &root, &[root.join("state")], |_| Ok(())),
            Err("production_state_forbidden")
        ));
        fs::write(root.join("bad-profile.json"), r#"{"rules":[]}"#).unwrap();
        request.profile = Some(root.join("bad-profile.json"));
        assert!(build(&request, uid).is_err());
        request.profile = None;
        fs::rename(root.join("inputs.json"), root.join("real-inputs")).unwrap();
        symlink(root.join("real-inputs"), root.join("inputs.json")).unwrap();
        assert!(build(&request, uid).is_err());
        assert!(!root.join("state/geodata").exists());
    }

    #[test]
    fn valid_assets_are_staged_privately_and_untrusted_sources_do_not_stage() {
        let temp = room();
        let root = temp.path().canonicalize().unwrap();
        let uid = unsafe { libc::geteuid() };
        let request = trial(&root);
        let resources = Resources::load_with(&request, uid, &root, &[], |_| Ok(())).unwrap();
        let dir = root.join("data");
        let mut ip = vec![0; 128];
        ip.extend_from_slice(b"\xab\xcd\xefMaxMind.com");
        fs::write(dir.join("geoip.db"), &ip).unwrap();
        fs::write(dir.join("GeoSite.dat"), vec![10; 64]).unwrap();
        let report = resources.ensure_user_assets(|_, _| panic!("existing assets must not fetch"));
        if uid != 0 {
            assert_eq!(report["ok"], true);
        } else {
            assert_eq!(report["reason"], "root_download_forbidden");
        }
        let site = dir.join("GeoSite.dat");
        fs::set_permissions(&site, fs::Permissions::from_mode(0o666)).unwrap();
        assert_eq!(
            resources.stage_assets(uid, uid),
            Err("geodata_source_untrusted")
        );
        assert!(!root.join("state/geodata").exists());
        fs::set_permissions(&site, fs::Permissions::from_mode(0o600)).unwrap();
        fs::hard_link(&site, dir.join("geosite.dat.link")).unwrap();
        assert_eq!(
            resources.stage_assets(uid, uid),
            Err("geodata_source_untrusted")
        );
        fs::remove_file(dir.join("geosite.dat.link")).unwrap();
        resources.stage_assets(uid, uid).unwrap();
        assert_eq!(
            fs::read(root.join("state/geodata/Country.mmdb")).unwrap(),
            ip
        );
        assert_eq!(
            fs::read(root.join("state/geodata/geosite.dat")).unwrap(),
            vec![10; 64]
        );
        assert_eq!(
            fs::metadata(root.join("state/geodata/geosite.dat"))
                .unwrap()
                .mode()
                & 0o777,
            0o600
        );
        fs::remove_file(&site).unwrap();
        symlink(root.join("state/geodata/geosite.dat"), &site).unwrap();
        assert_eq!(
            resources.stage_assets(uid, uid),
            Err("geodata_source_untrusted")
        );
    }

    #[test]
    fn legacy_conflict_is_fail_closed_on_socket_and_live_or_unknown_guard() {
        let temp = room();
        let root = temp.path().canonicalize().unwrap();
        let state = root.join("state");
        let socket = root.join("socket");
        let check = |alive| legacy_conflicts(&state, &socket, |_| alive);
        assert_eq!(check(Some(false)), Ok(()));
        symlink(root.join("missing"), &socket).unwrap();
        assert_eq!(check(Some(false)), Err("daemon_conflict"));
        fs::remove_file(&socket).unwrap();
        for (file, conflict) in [
            ("rollback-watch-ready.json", "watchdog_conflict"),
            ("rollback-sentinel-ready.json", "sentinel_conflict"),
        ] {
            let path = state.join(file);
            fs::write(&path, r#"{"ready":true,"pid":123,"deadline_unix":1}"#).unwrap();
            assert_eq!(check(Some(true)), Err(conflict));
            assert_eq!(check(None), Err(conflict));
            assert_eq!(check(Some(false)), Ok(()));
            fs::write(&path, "not json").unwrap();
            assert_eq!(check(Some(false)), Err(conflict));
            fs::remove_file(path).unwrap();
        }
    }
}
