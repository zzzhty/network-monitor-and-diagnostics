//! User commands only. Reading status must not load a job or change pendingApply.
use super::{
    ipc::{self, Failure},
    prepare, session, settings,
};
use crate::jsonutil::{
    dumps, object_get as get, sort_keys, Json,
    Json::{Bool, Int, Null},
};
use crate::managed::read_setting;
use crate::output::{print_line, write_stderr, write_stdout};
use std::ffi::OsString;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

const HELP: &str = include_str!("../text/macos_daemon_help.txt");
fn text(s: &str) -> Json {
    Json::String(s.to_owned())
}
pub(super) fn json(j: &Json, failed: bool) -> i32 {
    let Ok(body) = dumps(j, Some(2)) else {
        return 1;
    };
    if failed {
        write_stderr(&format!("{body}\n"));
        1
    } else {
        print_line(&body)
    }
}
pub(super) fn usage() -> i32 {
    write_stderr(HELP);
    2
}

pub(crate) fn handles(args: &[OsString]) -> bool {
    if super::setup::handles(args) {
        return true;
    }
    match args {
        [single] if single == "status" => true,
        [a, ..] if a == "desktop" => true,
        [a, b, ..] if a == "macos" && (b == "daemon" || b == "rollback") => true,
        _ => false,
    }
}

pub(crate) fn run(root: &Path, args: &[OsString]) -> i32 {
    if matches!(args,[a,b,..] if a=="macos" && b=="rollback") {
        let state = match &args[2..] {
            [] => crate::managed::default_state_dir(),
            [flag, path] if flag == "--state-dir" => PathBuf::from(path),
            _ => {
                write_stderr("用法: nmd macos rollback [--state-dir DIR]\n");
                return 2;
            }
        };
        return super::installed::rollback_command(&state);
    }
    if args[0] == "desktop" {
        return super::desktop::run(root, &args[1..]);
    }
    if super::setup::handles(args) {
        return super::setup::run(root, args);
    }
    if args.iter().any(|s| s == "--help" || s == "-h") {
        return write_stdout(HELP);
    }
    if args.len() == 1 {
        return status(root, true);
    }
    let Some((action, rest)) = args[2..].split_first() else {
        return usage();
    };
    match action.to_str() {
        Some("install" | "uninstall") if rest.is_empty() => {
            return super::deploy::run(root, action == "uninstall")
        }
        Some(name @ ("start" | "stop" | "restart" | "takeover-start" | "rearm-on-boot")) => {
            return super::control::run(root, name, rest)
        }
        Some("init" | "on-boot" | "status" | "takeover-stop") => {}
        _ => return usage(),
    }
    if action == "status" || action == "takeover-stop" {
        if !rest.is_empty() {
            return usage();
        }
        if action == "status" {
            return status(root, false);
        }
        let reply = rpc("takeover.stop", 80000).unwrap_or_else(|e| ipc_error(e, true));
        let code = json(&reply, false);
        return if crate::panel::stop_finished(&reply) {
            code
        } else {
            1
        };
    }
    let path = config_path(root);
    let command = format!("nmd macos daemon {}", action.to_string_lossy());
    let fail = |error: &str, show: bool| {
        let mut pairs = vec![
            ("schema_version".into(), Int(1)),
            ("command".into(), text(&command)),
            ("error".into(), text(error)),
        ];
        if show {
            pairs.push(("path".into(), text(&path.to_string_lossy())))
        }
        json(&Json::Object(pairs), true)
    };
    if action == "init" {
        let config = match init_config(rest) {
            Ok(c) => c,
            Err("invalid_arguments") => return usage(),
            Err(e) => return fail(e, false),
        };
        if let Err(e) = create(&path, &config) {
            return fail(e, true);
        }
        let note = concat!(
            "已写入 daemon.json，takeover.on_boot 为 JSON false。",
            "没有安装或加载 LaunchDaemon，没有开始接管，也没有改网络。",
            "安装用 nmd macos daemon install；改开机策略用 nmd macos daemon on-boot。"
        );
        let report = Json::object([
            ("schema_version", Int(1)),
            ("command", text(&command)),
            ("result", text("daemon_config_written")),
            ("path", text(&path.to_string_lossy())),
            ("on_boot", Bool(false)),
            ("installed", Bool(false)),
            ("loaded_daemon", Bool(false)),
            ("takeover_started", Bool(false)),
            ("note", text(note)),
        ]);
        return json(&report, false);
    }
    let desired = match rest {
        [] => None,
        [s] if s == "status" => None,
        [s] if s == "on" || s == "off" => Some(s == "on"),
        _ => return usage(),
    };
    if path
        .symlink_metadata()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        return fail("daemon_config_missing", true);
    }
    let doc = match settings::load(&path) {
        Ok(d) => d,
        Err(e) => return fail(e, true),
    };
    let Some(Bool(old)) = get(&doc, "takeover").and_then(|t| get(t, "on_boot")) else {
        return fail("invalid_on_boot", true);
    };
    let value = desired.unwrap_or(*old);
    if value != *old {
        if let Err(e) = settings::replace(&path, &doc, "on_boot", Bool(value)) {
            return fail(e, true);
        }
    }
    let note = concat!(
        "只读取或写入了 daemon.json 的 takeover.on_boot。",
        "没有加载 LaunchDaemon，也没有开始接管。",
        "之后的 nmd macos daemon start 或 nmd apply，",
        "只有在管理器把这次启动当成新的一次开机时才可能马上接管。"
    );
    let report = Json::object([
        ("schema_version", Int(1)),
        ("command", text(&command)),
        ("on_boot", Bool(value)),
        ("changed", Bool(value != *old)),
        ("path", text(&path.to_string_lossy())),
        ("loaded_daemon", Bool(false)),
        ("takeover_started", Bool(false)),
        ("note", text(note)),
    ]);
    json(&report, false)
}

