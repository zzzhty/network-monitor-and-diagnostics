//! A busy port alone cannot identify a collector. Match the installed
//! arguments, the live job and a unique listener on the exact loopback IP.
use super::*;
use crate::macos::{
    installed,
    plist::{is_checkout_build, INSTALLED_DAEMON, LABEL},
};
use std::os::unix::fs::MetadataExt;

fn target(args: &[&str], config: &Path) -> Result<()> {
    let configured = match args {
        [binary, "macos", "daemon", "run-user", "--config", cfg, "--home", home]
            if *binary == INSTALLED_DAEMON && Path::new(home).is_absolute() =>
        {
            cfg
        }
        [python, script, "run-user", "--config", cfg]
            if Path::new(python).is_absolute()
                && Path::new(script).is_absolute()
                && Path::new(script)
                    .file_name()
                    .is_some_and(|s| s == "nmd_daemon.py") =>
        {
            cfg
        }
        _ => return Err("wrong_instance"),
    };
    if !Path::new(configured).is_absolute() || args.iter().any(|a| is_checkout_build(Path::new(a)))
    {
        return Err("wrong_instance");
    }
    let a = Path::new(configured)
        .symlink_metadata()
        .map_err(|_| "config_unreadable")?;
    let b = config.symlink_metadata().map_err(|_| "config_unreadable")?;
    if !a.is_file() || !b.is_file() || (a.dev(), a.ino()) != (b.dev(), b.ino()) {
        return Err("wrong_config");
    }
    Ok(())
}

