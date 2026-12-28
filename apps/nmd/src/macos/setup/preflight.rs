//! User-level preflight only. The daemon tier may credit an incumbent
//! takeover. A new foreground takeover must always treat it as a conflict.
mod dashboard;
mod dependencies;
use super::*;
use crate::macos::{ipc::Failure, plist::SOCKET_PATH, trust};
use serde_json::{json, Value};
use std::{
    io::IsTerminal,
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::PathBuf,
};

fn item(id: &str, status: &str, reason: &str, summary: &str, fix: &str) -> Value {
    let mut check = json!({"id":id,"status":status,"required":status!="skip"&&id!="network_effect","summary":summary});
    if !reason.is_empty() {
        check["reason"] = json!(reason)
    }
    if !fix.is_empty() {
        check["remediation"] = json!(fix)
    }
    check
}
fn pass(id: &str, summary: &str) -> Value {
    item(id, "pass", "", summary, "")
}
fn label(value: &Value) -> &'static str {
    match value.as_str().unwrap_or_default() {
        "pass" => "通过",
        "fail" => "失败",
        "skip" => "跳过",
        "unknown" => "未知",
        "collector_directory" => "采集目录",
        "dashboard_port" => "面板端口",
        "daemon_config" => "守护配置",
        "state_directory" => "状态目录",
        "mihomo_executable" => "mihomo",
        "tailscale_cli" => "Tailscale 命令",
        "daemon_activity" => "守护状态",
        "network_effect" => "网络影响",
        "mihomo_config" => "离线配置",
        "mihomo_version" => "mihomo 版本",
        "geodata" => "地理数据",
        "tailscale_status" => "Tailscale 状态",
        "tun_dns" => "系统 DNS",
        "mihomo_process" => "mihomo 进程",
        "dns_listen" => "DNS 端口",
        _ => "检查",
    }
}
fn description(check: &Value) -> String {
    let text = check["summary"]
        .as_str()
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("{}：{text}", label(&check["id"]))
}
#[derive(Default)]
struct Report {
    checks: Vec<Value>,
    human: bool,
    width: usize,
    active: Option<bool>,
    on_boot: bool,
}
impl Report {
    fn add(&mut self, check: Value) {
        if self.human {
            use unicode_width::UnicodeWidthStr;
            let line = format!("[{}] {}", label(&check["status"]), description(&check));
            if std::io::stderr().is_terminal() {
                let width = line.width();
                write_stderr(&format!(
                    "\r{line}{}",
                    " ".repeat(self.width.saturating_sub(width))
                ));
                self.width = width;
            } else {
                write_stderr(&format!("{line}\n"));
            }
        }
        self.checks.push(check)
    }
    fn expanded(&self) -> bool {
        self.on_boot || self.active.is_none()
    }
    fn finish(mut self, tier: &str) -> (Value, i32) {
        if self.width != 0 {
            write_stderr(&format!("\r{}\r", " ".repeat(self.width)));
        }
        // Keep the JSON contract independent of probe completion order.
        let order = [
            "daemon_config",
            "state_directory",
            "mihomo_executable",
            "tailscale_cli",
            "daemon_activity",
            "network_effect",
            "mihomo_config",
            "mihomo_version",
            "geodata",
            "tailscale_status",
            "tun_dns",
            "mihomo_process",
            "dns_listen",
        ];
        if tier != "readonly" {
            self.checks
                .sort_by_key(|row| order.iter().position(|s| row["id"] == *s));
        }
        let mut fixes = Vec::new();
        let mut result = ("pass", 0);
        for row in self.checks.iter().filter(|c| c["required"] == true) {
            if row["status"] == "fail" {
                result = ("fail", 1)
            } else if row["status"] != "pass" && result.1 == 0 {
                result = ("unknown", 3)
            }
            if let Some(fix) = row["remediation"].as_str() {
                if !fixes.contains(&fix) {
                    fixes.push(fix)
                }
            }
        }
        let required = if tier == "daemon" && self.expanded() {
            vec!["daemon", "takeover"]
        } else {
            vec![tier]
        };
        let effects = match tier {
            "readonly" => {
                json!({"preflight_mutates":false,"blocked_by_takeover_dependencies":false})
            }
            "daemon" => {
                json!({"preflight_mutates":false,"later_restart_may_roll_back_active_takeover":self.active,"later_start_may_takeover_on_new_boot":self.on_boot,"later_start_may_finish_a_pending_rollback":true})
            }
            _ => json!({"preflight_mutates":false,"command_may_change_network":true}),
        };
        (
            json!({"schema_version":1,"kind":"macos_preflight","tier":tier,"result":result.0,"blocking":result.1!=0,"required_tiers":required,"checks":self.checks,"remediation":fixes,"effects":effects}),
            result.1,
        )
    }
}
fn summary(body: &Value) -> String {
    let mut text = format!(
        "预检（{}）：{}\n",
        body["tier"].as_str().unwrap(),
        label(&body["result"])
    );
    if body["blocking"] == true {
        text.push_str("\n阻塞：\n");
        for row in body["checks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["required"] == true && r["status"] != "pass")
        {
            text.push_str(&format!("- {}\n", description(row)));
        }
    } else {
        text.push_str("没有阻塞项。\n")
    }
    if let Some(fixes) = body["remediation"].as_array().filter(|f| !f.is_empty()) {
        text.push_str("\n建议：\n");
        for fix in fixes {
            text.push_str(&format!("- {}\n", fix.as_str().unwrap()));
        }
    }
    text
}
fn preferred(root: &Path) -> PathBuf {
    crate::managed::read_setting(root, "stateDir")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(crate::managed::default_state_dir)
}
fn listen(port: u16) -> Option<bool> {
    if matches!(port, 0 | 22) {
        return None;
    }
    match TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        Duration::from_secs(1),
    ) {
        Ok(_) => Some(true),
        Err(e)
            if matches!(
                e.raw_os_error(),
                Some(libc::ECONNREFUSED | libc::ENETUNREACH | libc::EHOSTUNREACH)
            ) =>
        {
            Some(false)
        }
        _ => None,
    }
}
fn state(path: &Path) -> Value {
    match trust::assert_private_ancestors(path, &trust::RealFs, trust::default_aliases()) {
        Ok(_) => pass("state_directory", "状态目录通过现有的私有路径检查。"),
        Err(e) if e.code == "path_unusable" => item("state_directory", "unknown", &e.code, "读不到状态目录，无法确认权限。", "没有修改该目录。请先确认路径可读，再重试。"),
        Err(e) => item("state_directory", "fail", &e.code, "状态目录的权限或路径不安全。", "目录需要是运行该进程的用户可用的私有目录，父路径不能是可被替换的符号链接，组或其他人不能可写。预检不会改权限。"),
    }
}
fn activity(report: &mut Report, boot: Option<&Json>, reply: std::result::Result<Json, Failure>) {
    let mut policy = boot;
    let (active, reason) = match &reply {
        Err(Failure::Absent) => (
            Some(false),
            if Path::new(SOCKET_PATH).exists() {
                "not_listening"
            } else {
                "socket_absent"
            },
        ),
        Err(Failure::Timeout) => (None, "timeout"),
        Err(Failure::Invalid) => (None, "invalid_reply"),
        Ok(j) if get(j, "error").is_none() => match get(j, "takeover_active") {
            Some(Json::Bool(active)) => {
                policy = policy.or_else(|| get(j, "on_boot"));
                (Some(*active), "")
            }
            _ => (None, "missing_field"),
        },
        _ => (None, "status_unavailable"),
    };
    report.on_boot = policy == Some(&Json::Bool(true));
    report.active = active;
    report.add(match active {
        None => item(
            "daemon_activity",
            "unknown",
            reason,
            "看不清常驻守护是否正在接管。",
            "状态套接字没有给出可用结果。为避免误停正在跑的进程，这次不会 stop，也不会 sudo。",
        ),
        Some(true) => pass("daemon_activity", "常驻守护在运行，并且当前有接管。"),
        Some(false) if reason.is_empty() => {
            pass("daemon_activity", "root 管理器有应答，当前没有接管。")
        }
        _ => item(
            "daemon_activity",
            "pass",
            reason,
            "没有看到 root 管理器的套接字。不能据此说它未安装，这次也不会去加载。",
            "",
        ),
    });
    report.add(pass(
        "network_effect",
        match active {
            Some(true) => "当前有接管。之后若执行 restart，stop 会先按快照回退，路由、DNS 或 Tailscale exit node 会变。",
            None => "看不清是否正在接管，所以不会假定网络保持不变。",
            Some(false) if report.on_boot => "当前没有看到正在运行的接管。on_boot 为 true 时，若这次启动被管理器当成新的一次开机，可能开始接管。会话若停在 active、starting 或 needs_rollback，启动会先把那次回退做完。",
            _ => "当前没有看到正在运行的接管，on_boot 不是 true，不会因为开机策略再开一轮接管。会话若停在 active、starting 或 needs_rollback，启动仍会先把那次回退做完，网络可能因此变化。",
        },
    ))
}
fn checks(root: &Path, tier: &str, report: &mut Report) {
    checks_for_action(root, tier, report, || {})
}
fn checks_for_action(root: &Path, tier: &str, report: &mut Report, prepare: impl FnOnce()) {
    if tier == "readonly" {
        return dashboard::checks(root, report);
    }
    let doc = config(root);
    report.add(match &doc {
        Ok(_) => pass("daemon_config", "daemon.json 可以通过现有校验。"),
        Err("daemon_config_missing") => item(
            "daemon_config",
            "fail",
            "absent",
            "没有 daemon.json，常驻守护起不来。",
            "准备一份自己的 Tailnet 地址 inputs（不要用 203.0.113.20），再运行 nmd macos daemon init --inputs。不会自动填入真实地址，也不会用占位地址生成配置。",
        ),
        Err("config_unreadable") => item("daemon_config", "unknown", "unreadable", "daemon.json 读不出来。", "无法确认配置是否有效，所以这是 unknown。没有改这个文件。"),
        Err(e) => item("daemon_config", "fail", e, "daemon.json 没有通过校验。", "请修正配置的权限、所有者和字段。预检不会改写它。"),
    });
    let takeover = doc
        .as_ref()
        .ok()
        .and_then(|d| get(d, "takeover"))
        .unwrap_or(&Json::Null);
    if tier == "daemon" {
        activity(report, get(takeover, "on_boot"), cli::rpc("status", 1500))
    }
    if doc.is_ok() && (tier == "takeover" || report.expanded()) {
        prepare();
    }
    let dir = get(takeover, "state_dir")
        .and_then(Json::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| preferred(root));
    let data = (tier == "takeover" || report.expanded()).then(geodata::default_dir);
    dependency_checks(
        report,
        takeover,
        get(takeover, "mihomo_path").and_then(Json::as_str),
        &dir,
        data.as_deref(),
    );
}