fn init_config(args: &[OsString]) -> Result<Json, &'static str> {
    let mut input = None;
    let mut mihomo = None;
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return Err("invalid_arguments");
        };
        let value = value
            .to_str()
            .filter(|s| !s.is_empty() && !s.starts_with('-'))
            .ok_or("invalid_arguments")?;
        if flag == "--inputs" && input.is_none() {
            input = Some(value)
        } else if flag == "--mihomo" && mihomo.is_none() {
            mihomo = Some(value)
        } else {
            return Err("invalid_arguments");
        }
    }
    let raw = trusted_json(input.ok_or("invalid_arguments")?)?;
    let inputs = prepare::inputs(&raw)?;
    if inputs.server == prepare::PLACEHOLDER {
        return Err("placeholder_inputs");
    }
    new_config(&inputs, mihomo)
}

pub(super) fn config_path(root: &Path) -> PathBuf {
    read_setting(root, "configDir")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(crate::service::user_config_dir)
        .join("daemon.json")
}
pub(super) fn trusted_json(input: &str) -> Result<Json, &'static str> {
    let path = std::path::absolute(input).map_err(|_| "invalid_inputs")?;
    let uid = path
        .symlink_metadata()
        .map_err(|_| "untrusted_exec_path")?
        .uid();
    if uid != 0 && Some(uid) != crate::output::current_euid() {
        return Err("untrusted_exec_path");
    }
    prepare::load_config_for_uid(&path, Some(uid))
}
pub(super) fn new_config(
    inputs: &prepare::Inputs<'_>,
    mihomo: Option<&str>,
) -> Result<Json, &'static str> {
    let doc = Json::object([
        ("schema_version", Int(1)),
        ("dashboard", Json::object([("port", Int(8765))])),
        (
            "takeover",
            Json::object([
                ("inputs", inputs.normalized()),
                ("profile", Null),
                ("on_boot", Bool(false)),
                ("check_interval_seconds", Int(20)),
                ("critical_failures", Int(3)),
                ("mihomo_path", mihomo.map_or(Null, text)),
                ("state_dir", Null),
            ]),
        ),
    ]);
    prepare::takeover_config(&doc)?;
    Ok(doc)
}
pub(super) fn create(path: &Path, doc: &Json) -> Result<(), &'static str> {
    match path.symlink_metadata() {
        Ok(_) => return Err("daemon_config_exists"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("config_unreadable"),
    }
    settings::trusted_path(path)?;
    let parent = path.parent().ok_or("config_not_regular")?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)
        .map_err(|_| "config_unavailable")?;
    settings::trusted_path(path)?;
    let text = dumps(&sort_keys(doc), Some(2)).map_err(|_| "invalid_config")?;
    session::write_private(parent, path, &text, false).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "daemon_config_exists"
        } else {
            "config_unavailable"
        }
    })?;
    if sort_keys(&settings::load(path)?) != sort_keys(doc) {
        return Err("invalid_config");
    }
    Ok(())
}

pub(super) fn rpc(cmd: &str, ms: u64) -> Result<Json, Failure> {
    ipc::call(
        Path::new(super::plist::SOCKET_PATH),
        &Json::object([("cmd", text(cmd))]),
        std::time::Duration::from_millis(ms),
    )
}
fn ipc_error(error: Failure, stop: bool) -> Json {
    let code = match error {
        Failure::Timeout if stop => "stop_timeout",
        Failure::Invalid => "invalid_reply",
        _ => "daemon_unavailable",
    };
    Json::object([("error", text(code))])
}

