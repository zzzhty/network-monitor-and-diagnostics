//! User-owned app bundle and login item. The v1 receipt pins the install
//! locations even if the current checkout has different product metadata.
use crate::{
    desktop::{build, fail, io_error, Receipt, BAD, BIN},
    lifecycle::{lock, setting_get, setting_set},
    managed,
    output::{print_line, Fail},
    scope_install::plain_path,
};
use plist::{Dictionary, Value as Plist};
use serde_json::{json, Value};
use std::{
    ffi::{CString, OsString},
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

const USAGE: &str = "用法: nmd desktop install|uninstall|status 或 nmd desktop autostart on|off";
const KEYS: [&str; 4] = ["binary", "icon", "info", "autostart"];
const CONFIG: &str =
    "desktop_config_invalid:tauri.conf.json 缺少有效的 identifier/version/productName;未安装";
const CASE_ERROR: &str = "desktop_bundle_case_failed:应用包大小写未能改好;未删除原目录";

struct Product {
    id: String,
    version: String,
    name: String,
}
impl Product {
    fn read(root: &Path) -> Option<Self> {
        let bytes = fs::read(root.join("apps/desktop/src-tauri/tauri.conf.json")).ok()?;
        let doc: Value = serde_json::from_slice(&bytes).ok()?;
        let component = |key: &str| {
            doc[key]
                .as_str()
                .filter(|s| !s.is_empty() && !s.contains('/') && !s.chars().any(char::is_control))
                .map(str::to_owned)
        };
        Some(Self {
            id: component("identifier")?,
            version: component("version")?,
            name: component("productName")?,
        })
    }
    fn app(&self) -> PathBuf {
        managed::home_dir()
            .join("Applications")
            .join(format!("{}.app", self.name))
    }
    fn paths(&self) -> Value {
        let contents = self.app().join("Contents");
        json!({
            "binary":contents.join("MacOS").join(BIN),
            "info":contents.join("Info.plist"),
            "icon":contents.join("Resources/AppIcon.icns"),
            "autostart":managed::home_dir().join(format!("Library/LaunchAgents/{}.plist",self.id))
        })
    }
    fn info(&self) -> Result<Vec<u8>, Fail> {
        let mut dict = Dictionary::new();
        for (key, value) in [
            ("CFBundleDevelopmentRegion", "zh_CN"),
            ("CFBundleExecutable", BIN),
            ("CFBundleIdentifier", &self.id),
            ("CFBundleInfoDictionaryVersion", "6.0"),
            ("CFBundleName", &self.name),
            ("CFBundleDisplayName", &self.name),
            ("CFBundlePackageType", "APPL"),
            ("CFBundleIconFile", "AppIcon"),
            ("CFBundleShortVersionString", &self.version),
            ("CFBundleVersion", &self.version),
            ("LSMinimumSystemVersion", "10.13"),
        ] {
            dict.insert(key.into(), value.into());
        }
        dict.insert("NSHighResolutionCapable".into(), true.into());
        xml(&Plist::Dictionary(dict))
    }
}

fn xml(value: &Plist) -> Result<Vec<u8>, Fail> {
    let mut bytes = Vec::new();
    value
        .to_writer_xml(&mut bytes)
        .map_err(|e| fail(&format!("desktop_io_error: {e}")))?;
    Ok(bytes)
}

fn bundle<'a>(r: &'a Receipt<'_>) -> Result<&'a Path, Fail> {
    r.path("binary").ancestors().nth(3).ok_or_else(|| fail(BAD))
}

// A syntactically valid path alone cannot authorize deletion of a directory.
fn validate_layout(r: &Receipt<'_>) -> Result<(), Fail> {
    let app = bundle(r)?;
    let home = managed::home_dir();
    let agent = r.path("autostart");
    if app.parent() != Some(home.join("Applications").as_path())
        || app.extension().is_none_or(|s| s != "app")
        || r.path("binary") != app.join("Contents/MacOS").join(BIN)
        || r.path("info") != app.join("Contents/Info.plist")
        || r.path("icon") != app.join("Contents/Resources/AppIcon.icns")
        || agent.parent() != Some(home.join("Library/LaunchAgents").as_path())
        || agent.extension().is_none_or(|s| s != "plist")
    {
        return Err(fail(BAD));
    }
    Ok(())
}

fn preflight(r: &Receipt<'_>) -> Result<(), Fail> {
    let app = plain_path(bundle(r)?)?;
    let has_bundle_receipt = ["binary", "info", "icon"]
        .iter()
        .any(|k| r.data["files"].get(k).is_some());
    if app.try_exists().map_err(io_error)? && (!app.is_dir() || !has_bundle_receipt) {
        return Err(fail(&format!(
            "desktop_file_not_owned:存在无归属记录的应用包;未覆盖/删除: {}",
            app.display()
        )));
    }
    for key in KEYS {
        r.check(key)?;
    }
    Ok(())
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
    let value = Plist::from_file(info).ok()?;
    let dict = value.as_dictionary()?;
    ["CFBundleDisplayName", "CFBundleName"]
        .into_iter()
        .find_map(|key| {
            dict.get(key)?
                .as_string()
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
fn status(r: &Receipt<'_>, product: Option<&Product>) -> Result<String, Fail> {
    let app = bundle(r)?;
    let installed = if r.path("binary").is_file() {
        "已安装"
    } else {
        "未安装"
    };
    let exists = if app.is_dir() { "存在" } else { "不存在" };
    let autostart = if r.path("autostart").is_file() {
        "已开启"
    } else {
        "未开启"
    };
    let hint = product
        .and_then(|p| hint(app, r.path("info"), &p.name))
        .unwrap_or_default();
    let scope = managed::scope_name(r.root, "macos")?;
    Ok(format!("安装范围: {scope}\n桌面壳: {installed}\n应用包: {} ({exists})\n开机自启: {autostart}\n{hint}提示: 开启自启 nmd desktop autostart on;卸载 nmd desktop uninstall",app.display()))
}

fn rename_exclusive(from: &Path, to: &Path) -> Result<(), Fail> {
    let path = |p: &Path| CString::new(p.as_os_str().as_encoded_bytes()).map_err(|_| fail(BAD));
    let (from, to) = (path(from)?, path(to)?);
    // SAFETY: both strings live through the call. Never replace a competing entry.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(fail(CASE_ERROR));
    }
    Ok(())
}
fn rename_case(stored: &Path, desired: &Path) -> Result<(), Fail> {
    let original = stored.symlink_metadata().map_err(io_error)?;
    let same = |m: &fs::Metadata| (m.dev(), m.ino()) == (original.dev(), original.ino());
    if !original.is_dir() {
        return Err(fail(CASE_ERROR));
    }
    match desired.symlink_metadata() {
        Ok(m) if !same(&m) => {
            return Err(fail(
                "desktop_bundle_case_conflict:目标目录已被另一份应用占用;未改名、未删除",
            ))
        }
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(io_error(e)),
        _ => {}
    }
    // On case-insensitive APFS the old and new paths may identify one inode.
    // Keep the temporary directory if rollback fails; never recursively drop it.
    let scratch = tempfile::Builder::new()
        .prefix(".nmd-bundle-case-")
        .tempdir_in(stored.parent().unwrap())
        .map_err(io_error)?
        .keep();
    let temp = scratch.join("bundle");
    let result = rename_exclusive(stored, &temp).and_then(|()| {
        if let Err(err) = rename_exclusive(&temp, desired) {
            rename_exclusive(&temp, stored)
                .map_err(|_| fail(&format!("{CASE_ERROR}: {}", temp.display())))?;
            return Err(err);
        }
        if !desired.symlink_metadata().is_ok_and(|m| same(&m))
            || stored_name(desired).as_deref() != desired.file_name().and_then(|s| s.to_str())
        {
            return Err(fail(CASE_ERROR));
        }
        Ok(())
    });
    let _ = fs::remove_dir(scratch);
    result
}

fn updated_agent(mut doc: Plist, old: &Path, new: &Path) -> Result<Option<Vec<u8>>, Fail> {
    let args = doc
        .as_dictionary_mut()
        .and_then(|d| d.get_mut("ProgramArguments"))
        .and_then(Plist::as_array_mut)
        .filter(|a| a.iter().all(|v| v.as_string().is_some()))
        .ok_or_else(|| fail("desktop_autostart_unreadable:登录项没有程序参数;未改写、未删除"))?;
    let mut changed = false;
    for arg in args {
        if arg.as_string() == old.to_str() {
            *arg = Plist::String(new.to_string_lossy().into_owned());
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    // Match plistlib's spelling of quotes in rewritten string values. The
    // plist writer emits user data only as text, never as XML attributes.
    let text = String::from_utf8(xml(&doc)?).map_err(|_| fail(BAD))?;
    Ok(Some(
        text.replace("&quot;", "\"")
            .replace("&apos;", "'")
            .into_bytes(),
    ))
}

fn align_case(r: &mut Receipt<'_>, desired: &Path) -> Result<(), Fail> {
    let current = bundle(r)?.to_owned();
    if !current.try_exists().map_err(io_error)?
        || !current
            .as_os_str()
            .eq_ignore_ascii_case(desired.as_os_str())
    {
        return Ok(());
    }
    let stored = current.with_file_name(stored_name(&current).ok_or_else(|| fail(CASE_ERROR))?);
    if current == desired && stored == desired {
        return Ok(());
    }
    let previous = r.data["paths"].clone();
    let mut paths = previous.clone();
    for key in ["binary", "info", "icon"] {
        paths[key] =
            json!(desired.join(r.path(key).strip_prefix(&current).map_err(|_| fail(BAD))?));
    }
    let agent = r.path("autostart");
    let update =
        if current != desired && agent.is_file() && r.data["files"].get("autostart").is_some() {
            let doc = Plist::from_file(agent).map_err(|_| {
                fail("desktop_autostart_unreadable:登录项不是可解析的 plist;未改写、未删除")
            })?;
            updated_agent(
                doc,
                r.path("binary"),
                Path::new(paths["binary"].as_str().unwrap()),
            )?
        } else {
            None
        };
    if stored != desired {
        rename_case(&stored, desired)?;
    }
    r.data["paths"] = paths;
    if let Err(err) = r.save() {
        r.data["paths"] = previous;
        if stored != desired {
            rename_case(desired, &stored)?;
        }
        return Err(err);
    }
    if let Some(bytes) = update {
        r.write("autostart", &bytes, 0o644)?;
    }
    Ok(())
}

fn install(r: &mut Receipt<'_>, product: &Product) -> Result<String, Fail> {
    if managed::scope_name(r.root, "macos")? != "user" {
        return Err(fail("desktop_requires_user_scope:桌面壳仅支持用户范围安装"));
    }
    preflight(r)?;
    let dir = r.root.join("apps/desktop/src-tauri");
    let icon = dir.join("icons/icon.icns");
    if dir.join("Cargo.toml").is_file() && !icon.is_file() {
        return Err(fail(
            "desktop_icons_missing:管理安装缺少桌面壳图标(icon.icns);请先 nmd update 后重试",
        ));
    }
    let binary = fs::read(build(&dir)?).map_err(io_error)?;
    let icon = fs::read(icon).map_err(io_error)?;
    let info = product.info()?;
    preflight(r)?;
    r.save()?;
    align_case(r, &product.app())?;
    r.write("binary", &binary, 0o755)?;
    r.write("icon", &icon, 0o644)?;
    r.write("info", &info, 0o644)?;
    setting_set(r.root, "desktopInstalled", "true")?;
    Ok(format!(
        "已安装: {}\n开机自启(默认关): nmd desktop autostart on",
        bundle(r)?.display()
    ))
}

fn autostart(r: &mut Receipt<'_>, on: bool) -> Result<String, Fail> {
    if !on {
        r.remove("autostart")?;
        setting_set(r.root, "desktopAutostart", "false")?;
        return Ok("开机自启已关闭".into());
    }
    r.check("autostart")?;
    if !r.recorded
        || setting_get(r.root, "desktopInstalled")? != "true"
        || !r.path("binary").is_file()
    {
        return Err(fail("desktop_not_installed:请先运行 nmd desktop install"));
    }
    r.check("binary")?;
    let label = r
        .path("autostart")
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| fail(BAD))?;
    let mut dict = Dictionary::new();
    dict.insert("Label".into(), label.into());
    dict.insert(
        "ProgramArguments".into(),
        Plist::Array(vec![r.path("binary").to_string_lossy().as_ref().into()]),
    );
    dict.insert("RunAtLoad".into(), true.into());
    r.write("autostart", &xml(&Plist::Dictionary(dict))?, 0o644)?;
    setting_set(r.root, "desktopAutostart", "true")?;
    Ok(format!("开机自启已开启: {}", r.path("autostart").display()))
}

fn uninstall(r: &mut Receipt<'_>) -> Result<String, Fail> {
    preflight(r)?;
    let app = bundle(r)?.to_owned();
    let complete = app.is_dir()
        && ["binary", "icon", "info"]
            .iter()
            .all(|k| r.path(k).is_file());
    for key in KEYS {
        r.remove(key)?;
    }
    plain_path(&app)?;
    if complete {
        fs::remove_dir_all(app).map_err(io_error)?;
    } else if r.recorded {
        for dir in ["Contents/MacOS", "Contents/Resources", "Contents", ""] {
            match fs::remove_dir(app.join(dir)) {
                Err(e)
                    if !matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
                    ) =>
                {
                    return Err(io_error(e))
                }
                _ => {}
            }
        }
    }
    setting_set(r.root, "desktopInstalled", "false")?;
    setting_set(r.root, "desktopAutostart", "false")?;
    Ok("桌面壳已卸载;保留 cargo 构建缓存,不影响 dashboard 与监控。".into())
}

fn command(root: &Path, args: &[&str]) -> Result<String, Fail> {
    managed::require_managed(root, "macos")?;
    let _guard = lock(&root.join(".git/nmd.lock"))?;
    match args {
        ["status" | "install" | "uninstall"] | ["autostart", "on" | "off"] => {}
        ["autostart", ..] => return Err(fail("用法: nmd desktop autostart on|off")),
        _ => return Err(fail(USAGE)),
    }
    let product = Product::read(root);
    let mut r = Receipt::load(root, &KEYS, || {
        product
            .as_ref()
            .map(Product::paths)
            .ok_or_else(|| fail(CONFIG))
    })?;
    if args == ["status"] {
        return status(&r, product.as_ref());
    }
    validate_layout(&r)?;
    match args {
        ["install"] => install(&mut r, product.as_ref().ok_or_else(|| fail(CONFIG))?),
        ["uninstall"] => uninstall(&mut r),
        ["autostart", state] => autostart(&mut r, *state == "on"),
        _ => unreachable!(),
    }
}

pub(super) fn run(root: &Path, args: &[OsString]) -> i32 {
    if args
        .first()
        .is_none_or(|a| matches!(a.to_str(), Some("help" | "--help" | "-h")))
    {
        return print_line(&format!(
            "{USAGE}\n用户级桌面壳(Linux/macOS);构建需要 Rust 工具链。详见 docs/desktop.md。"
        ));
    }
    let args: Vec<_> = args.iter().map(|s| s.to_str().unwrap_or("")).collect();
    match command(root, &args) {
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
        Receipt::validate(root, &KEYS, good.clone(), true)
            .unwrap()
            .path("autostart"),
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
        assert!(
            Receipt::validate(root, &KEYS, altered, true).is_err(),
            "{ptr}"
        )
    }
}

#[test]
fn case_migration_refuses_a_different_directory_even_if_empty() {
    // Two different names exercise the other-inode branch even on default APFS.
    let parent = tempfile::tempdir().unwrap();
    let old = parent.path().join("legacy.app");
    let occupied = parent.path().join("NMD.app");
    fs::create_dir(&old).unwrap();
    fs::create_dir(&occupied).unwrap();
    let inode = occupied.metadata().unwrap().ino();
    assert!(
        matches!(rename_case(&old, &occupied), Err(Fail::Message(reason)) if reason.starts_with("desktop_bundle_case_conflict"))
    );
    assert!(old.is_dir());
    assert_eq!(occupied.metadata().unwrap().ino(), inode);
}