fn dependency_checks(
    report: &mut Report,
    takeover: &Json,
    executable: Option<&str>,
    dir: &Path,
    data: Option<&Path>,
) {
    let mihomo = dependencies::mihomo(executable);
    let path = mihomo["path"]
        .as_str()
        .filter(|_| mihomo["status"] == "pass")
        .map(str::to_owned);
    report.add(mihomo);
    let tailscale = dependencies::tailscale();
    let available = tailscale["status"] == "pass";
    report.add(tailscale);
    report.add(state(dir));
    if let Some(data) = data {
        dependencies::takeover(report, takeover, path.as_deref(), available, data)
    }
}

// A foreground start cannot credit an incumbent or use daemon.json defaults.
pub(in crate::macos) fn foreground_gate(
    action: &str,
    doc: &Json,
    state: &Path,
    geodata: &Path,
) -> Result<Option<i32>> {
    let takeover = prepare::takeover_config(doc)?;
    let executable = crate::macos::mihomo::selected_executable(doc)?;
    let mut report = Report::default();
    dependency_checks(
        &mut report,
        takeover,
        Some(executable.to_str().ok_or("invalid_mihomo_path")?),
        state,
        Some(geodata),
    );
    Ok(foreground_refusal(report, action).map(|(body, code)| emit(body, code, false)))
}