pub(crate) fn apply(root: &Path) -> i32 {
    apply_with(
        root,
        || super::control::run(root, "restart", &[]),
        || super::user_agent::refresh(root),
    )
}
pub(crate) fn apply_with(
    root: &Path,
    restart: impl FnOnce() -> i32,
    refresh_user: impl FnOnce() -> super::user_agent::Outcome,
) -> i32 {
    use crate::{lifecycle, output::Fail};
    let apply = || {
        crate::managed::require_managed(root, "macos")?;
        let _guard = lifecycle::lock(&root.join(".git/nmd.lock"))?;
        let mut installed = false;
        lifecycle::apply_locked(root, || {
            installed = receipt(root)
                .map_err(|_| {
                    Fail::Message(
                        "常驻守护收据无法读取；待应用状态保留。再次运行 nmd apply 重试。".into(),
                    )
                })?
                .is_some();
            if installed && restart() != 0 {
                return Err(Fail::Message(
                    "常驻守护重载失败；待应用状态保留。再次运行 nmd apply 重试。".into(),
                ));
            }
            Ok(())
        })?;
        // The daemon is already active and recorded here. A failed user job
        // must not leave the version pending, because repeating apply would
        // interrupt the takeover again.
        Ok::<_, Fail>(installed.then(refresh_user))
    };
    match apply() {
        Ok(None) => print_line("未安装常驻守护，没有执行 sudo，也没有重载进程。\n没有改路由、DNS、系统代理或 Tailscale。"),
        Ok(Some(outcome)) => {
            let code = print_line("常驻守护已重载（先 stop 再 start）。");
            match super::user_agent::describe(outcome) {
                Ok(text) => code.max(print_line(text)),
                Err(text) => crate::output::error_line(&text),
            }
        }
        Err(e) => e.render(),
    }
}

pub(crate) fn receipt(root: &Path) -> Result<Option<Json>, &'static str> {
    let raw = read_setting(root, "daemonReceipt").map_err(|_| "daemon_invalid_receipt")?;
    if raw.is_empty() {
        return Ok(None);
    }
    let doc = crate::jsonutil::parse_json(&raw, true).map_err(|_| "daemon_invalid_receipt")?;
    let keys = |key: &str| {
        get(&doc, key).is_some_and(|object| {
            object.as_object().is_some_and(|v| v.len() == 2)
                && get(object, "root_plist").is_some()
                && get(object, "user_plist").is_some()
        })
    };
    if get(&doc, "version") != Some(&Int(1)) || !keys("paths") || !keys("files") {
        return Err("daemon_invalid_receipt");
    }
    Ok(get(&doc, "paths").cloned())
}

fn status(root: &Path, index: bool) -> i32 {
    let receipt = receipt(root);
    if !index {
        let paths = match receipt {
            Ok(paths) => paths,
            Err(e) => return crate::output::error_line(e),
        };
        return json(
            &status_report(
                paths.as_ref(),
                saved_on_boot(&config_path(root)),
                rpc("status", 1500).unwrap_or_else(|e| ipc_error(e, false)),
            ),
            false,
        );
    }
    let revision = match crate::managed::home_matches(root) {
        Ok(false) => "不是管理安装，没有 appliedRevision。".into(),
        Ok(true) => {
            let setting = |key| {
                read_setting(root, key).map(|s| {
                    if s.is_empty() {
                        "尚未记录".into()
                    } else {
                        s
                    }
                })
            };
            match (setting("appliedRevision"), setting("pendingApply")) {
                (Ok(a), Ok(p)) => format!("已应用修订: {a}\n待应用: {p}"),
                _ => "修订读不出".into(),
            }
        }
        Err(_) => "修订读不出".into(),
    };
    let receipt = match receipt {
        Ok(Some(_)) => "收据: 已安装",
        Ok(None) => "收据: 未安装",
        Err(_) => "收据读不出",
    };
    let supervisor = supervisor_text(rpc("status", 1500));
    let configured = saved_on_boot(&config_path(root))
        .map(|value| value.to_string())
        .unwrap_or_else(|| "未知（配置缺失或无法安全读取）".into());
    print_line(&format!(
        "{revision}\n{receipt}\n已保存的 on_boot: {configured}\n{supervisor}\n采集快照：nmd monitor status
合成快照：nmd monitor status --dry-run
桌面壳：nmd desktop status
本机样本：nmd machine status
只读预检：nmd macos preflight
管理器 JSON：nmd macos daemon status
开机策略只读：nmd macos daemon on-boot status（只读，不会把策略打开）"
    ))
}

fn saved_on_boot(path: &Path) -> Option<bool> {
    let doc = settings::load(path).ok()?;
    match get(get(&doc, "takeover")?, "on_boot")? {
        Bool(value) => Some(*value),
        _ => None,
    }
}

