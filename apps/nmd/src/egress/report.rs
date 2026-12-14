//! Human-readable output is built only from the redacted status projection.
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

fn cell(value: &Value) -> String {
    match value {
        Value::String(s)
            if !s
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) =>
        {
            s.clone()
        }
        Value::Number(n) => n.to_string(),
        Value::Bool(true) => "yes".into(),
        Value::Bool(false) => "no".into(),
        _ => "-".into(),
    }
}

fn stamp(value: &Value) -> String {
    let Some(n) = value.as_f64() else {
        return "-".into();
    };
    let seconds = n.floor() as libc::time_t;
    let mut t = std::mem::MaybeUninit::<libc::tm>::uninit();
    if unsafe { libc::gmtime_r(&seconds, t.as_mut_ptr()) }.is_null() {
        return "-".into();
    }
    let t = unsafe { t.assume_init() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        i64::from(t.tm_year) + 1900,
        t.tm_mon + 1,
        t.tm_mday,
        t.tm_hour,
        t.tm_min,
        t.tm_sec
    )
}

fn width(text: &str) -> usize {
    text.chars().map(|c| c.width().unwrap_or(1).max(1)).sum()
}

fn table(lines: &mut Vec<String>, headers: Vec<&str>, rows: Vec<Vec<String>>) {
    if rows.is_empty() {
        lines.push("（无）".into());
        return;
    }
    let widths: Vec<_> = headers
        .iter()
        .enumerate()
        .map(|(i, s)| {
            rows.iter()
                .map(|row| width(&row[i]))
                .fold(width(s), usize::max)
        })
        .collect();
    let line = |row: Vec<String>| {
        row.into_iter()
            .zip(&widths)
            .map(|(s, n)| format!("{s}{}", " ".repeat(n - width(&s))))
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_owned()
    };
    lines.push(line(headers.into_iter().map(str::to_owned).collect()));
    lines.push(line(widths.iter().map(|n| "-".repeat(*n)).collect()));
    lines.extend(rows.into_iter().map(line));
}

fn sources(lines: &mut Vec<String>, items: &[Value]) {
    let display = items.iter().any(|s| s.get("display_name").is_some());
    let mut headers = vec!["ID", "类型", "连接", "节点", "期望出口", "刷新时间"];
    if display {
        headers.insert(1, "显示名");
    }
    let mut rows = Vec::new();
    let mut hidden = Vec::new();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for s in items {
        let id = cell(&s["id"]);
        let mut row = vec![
            id.clone(),
            cell(&s["kind"]),
            cell(&s["connection"]),
            cell(&s["node_count"]),
            if s["expected_ip_configured"] == true {
                "已配置".into()
            } else {
                "未配置".into()
            },
            stamp(&s["refreshed_at"]),
        ];
        if display {
            row.insert(1, cell(&s["display_name"]));
        }
        rows.push(row);
        if s["url"] == "[redacted]" {
            hidden.push(id.clone());
        }
        let reason = cell(&s["fallback"]);
        if let Some((_, ids)) = groups.iter_mut().find(|(r, _)| *r == reason) {
            ids.push(id);
        } else {
            groups.push((reason, vec![id]));
        }
    }
    table(lines, headers, rows);
    if !hidden.is_empty() {
        lines.push(format!("订阅地址: {} 已隐藏", hidden.join(", ")));
    }
    if groups.len() == 1 {
        lines.push(format!("回退 fallback: {}", groups[0].0));
    } else if !groups.is_empty() {
        lines.push("回退 fallback".into());
        for (reason, ids) in groups {
            lines.push(format!("  {}: {reason}", ids.join(", ")));
        }
    }
}

fn nodes(lines: &mut Vec<String>, items: &[Value]) {
    let display = items.iter().any(|s| s.get("display").is_some());
    let mut headers = vec!["ID", "通道", "协议"];
    if display {
        headers.push("显示名");
    }
    let rows = items
        .iter()
        .map(|s| {
            let mut row = vec![cell(&s["id"]), cell(&s["channel"]), cell(&s["protocol"])];
            if display {
                row.push(cell(&s["display"]));
            }
            row
        })
        .collect();
    table(lines, headers, rows);
}

pub(super) fn render(view: &Value, auto_only: bool) -> String {
    let mut lines = Vec::new();
    if !auto_only {
        lines.extend([
            "通道".to_owned(),
            format!("模式 mode: {}", cell(&view["mode"])),
            format!("分流组 group: {}", cell(&view["group"])),
        ]);
    }
    lines.push(format!(
        "选择 selection_mode: {}",
        cell(&view["selection_mode"])
    ));
    lines.push(format!(
        "期望 desired: {}",
        view["desired"].as_str().unwrap_or("未选择")
    ));
    if !auto_only {
        let controller = cell(&view["controller"]);
        let gloss = match controller.as_str() {
            "not_queried" => "未查询",
            "observed" => "已观测",
            _ => "不可用或尚未应用",
        };
        let none = if controller == "not_queried" {
            "未查询"
        } else {
            "未选择"
        };
        lines.extend([
            format!("当前 active: {}", view["active"].as_str().unwrap_or(none)),
            format!("控制器 controller: {controller}（{gloss}）"),
            format!("健康检查 health_check: {}", cell(&view["health_check"])),
            format!("业务探测 ai_business: {}", cell(&view["ai_business"])),
            format!("观测 observed_at: {}", stamp(&view["observed_at"])),
            String::new(),
            "来源".into(),
        ]);
        if let Some(rows) = view["sources"].as_array() {
            sources(&mut lines, rows);
        }
        lines.extend([String::new(), "节点".into()]);
        if let Some(rows) = view["nodes"].as_array() {
            nodes(&mut lines, rows);
        }
    }
    let auto = &view["auto"];
    if let Some(pins) = auto["candidates"].as_array() {
        if !auto_only {
            lines.push(String::new());
        }
        lines.push("自动策略".into());
        for (key, label) in [
            ("enabled", "启用"),
            ("paused", "暂停"),
            ("fail_after", "失败阈值"),
            ("recover_after", "恢复阈值"),
            ("cooldown", "冷却周期"),
        ] {
            lines.push(format!("{label} {key}: {}", cell(&auto[key])));
        }
        lines.push("候选 candidates".into());
        for (i, pin) in pins.iter().enumerate() {
            lines.push(format!(
                "  {}  {}  {}",
                i + 1,
                cell(&pin["source"]),
                cell(&pin["node"])
            ));
        }
    } else if auto_only {
        lines.push("自动策略: 未配置".into());
    }
    lines.join("\n")
}
