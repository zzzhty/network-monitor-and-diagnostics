//! Read-only desktop inventory. A v1 receipt identifies the recorded paths,
//! never authority to remove or replace the files at those paths.
use crate::{
    lifecycle, managed,
    output::{print_line, Fail},
};
use serde_json::Value;
use std::{
    fs,
    path::{Component, Path, PathBuf},
    time::Duration,
};

const USAGE: &str = "用法: nmd desktop install|uninstall|status 或 nmd desktop autostart on|off";
fn invalid() -> Fail {
    Fail::Message("desktop_invalid_receipt:安装归属记录无效;未修改文件".into())
}
struct Paths {
    binary: PathBuf,
    info: PathBuf,
    autostart: PathBuf,
}

fn recorded(root: &Path, raw: &str) -> Result<Paths, Fail> {
    let doc: Value = serde_json::from_str(raw).map_err(|_| invalid())?;
    let paths = doc["paths"].as_object().ok_or_else(invalid)?;
    let files = doc["files"].as_object().ok_or_else(invalid)?;
    if doc["version"] != 1 || doc["root"].as_str() != root.to_str() || paths.len() != 4 {
        return Err(invalid());
    }
    for (key, fp) in files {
        if !paths.contains_key(key)
            || fp.as_object().is_none_or(|m| m.len() != 2)
            || fp["size"].as_u64().is_none()
            || fp["sha256"].as_str().is_none_or(|s| s.len() != 64)
        {
            return Err(invalid());
        }
    }
    let path = |key: &str| {
        let s = paths.get(key).and_then(Value::as_str).ok_or_else(invalid)?;
        let p = Path::new(s);
        if !p.is_absolute()
            || s.chars().any(|c| c.is_ascii_control())
            || p.components().any(|c| c == Component::ParentDir)
        {
            return Err(invalid());
        }
        Ok(p.to_path_buf())
    };
    path("icon")?;
    Ok(Paths {
        binary: path("binary")?,
        info: path("info")?,
        autostart: path("autostart")?,
    })
}