fn foreground_refusal(report: Report, action: &str) -> Option<(Value, i32)> {
    let (mut body, code) = report.finish("takeover");
    if code == 0 {
        return None;
    }
    body["refused_action"] = json!(action);
    Some((body, code))
}

pub(super) fn gate(root: &Path, action: &str) -> Option<i32> {
    let tier = if matches!(action, "takeover-start" | "rearm-on-boot") {
        "takeover"
    } else {
        "daemon"
    };
    let mut report = Report::default();
    let mut prepared = None;
    checks_for_action(root, tier, &mut report, || {
        // Rearming validates the existing installation without downloading
        // or changing assets. Cancellation never goes through this gate.
        if action != "rearm-on-boot" {
            prepared = Some(geodata::prepare_daemon(root));
        }
    });
    let (mut body, mut code) = report.finish(tier);
    if code == 0 {
        let failed = prepared.filter(|p| p["ok"] != true)?;
        let reason = failed["reason"].as_str().unwrap_or("geodata_failed");
        let fix = "运行 nmd macos geodata ensure 校验并补齐地理数据。";
        body["checks"] = json!([item(
            "geodata",
            "fail",
            reason,
            "地理数据没有通过下载或格式校验，已有文件保持原样。",
            fix
        )]);
        body["reason"] = json!(reason);
        body["remediation"] = json!([fix]);
        body["result"] = json!("fail");
        body["blocking"] = json!(true);
        code = 1;
    }
    body["refused_action"] = json!(action);
    Some(emit(body, code, false))
}
fn options(mut args: &[&str]) -> Option<(&'static str, bool)> {
    let (mut tier, mut human) = (None, None);
    while let Some((&arg, tail)) = args.split_first() {
        args = tail;
        match arg {
            "--json" | "--summary" if human.is_none() => human = Some(arg == "--summary"),
            "--tier" if tier.is_none() => {
                let (value, tail) = args.split_first()?;
                tier = Some(
                    ["readonly", "daemon", "takeover"]
                        .into_iter()
                        .find(|s| s == value)?,
                );
                args = tail;
            }
            _ => return None,
        }
    }
    Some((
        tier.unwrap_or("readonly"),
        human.unwrap_or_else(|| std::io::stdout().is_terminal()),
    ))
}
pub(super) fn run(root: &Path, args: &[&str], help: &str) -> i32 {
    let Some((tier, human)) = options(args) else {
        write_stderr(help);
        return 2;
    };
    let mut report = Report {
        human,
        ..Report::default()
    };
    checks(root, tier, &mut report);
    let (body, code) = report.finish(tier);
    if !human {
        return emit(body, code, false);
    }
    if write_stdout(&summary(&body)) != 0 {
        1
    } else {
        code
    }
}

#[test]
fn uncertain_activity_expands_the_gate_and_is_never_a_pass() {
    for (reply, failed, expected) in [
        (Err(Failure::Timeout), false, 3),
        (Ok(Json::Null), true, 1),
        (Err(Failure::Absent), false, 0),
    ] {
        let mut report = Report::default();
        activity(&mut report, Some(&Json::Bool(false)), reply);
        if failed {
            report.add(item("daemon_config", "fail", "absent", "bad", "fix"))
        }
        let (body, code) = report.finish("daemon");
        assert_eq!(code, expected);
        assert_eq!(
            body["required_tiers"].as_array().unwrap().len(),
            if expected == 0 { 1 } else { 2 }
        );
        assert_eq!(body["effects"]["preflight_mutates"], false);
    }
}
