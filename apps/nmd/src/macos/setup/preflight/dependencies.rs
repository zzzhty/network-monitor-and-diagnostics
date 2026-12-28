use super::*;
use crate::{
    localobs::readonly,
    macos::{bounded_output, dns::parse_scutil_dns},
};
use std::os::unix::fs::MetadataExt;

pub(super) fn mihomo(custom: Option<&str>) -> Value {
    let path = match custom {
        Some(p) => executable(p).map(|yes| yes.then_some(p)),
        None => find(&MIHOMO),
    };
    let id = "mihomo_executable";
    let mut row = match path {
        Ok(Some(p)) => pass(id, &format!("mihomo 可用：{p}")),
        Err(e) => item(id, "unknown", e, "无法确认 mihomo 是否可执行。", "探测没有得到结果，所以这是 unknown，不会当成已安装。没有改动服务。"),
        Ok(None) if custom.is_some_and(|p| Path::new(p).symlink_metadata().is_ok()) => item(id, "fail", "not_executable", "mihomo 文件存在，但当前用户不能执行。", "确认它是普通文件并且有执行权限。预检不会改权限，也不会下载。"),
        _ => item(
            id,
            "fail",
            "missing",
            "没有找到可执行的 mihomo。",
            "把官方 mihomo 装到 /usr/local/bin/mihomo、/opt/homebrew/bin/mihomo 或 /usr/local/sbin/mihomo，或在 daemon.json 的 takeover.mihomo_path 写成绝对路径。不会自动下载。",
        ),
    };
    if let Some(p) = path.ok().flatten().or(custom) {
        row["path"] = json!(p)
    }
    row
}
pub(super) fn tailscale() -> Value {
    let id = "tailscale_cli";
    for path in readonly::TAILSCALE {
        match executable(path) {
            Ok(true) => {
                let mut row = pass(id, "找到官方 Tailscale 命令行。");
                row["path"] = json!(path);
                return row;
            }
            Ok(false) => continue,
            Err(e) => {
                return item(
                    id,
                    "unknown",
                    e,
                    "无法确认官方 Tailscale 命令行是否可执行。",
                    "探测没有得到结果。不会改用其他客户端，也不会安装。",
                )
            }
        }
    }
    item(
        id,
        "fail",
        "missing",
        "没有找到官方 Tailscale 命令行。",
        "请安装官方 Tailscale，使命令位于 /usr/bin/tailscale、/usr/local/bin/tailscale、/opt/homebrew/bin/tailscale 或 Tailscale.app 内。不会自动安装，也不会改用其他客户端。",
    )
}
fn status(available: bool) -> Value {
    let id = "tailscale_status";
    if !available {
        return item(
            id,
            "skip",
            "not_run",
            "没有官方 Tailscale 命令行，跳过状态探测。",
            "",
        );
    }
    let view = readonly::summary(readonly::tailscale_status());
    match get(&view, "availability").and_then(Json::as_str) {
        Some("healthy") => pass(id, "官方 Tailscale 正在运行。"),
        Some("offline") => item(
            id,
            "fail",
            "not_running",
            "官方 Tailscale 没有在运行。",
            "先打开官方客户端并连上，再做接管。预检不会执行 tailscale set。",
        ),
        _ => item(
            id,
            "unknown",
            get(&view, "reason")
                .and_then(Json::as_str)
                .unwrap_or("unavailable"),
            "无法确认官方 Tailscale 是否在运行。",
            "状态探测超时、失败或无法解析。没有把它当成已连接，也没有修改 Tailscale。",
        ),
    }
}
fn capability(binary: Option<&str>, native: Option<bool>) -> Value {
    let id = "mihomo_version";
    let Some(path) = binary else {
        return item(
            id,
            "skip",
            "not_run",
            "mihomo 还不可执行，跳过版本探测。",
            "",
        );
    };
    let parsed = match version(path) {
        Ok(v) => v,
        Err("timeout") => {
            return item(
                id,
                "unknown",
                "timeout",
                "mihomo 版本探测超时。",
                "结果是 unknown。请在本机重试 mihomo -v。预检没有启动或停止服务。",
            )
        }
        Err(code) => {
            return item(
                id,
                "unknown",
                code,
                "mihomo -v 没有给出可识别的版本。",
                "无法判断它是否支持当前配置。请在本机确认版本后重试。预检不会猜测兼容性。",
            )
        }
    };
    let [a, b, c] = parsed;
    let version = format!("{a}.{b}.{c}");
    let mut row = if native == Some(false) {
        pass(
            id,
            &format!("dns-mode 为 disabled，没有额外的版本下限。 读到的版本是 {version}。"),
        )
    } else if native.is_none() {
        item(
            id,
            "unknown",
            "",
            "读不到这份配置的 dns-mode，无法对照版本能力。",
            "结果是 unknown。请修正配置后再接管。",
        )
    } else if parsed < MIN_VERSION {
        item(
            id,
            "fail",
            "",
            &format!("mihomo {version} 不支持当前的 tun.dns-mode native。"),
            "这份配置需要 mihomo 1.19.33 或更新。这是文档里 native 模式的要求，不是把曾经观测到的 1.19.34 当成最低版本。请换官方构建。不会自动下载。",
        )
    } else {
        pass(
            id,
            &format!("mihomo {version} 满足当前 dns-mode native 的要求。"),
        )
    };
    row["version"] = json!(version);
    row
}
fn assets(dir: &Path, required: &[&str]) -> Value {
    let safe = settings::trusted_path(dir).is_ok()
        && dir
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() && Some(m.uid()) == crate::output::current_euid());
    let probe = geodata::probe(safe.then_some(dir), required);
    let reason = probe["reason"].as_str().unwrap_or("geodata_missing");
    match probe["status"].as_str() {
        Some("pass") => pass(
            "geodata",
            "接管规则要用的地理数据可以读到。这条预检不会下载。",
        ),
        Some("fail") => {
            let missing = probe["missing"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            let mut check = item(
                "geodata",
                "fail",
                reason,
                &format!("地理数据不够用或目录不可用。 缺：{missing}。"),
                "运行 nmd macos geodata ensure 下载缺少的文件。GEOSITE 要 geosite.dat（GeoSite.dat 同样认）。生成配置不写 geodata-mode，GEOIP 用 MMDB：geoip.metadb；已经有的 Country.mmdb 或 geoip.db 也算，不下载 geoip.dat。只读预检、help、status 和面板不会下载。",
            );
            check["missing"] = probe["missing"].clone();
            check
        }
        _ => item(
            "geodata",
            "unknown",
            reason,
            "地理数据目录读不完整。",
            "结果是 unknown。没有复制或下载文件。",
        ),
    }
}
fn conflict(id: &str, observed: Option<bool>, owns: bool) -> Value {
    match observed {
        None => item(
            id,
            "unknown",
            "not_observed",
            "读不到这项冲突检查的结果。",
            "unknown 不会当成没有冲突。没有改网络。",
        ),
        Some(true) if owns => item(
            id,
            "pass",
            "owned_by_daemon",
            "这是当前常驻守护自己的接管，不是另一份实例。重载会先结束它并按快照回退。",
            "",
        ),
        Some(true) if id == "tun_dns" => item(
            id,
            "fail",
            "conflict",
            "系统 DNS 里已经有 198.18。",
            "先确认没有另一份 mihomo 在接管。预检不会改 DNS。",
        ),
        Some(true) => item(
            id,
            "fail",
            "conflict",
            "已经有 mihomo 进程。",
            "先确认它不是要保留的实例。预检不会结束它。",
        ),
        Some(false) => pass(
            id,
            if id == "tun_dns" {
                "没有看到 198.18 的系统 DNS。"
            } else {
                "进程列表里没有 mihomo。"
            },
        ),
    }
}
fn snapshot(report: &mut Report, configured: bool) {
    let owns = report.active == Some(true);
    let read = |args: &[&str]| {
        bounded_output(
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            Duration::from_secs(2),
            1024 * 1024,
        )
        .ok()
        .filter(|(code, _)| *code == 0)
        .map(|(_, text)| text)
    };
    let dns = read(&["/usr/sbin/scutil", "--dns"]).and_then(|s| parse_scutil_dns(0, &s).has_198_18);
    let process =
        read(&["/bin/ps", "-axo", "pid=,comm="]).and_then(|s| match prepare::check_processes(&s) {
            Ok(()) => Some(false),
            Err("preflight_mihomo_running") => Some(true),
            _ => None,
        });
    report.add(conflict("tun_dns", dns, owns));
    report.add(conflict("mihomo_process", process, owns));
    let id = "dns_listen";
    if !configured {
        report.add(item(
            id,
            "skip",
            "not_configured",
            "这份配置没有本机回环 DNS 端口需要检查。",
            "",
        ));
        return;
    }
    report.add(match listen(1053) {
        Some(true) if owns => item(
            id,
            "pass",
            "owned_by_daemon",
            "127.0.0.1:1053 正由当前接管使用，不是另一份程序。重载会先结束它，再由新进程监听。",
            "",
        ),
        Some(true) => item(
            id,
            "fail",
            "busy",
            "127.0.0.1:1053 已有程序在监听。",
            "接管配置会使用这个 DNS 端口。先停掉占用它的程序。预检不会结束那个进程。",
        ),
        Some(false) => pass(id, "127.0.0.1:1053 没有监听。"),
        None => item(
            id,
            "unknown",
            "probe_unknown",
            "无法确认 127.0.0.1:1053 是否空闲。",
            "探测没有得到结果，所以这是 unknown。没有改动该端口。",
        ),
    })
}
pub(super) fn takeover(
    report: &mut Report,
    config: &Json,
    path: Option<&str>,
    available: bool,
    data: &Path,
) {
    let needs = get(config, "inputs")
        .ok_or("inputs_missing")
        .and_then(|i| geodata::needs(i, get(config, "profile").unwrap_or(&Json::Null)));
    let id = "mihomo_config";
    report.add(match &needs {
        Ok(_) => pass(id, "离线配置校验通过。没有运行会联网的 mihomo -t。"),
        Err("placeholder_inputs") => item(
            id,
            "fail",
            "placeholder_inputs",
            "配置仍是文档占位地址，不能用来接管。",
            "换成自己的 Tailnet 地址后再试。预检不会写入这份配置。",
        ),
        Err("inputs_missing") => item(
            id,
            "fail",
            "inputs_missing",
            "没有接管输入，无法校验将要加载的配置。",
            "提供 inputs，或先写好 daemon.json。不会自动生成。",
        ),
        Err(e) => item(
            id,
            "fail",
            e,
            "mihomo 配置没有通过离线校验。",
            "请修正 inputs 或 profile。预检不会改写配置，也不会联网下载地理数据。",
        ),
    });
    let configured = needs.is_ok();
    let profile = get(config, "profile").unwrap_or(&Json::Null);
    report.add(capability(
        path,
        configured.then(|| !crate::macos::profile::disabled(profile)),
    ));
    report.add(status(available));
    report.add(assets(data, &needs.unwrap_or_default()));
    snapshot(report, configured);
}

#[test]
fn incumbent_cannot_mask_unknown_or_foreground_conflicts() {
    for id in ["tun_dns", "mihomo_process"] {
        assert_eq!(conflict(id, None, true)["status"], "unknown");
        assert_eq!(conflict(id, Some(true), true)["reason"], "owned_by_daemon");
        assert_eq!(conflict(id, Some(true), false)["status"], "fail");
    }
}

#[test]
fn foreground_refuses_conflicts_and_uncertain_probes_without_handoff() {
    for action in ["accept", "takeover"] {
        for (observed, code) in [(Some(true), 1), (None, 3), (Some(false), 0)] {
            let mut report = Report::default();
            report.add(conflict(
                "mihomo_process",
                observed,
                report.active == Some(true),
            ));
            let refusal = foreground_refusal(report, action);
            if code == 0 {
                assert!(refusal.is_none());
                continue;
            }
            let (body, status) = refusal.unwrap();
            assert_eq!(status, code);
            assert_eq!(body["refused_action"], action);
            assert_eq!(body["blocking"], true);
            assert_eq!(body["required_tiers"], json!(["takeover"]));
            assert!(body.get("installed_args").is_none());
        }
    }
}