fn status_report(paths: Option<&Json>, configured: Option<bool>, daemon: Json) -> Json {
    let path = |key: &str| paths.and_then(|p| get(p, key)).cloned().unwrap_or(Null);
    let at_start = match get(&daemon, "on_boot") {
        Some(Bool(value)) if get(&daemon, "error").is_none() => Bool(*value),
        _ => Null,
    };
    Json::object([
        ("installed", Bool(paths.is_some())),
        ("root_plist", path("root_plist")),
        ("user_plist", path("user_plist")),
        ("on_boot_configured", configured.map(Bool).unwrap_or(Null)),
        ("on_boot_at_daemon_start", at_start),
        ("daemon", daemon),
    ])
}

#[test]
fn status_distinguishes_saved_and_startup_boot_policy() {
    let daemon = Json::object([("on_boot", Bool(false)), ("takeover_active", Bool(true))]);
    let report = status_report(None, Some(true), daemon.clone());
    assert_eq!(get(&report, "on_boot_configured"), Some(&Bool(true)));
    assert_eq!(get(&report, "on_boot_at_daemon_start"), Some(&Bool(false)));
    assert_eq!(get(&report, "daemon"), Some(&daemon));

    let unavailable = Json::object([("error", text("daemon_unavailable"))]);
    let report = status_report(None, Some(false), unavailable);
    assert_eq!(get(&report, "on_boot_configured"), Some(&Bool(false)));
    assert_eq!(get(&report, "on_boot_at_daemon_start"), Some(&Null));
    let report = status_report(None, None, daemon);
    assert_eq!(get(&report, "on_boot_configured"), Some(&Null));
    assert_eq!(get(&report, "on_boot_at_daemon_start"), Some(&Bool(false)));
}

fn supervisor_text(reply: Result<Json, Failure>) -> String {
    let doc=match reply{
        Err(Failure::Absent)=>return "套接字: 没有应答\n接管: 套接字没有应答，所以不知道\n守护启动时读取的 on_boot: 套接字没有应答，不读 daemon.json。".into(),
        Ok(doc) if get(&doc,"error").is_none() && matches!(get(&doc,"takeover_active"),Some(Bool(_)))=>doc,
        _=>return "套接字: 读不清\n接管: 读不清。不把这当成已停止\n守护启动时读取的 on_boot: 套接字读不清，不读 daemon.json。".into()
    };
    let active = get(&doc, "takeover_active") == Some(&Bool(true));
    let state = if active {
        "正在接管"
    } else {
        "没有在接管。管理器仍在应答，这不是守护已停止"
    };
    let boot = match get(&doc, "on_boot") {
        Some(Bool(v)) => format!("{v}。改它仍只用 nmd macos daemon on-boot。"),
        _ => "回复里没有布尔，不读 daemon.json。".into(),
    };
    let mut result = format!("套接字: 有应答\n接管: {state}\n守护启动时读取的 on_boot: {boot}");
    if get(&doc, "boot_rearm_pending") == Some(&Bool(true)) {
        result.push_str("\n已记录下次开机的一次性授权。仍须启用 on_boot 并通过启动检查。");
    }
    if let Some(phase @ ("direct" | "starting" | "active" | "needs_rollback" | "rolled_back")) =
        get(&doc, "phase").and_then(Json::as_str)
    {
        result.push_str(&format!("\n阶段: {phase}"));
        if !active && phase == "active" {
            result.push_str("\n字段不一致，本命令不采取动作")
        }
    }
    result
}

#[test]
fn saved_boot_policy_requires_a_trusted_boolean_config() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("daemon.json");
    assert_eq!(saved_on_boot(&path), None);
    let write = |value: &str| {
        let input = Json::object([("server", text("100.64.1.5")), ("port", Int(1080))]);
        let inputs = prepare::inputs(&input).unwrap();
        let doc = new_config(&inputs, None).unwrap();
        let doc = dumps(&doc, Some(2)).unwrap();
        let doc = doc.replace("\"on_boot\": false", &format!("\"on_boot\": {value}"));
        std::fs::write(&path, doc).unwrap();
    };
    write("true");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(saved_on_boot(&path), Some(true));
    write(r#""true""#);
    assert_eq!(saved_on_boot(&path), None);
    write("false");
    assert_eq!(saved_on_boot(&path), Some(false));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert_eq!(saved_on_boot(&path), None);
}

#[test]
fn invalid_and_contradictory_replies_never_confirm_a_stop() {
    for reply in [
        Err(Failure::Timeout),
        Ok(Json::object([("takeover_active", Int(0))])),
    ] {
        assert!(supervisor_text(reply).contains("不把这当成已停止"));
    }
    let view = supervisor_text(Ok(Json::object([
        ("takeover_active", Bool(false)),
        ("phase", text("active")),
    ])));
    assert!(view.contains("字段不一致") && view.contains("回复里没有布尔"));
    assert!(!crate::panel::stop_finished(&Json::object([
        ("result", text("stopped")),
        ("error", text("rollback_pending"))
    ])));
}