fn metadata(root: &Path) -> Option<(String, String)> {
    let bytes = fs::read(root.join("apps/desktop/src-tauri/tauri.conf.json")).ok()?;
    let doc: Value = serde_json::from_slice(&bytes).ok()?;
    let component = |key: &str| {
        doc[key]
            .as_str()
            .filter(|s| !s.is_empty() && !s.contains('/') && !s.chars().any(char::is_control))
            .map(str::to_owned)
    };
    component("version")?;
    Some((component("identifier")?, component("productName")?))
}
fn defaults(id: &str, product: &str) -> Paths {
    let home = managed::home_dir();
    let contents = home.join(format!("Applications/{product}.app/Contents"));
    Paths {
        binary: contents.join("MacOS/nmd-desktop"),
        info: contents.join("Info.plist"),
        autostart: home.join(format!("Library/LaunchAgents/{id}.plist")),
    }
}
fn stored_name(app: &Path) -> Option<String> {
    let wanted = app.file_name()?.to_str()?;
    let mut found = None;
    let mut ambiguous = false;
    for entry in app.parent()?.read_dir().ok()? {
        let name = entry.ok()?.file_name();
        let Some(name) = name.to_str() else { continue };
        if name == wanted {
            return Some(name.into());
        }
        if name.eq_ignore_ascii_case(wanted) {
            ambiguous |= found.is_some();
            found = Some(name.to_owned());
        }
    }
    if ambiguous {
        None
    } else {
        found
    }
}
fn visible_name(info: &Path) -> Option<String> {
    if !info.is_file() {
        return None;
    }
    let (0, out) = super::bounded_output(
        &[
            "/usr/bin/plutil".into(),
            "-convert".into(),
            "json".into(),
            "-o".into(),
            "-".into(),
            "--".into(),
            info.to_str()?.into(),
        ],
        Duration::from_secs(2),
        65536,
    )
    .ok()?
    else {
        return None;
    };
    let doc: Value = serde_json::from_str(&out).ok()?;
    ["CFBundleDisplayName", "CFBundleName"]
        .into_iter()
        .find_map(|key| {
            doc[key]
                .as_str()
                .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
                .map(str::to_owned)
        })
}
fn hint(app: &Path, info: &Path, product: &str) -> Option<String> {
    if !app.exists() {
        return None;
    }
    let stored = stored_name(app);
    let visible = visible_name(info);
    let wanted = format!("{product}.app");
    if !stored
        .as_ref()
        .is_some_and(|s| s.eq_ignore_ascii_case(&wanted) && s != &wanted)
        && visible.as_deref().is_none_or(|name| name == product)
    {
        return None;
    }
    let shown = visible.or(stored)?;
    Some(format!("显示名称: {shown}。源码产品名是 {product}。nmd update 不会重装桌面壳；要改菜单名和目录大小写，请运行 nmd desktop install（无 sudo，会构建）。\n"))
}
fn status(root: &Path, valid_args: bool) -> Result<String, Fail> {
    managed::require_managed(root, "macos")?;
    let _guard = lifecycle::lock(&root.join(".git/nmd.lock"))?;
    if !valid_args {
        return Err(Fail::Message(USAGE.into()));
    }
    let receipt = managed::read_setting(root, "desktopReceipt")?;
    let meta = metadata(root);
    let paths = if receipt.is_empty() {
        let (id,product)=meta.as_ref().ok_or_else(||Fail::Message("desktop_config_invalid:tauri.conf.json 缺少有效的 identifier/version/productName;未安装".into()))?;
        defaults(id, product)
    } else {
        recorded(root, &receipt)?
    };
    let app = paths.binary.ancestors().nth(3).ok_or_else(invalid)?;
    let installed = if paths.binary.is_file() {
        "已安装"
    } else {
        "未安装"
    };
    let exists = if app.is_dir() { "存在" } else { "不存在" };
    let autostart = if paths.autostart.is_file() {
        "已开启"
    } else {
        "未开启"
    };
    let hint = meta
        .and_then(|(_, product)| hint(app, &paths.info, &product))
        .unwrap_or_default();
    let scope = managed::scope_name(root, "macos")?;
    Ok(format!("安装范围: {scope}\n桌面壳: {installed}\n应用包: {} ({exists})\n开机自启: {autostart}\n{hint}提示: 开启自启 nmd desktop autostart on;卸载 nmd desktop uninstall",app.display()))
}
pub(super) fn run(root: &Path, args: &[std::ffi::OsString]) -> i32 {
    if args.first().is_none_or(|a| a != "status") {
        return print_line(&format!(
            "{USAGE}\n用户级桌面壳(Linux/macOS);构建需要 Rust 工具链。详见 docs/desktop.md。"
        ));
    }
    match status(root, args.len() == 1) {
        Ok(body) => print_line(&body),
        Err(err) => err.render(),
    }
}

#[test]
fn receipt_rejects_wrong_home_missing_keys_and_invalid_fingerprints() {
    use serde_json::json;
    let root = Path::new("/Users/demo/.nmd");
    let good = json!({"version":1,"root":root,"paths":{"binary":"/apps/old.app/Contents/MacOS/nmd-desktop","info":"/info","icon":"/icon","autostart":"/old.plist"},"files":{"info":{"size":1,"sha256":"0".repeat(64)}}});
    assert_eq!(
        recorded(root, &good.to_string()).unwrap().autostart,
        Path::new("/old.plist")
    );
    for (ptr, bad) in [
        ("/root", json!("/other")),
        ("/paths/icon", Value::Null),
        ("/paths/autostart", json!("/tmp/../file")),
        ("/files/info/size", json!(-1)),
        ("/files/info/sha256", json!("invalid")),
    ] {
        let mut altered = good.clone();
        *altered.pointer_mut(ptr).unwrap() = bad;
        assert!(recorded(root, &altered.to_string()).is_err(), "{ptr}")
    }
}