fn running_job(text: &str, expected: &[&str]) -> Result<u32> {
    let (mut depth, mut collecting, mut running, mut pid) = (0i32, false, false, None);
    let mut args = None;
    for line in text.lines().map(str::trim) {
        if collecting {
            if line == "}" {
                collecting = false
            } else if let Some(args) = &mut args {
                Vec::push(args, line)
            }
            continue;
        }
        if line == "arguments = {" {
            if depth != 1 || args.is_some() {
                return Err("job_unhealthy");
            }
            collecting = true;
            args = Some(vec![]);
            continue;
        }
        depth += line.matches('{').count() as i32;
        if depth == 1 {
            if let Some(state) = line.strip_prefix("state = ") {
                running = state == "running"
            }
            if let Some(value) = line.strip_prefix("pid = ") {
                pid = value.parse::<u32>().ok()
            }
        }
        depth -= line.matches('}').count() as i32;
    }
    if !running || collecting || args.is_none() {
        return Err("job_unhealthy");
    }
    if args.as_deref() != Some(expected) {
        return Err("job_mismatch");
    }
    pid.filter(|n| *n > 0).ok_or("job_unhealthy")
}
fn listener(port: u16, code: i32, out: &str, err: &str) -> Result<()> {
    const UNKNOWN: &str = "listener_unreadable";
    let mut addresses = out.lines().filter_map(|s| s.strip_prefix('n'));
    if let Some(addr) = addresses.next() {
        return if code == 0 && addr == format!("127.0.0.1:{port}") && addresses.next().is_none() {
            Ok(())
        } else {
            Err(UNKNOWN)
        };
    }
    if !matches!(code, 0 | 1) {
        return Err(UNKNOWN);
    }
    let mut warnings = err.lines().map(str::trim).filter(|s| !s.is_empty());
    while let Some(line) = warnings.next() {
        if !matches!(
            &*line.split_whitespace().collect::<Vec<_>>(),
            [
                "lsof:",
                "WARNING:",
                "can't",
                "stat()",
                _,
                "file",
                "system",
                _
            ]
        ) || warnings.next() != Some("Output information may be incomplete.")
        {
            return Err(UNKNOWN);
        }
    }
    Err("busy")
}
fn owner(config: &Path, port: u16) -> Result<()> {
    let uid = crate::output::current_euid().ok_or("probe_unknown")?;
    let plist = crate::managed::home_dir().join(format!("Library/LaunchAgents/{LABEL}.plist"));
    let meta = plist.symlink_metadata().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "busy"
        } else {
            "plist_unreadable"
        }
    })?;
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != uid || meta.mode() & 0o022 != 0 {
        return Err("plist_untrusted");
    }
    let capture = |argv: &[&str]| {
        installed::bounded_capture(
            &argv.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            Duration::from_secs(2),
            65536,
            true,
        )
    };
    let (0, text, _) = capture(&[
        "/usr/bin/plutil",
        "-convert",
        "json",
        "-o",
        "-",
        "--",
        plist.to_str().ok_or("plist_unreadable")?,
    ])
    .map_err(|_| "plist_unreadable")?
    else {
        return Err("plist_unreadable");
    };
    let doc: Value = serde_json::from_str(&text).map_err(|_| "plist_unreadable")?;
    if doc["Label"] != LABEL {
        return Err("wrong_instance");
    }
    let args = doc["ProgramArguments"]
        .as_array()
        .and_then(|a| a.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or("wrong_instance")?;
    target(&args, config)?;
    let (code, out, err) = capture(&["/bin/launchctl", "print", &format!("gui/{uid}/{LABEL}")])
        .map_err(|_| "job_unreadable")?;
    if code != 0 {
        return Err(if err.contains("Could not find service") {
            "busy"
        } else {
            "job_unreadable"
        });
    }
    let pid = running_job(&out, &args)?;
    let lsof = find(&["/usr/sbin/lsof", "/usr/bin/lsof"])
        .ok()
        .flatten()
        .ok_or("listener_unreadable")?;
    let (code, out, err) = capture(&[
        lsof,
        "-nP",
        "-a",
        "-p",
        &pid.to_string(),
        &format!("-iTCP@127.0.0.1:{port}"),
        "-sTCP:LISTEN",
        "-F",
        "n",
    ])
    .map_err(|_| "listener_unreadable")?;
    listener(port, code, &out, &err)
}
fn collector(path: &Path) -> (&'static str, &'static str) {
    if !installed::collector_can_lock(path) {
        return ("fail", "not_private");
    }
    if path.exists() {
        return ("pass", "ok");
    }
    let Some(parent) = path.parent() else {
        return ("unknown", "parent_unreadable");
    };
    let Ok(meta) = parent.symlink_metadata() else {
        return ("unknown", "parent_unreadable");
    };
    if !meta.is_dir() {
        return ("fail", "parent_not_directory");
    }
    if !access(parent, libc::W_OK | libc::X_OK) {
        return ("fail", "parent_not_writable");
    }
    ("pass", "can_create")
}
pub(super) fn checks(root: &Path, report: &mut Report) {
    let dir = crate::macos::collector_state_dir(&preferred(root)).ok();
    let (status, reason) = dir
        .as_deref()
        .map(collector)
        .unwrap_or(("fail", "collector_state_unusable"));
    let (summary, fix) = match status {
        "pass" => ("当前用户可以使用采集目录。", ""),
        "unknown" => ("读不到采集目录，无法确认当前用户能不能用。", "请确认目录是否存在、属主是不是当前用户。预检没有创建目录。"),
        _ => ("当前用户用不了采集目录。", "请使用该用户自己的 0700 目录。接管目录若属 root，采集会改用旁边的同名 -user 目录，父目录也必须可写。打开面板不需要 mihomo。"),
    };
    let mut check = item("collector_directory", status, reason, summary, fix);
    if let Some(dir) = dir {
        check["path"] = json!(dir)
    }
    report.add(check);
    let doc = config(root).ok();
    let port = doc
        .as_ref()
        .and_then(|d| get(d, "dashboard"))
        .and_then(|d| get(d, "port"));
    let Some(Json::Int(port)) = port else {
        report.add(item(
            "dashboard_port",
            "skip",
            "not_configured",
            "没有已安装的面板端口。打开面板不检查接管组件。",
            "",
        ));
        return;
    };
    let port = *port as u16;
    let row =
        |state, reason, summary: String, fix| item("dashboard_port", state, reason, &summary, fix);
    let busy = "换一个端口，或停掉占用它的程序后再开面板。预检不会结束那个进程。";
    report.add(match listen(port) {
        Some(false) => pass("dashboard_port", &format!("面板端口 {port} 没有监听。")),
        None => row("unknown", "probe_unknown", format!("无法确认面板端口 {port} 是否空闲。"), "探测没有得到结果，所以这是 unknown。没有改动端口上的程序。"),
        Some(true) => match owner(&cli::config_path(root), port) {
            Ok(()) if status == "pass" => row("pass", "collector_running", format!("采集器已运行。面板端口 {port} 由当前用户的这份配置监听。"), ""),
            Ok(()) if status == "unknown" => row("unknown", "collector_unhealthy", format!("认得出面板端口 {port} 上的进程，但采集目录读不准，不能当成已正常运行。"), "无法确认采集目录，所以这是 unknown。没有停进程，也没有改端口。"),
            Ok(()) => row("fail", "collector_unhealthy", format!("面板端口 {port} 上的进程对得上当前配置，但采集目录不可用，不能当成已正常运行。"), "先让当前用户能用自己的采集目录。预检不会结束那个进程，也不会改端口。"),
            Err("wrong_config") => row("fail", "wrong_config", format!("面板端口 {port} 被另一份配置占用，不是当前 daemon.json。"), "这不是当前配置的采集器。预检不会结束那个进程，也不会改端口。"),
            Err("wrong_instance") => row("fail", "wrong_instance", format!("面板端口 {port} 上的进程不是当前这份 run-user 采集器。"), busy),
            Err("busy") => row("fail", "busy", format!("面板端口 {port} 已有程序在监听。"), busy),
            Err(e) => row("unknown", e, format!("无法确认面板端口 {port} 的监听者是不是当前这份采集器。"), "探测没有得到可信任的归属，所以这是 unknown。没有停进程，也没有改端口。"),
        },
    })
}

#[test]
fn only_matching_jobs_and_exact_listeners_count() {
    let job =
        "job = {\nstate = running\narguments = {\nfoo\nbar\n}\npid = 41\nchild = {\npid = 17\n}\n}";
    assert_eq!(running_job(job, &["foo", "bar"]), Ok(41));
    assert_eq!(running_job(job, &["foo"]), Err("job_mismatch"));
    assert_eq!(listener(42, 0, "p41\nn127.0.0.1:42\n", ""), Ok(()));
    for (code, out, err) in [
        (1, "", "unacceptable port specification"),
        (0, "n*:42", ""),
        (0, "n127.0.0.1:42\nn*:42", ""),
    ] {
        assert_eq!(listener(42, code, out, err), Err("listener_unreadable"));
    }
    assert_eq!(listener(42, 1, "", "lsof: WARNING: can't stat() nsfs file system /mnt/test\nOutput information may be incomplete."), Err("busy"));
}
