//! Linux desktop ownership is recorded in the managed checkout. The same
//! receipt must survive upgrades and a later change of XDG directories.
use crate::{
    lifecycle::{lock, setting_get, setting_set},
    managed,
    output::Fail,
    scope_install::plain_path,
    sha256::sha256,
};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

const KEYS: [&str; 4] = ["binary", "icon", "entry", "autostart"];
const BAD: &str = "desktop_invalid_receipt:安装归属记录无效;未修改文件";
const BIN: &str = "nmd-desktop";
fn fail(reason: &str) -> Fail {
    Fail::Message(reason.to_owned())
}
fn io_error(e: io::Error) -> Fail {
    fail(&format!("desktop_io_error: {e}"))
}

fn xdg(key: &str, default: &str) -> PathBuf {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| managed::home_dir().join(default))
}

struct Receipt<'a> {
    root: &'a Path,
    data: Value,
    recorded: bool,
}

fn fingerprint(bytes: &[u8]) -> Value {
    use std::fmt::Write;
    let mut digest = String::with_capacity(64);
    for byte in sha256(bytes) {
        write!(&mut digest, "{byte:02x}").unwrap();
    }
    json!({"size":bytes.len(),"sha256":digest})
}

impl<'a> Receipt<'a> {
    fn load(root: &'a Path) -> Result<Self, Fail> {
        let raw = setting_get(root, "desktopReceipt")?;
        let recorded = !raw.is_empty();
        let data: Value = if recorded {
            serde_json::from_str(&raw).map_err(|_| fail(BAD))?
        } else {
            let share = xdg("XDG_DATA_HOME", ".local/share");
            json!({"version":1,"root":root,"files":{},"paths":{
                "binary":Path::new(&setting_get(root,"binDir")?).join(BIN),
                "icon":share.join("icons/hicolor/32x32/apps/nmd-desktop.png"),
                "entry":share.join("applications/nmd-desktop.desktop"),
                "autostart":xdg("XDG_CONFIG_HOME",".config").join("autostart/nmd-desktop.desktop")
            }})
        };
        let paths = data["paths"].as_object().ok_or_else(|| fail(BAD))?;
        let files = data["files"].as_object().ok_or_else(|| fail(BAD))?;
        if data["version"] != 1
            || data["root"] != json!(root)
            || paths.len() != KEYS.len()
            || KEYS.iter().any(|k| {
                !data["paths"][k].as_str().is_some_and(|p| {
                    Path::new(p).is_absolute()
                        && !p.contains(['\r', '\n', '\0'])
                        && !p.split('/').any(|s| s == "..")
                })
            })
            || files.iter().any(|(k, v)| {
                !KEYS.contains(&k.as_str())
                    || v.as_object().is_none_or(|m| m.len() != 2)
                    || !v["size"].is_u64()
                    || !v["sha256"]
                        .as_str()
                        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            })
        {
            return Err(fail(BAD));
        }
        Ok(Self {
            root,
            data,
            recorded,
        })
    }
    fn path(&self, key: &str) -> &Path {
        Path::new(self.data["paths"][key].as_str().expect("validated path"))
    }
    fn save(&self) -> Result<(), Fail> {
        setting_set(self.root, "desktopReceipt", &self.data.to_string())
    }
    fn check(&self, key: &str) -> Result<(), Fail> {
        let path = plain_path(self.path(key))?;
        let m = match path.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io_error(e)),
            Ok(m) => m,
        };
        let owned = &self.data["files"][key];
        if !m.is_file()
            || m.nlink() != 1
            || Some(m.uid()) != crate::output::current_euid()
            || m.mode() & 0o022 != 0
            || owned["size"] != m.len()
            || *owned != fingerprint(&fs::read(&path).map_err(io_error)?)
        {
            return Err(fail(&format!(
                "desktop_file_not_owned:文件不属于此安装或已被修改;未覆盖/删除: {}",
                path.display()
            )));
        }
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Result<(), Fail> {
        self.check(key)?;
        match fs::remove_file(self.path(key)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(io_error(e)),
            _ => {}
        }
        if self.recorded {
            self.data["files"].as_object_mut().unwrap().remove(key);
            self.save()?;
        }
        Ok(())
    }
    fn write(&mut self, key: &str, bytes: &[u8], mode: u32) -> Result<(), Fail> {
        let path = plain_path(self.path(key))?;
        let dir = path.parent().ok_or_else(|| fail(BAD))?;
        fs::create_dir_all(dir).map_err(io_error)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(io_error)?;
        temp.write_all(bytes).map_err(io_error)?;
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(mode))
            .map_err(io_error)?;
        temp.as_file().sync_all().map_err(io_error)?;
        self.check(key)?;
        temp.persist(path).map_err(|e| io_error(e.error))?;
        self.data["files"][key] = fingerprint(bytes);
        self.save()
    }
    fn entry(&mut self, key: &str) -> Result<(), Fail> {
        let binary = self
            .path("binary")
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('%', "%%")
            .replace('$', "\\$")
            .replace('`', "\\`");
        let contents = format!("[Desktop Entry]\nType=Application\nVersion=1.0\nName=NMD\nComment=网络监控与诊断 · 出口节点面板\nExec=\"{binary}\"\nIcon=nmd-desktop\nCategories=Network;Utility;\nTerminal=false\n");
        self.write(key, contents.as_bytes(), 0o644)
    }
    fn install(&mut self) -> Result<(), Fail> {
        if managed::linux_scope(self.root)? != "user" {
            return Err(fail("desktop_requires_user_scope:桌面壳仅支持用户范围安装"));
        }
        for key in KEYS {
            self.check(key)?;
        }
        let dir = self.root.join("apps/desktop/src-tauri");
        if !dir.join("Cargo.toml").is_file() {
            return Err(fail(
                "desktop_crate_missing:管理安装缺少桌面壳源码;请先 nmd update 后重试",
            ));
        }
        println!("正在构建桌面壳(cargo build --release --locked,首次可能需要数分钟)...");
        match Command::new("cargo")
            .args(["build", "--release", "--locked"])
            .current_dir(&dir)
            .status()
        {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(fail(
                    "desktop_requires_cargo:未找到 cargo;请先安装 Rust 工具链(rustup)后重试",
                ))
            }
            Ok(s) if s.success() => {}
            _ => {
                return Err(fail(
                    "desktop_build_failed:cargo 构建失败;请检查上方输出后重试",
                ))
            }
        }
        let built = dir.join("target/release").join(BIN);
        if !built
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.mode() & 0o111 != 0)
        {
            return Err(fail("desktop_build_output_missing:构建产物缺失或不可执行"));
        }
        self.save()?;
        self.write("binary", &fs::read(built).map_err(io_error)?, 0o755)?;
        self.write(
            "icon",
            &fs::read(dir.join("icons/icon.png")).map_err(io_error)?,
            0o644,
        )?;
        self.entry("entry")?;
        setting_set(self.root, "desktopInstalled", "true")?;
        println!(
            "已安装: {}\n桌面入口: {}\n开机自启(默认关): nmd desktop autostart on",
            self.path("binary").display(),
            self.path("entry").display()
        );
        Ok(())
    }
}

pub(super) fn run(root: &Path, args: &[&str]) -> Result<(), Fail> {
    managed::require_managed(root, "linux")?;
    let _guard = lock(&root.join(".git/nmd.lock"))?;
    let mut receipt = Receipt::load(root)?;
    match args {
        ["install"] => return receipt.install(),
        ["status"] => {
            let binary = receipt.path("binary");
            let entry = receipt.path("entry");
            let installed = if binary.is_file() {
                "已安装"
            } else {
                "未安装"
            };
            let exists = if entry.is_file() {
                "存在"
            } else {
                "不存在"
            };
            let autostart = if receipt.path("autostart").is_file() {
                "已开启"
            } else {
                "未开启"
            };
            println!(
                "安装范围: {}\n桌面壳: {installed}\n二进制: {}",
                managed::linux_scope(root)?,
                binary.display()
            );
            println!(
                "桌面入口: {} ({exists})\n开机自启: {autostart}",
                entry.display()
            );
            println!("提示: 开启自启 nmd desktop autostart on;卸载 nmd desktop uninstall");
        }
        ["uninstall"] => {
            for key in KEYS {
                receipt.check(key)?;
            }
            for key in KEYS {
                receipt.remove(key)?;
            }
            setting_set(root, "desktopInstalled", "false")?;
            setting_set(root, "desktopAutostart", "false")?;
            println!("桌面壳已卸载;保留 cargo 构建缓存,不影响 dashboard 与监控。");
        }
        ["autostart", "on"] => {
            receipt.check("autostart")?;
            if !receipt.recorded
                || setting_get(root, "desktopInstalled")? != "true"
                || !receipt.path("binary").is_file()
            {
                return Err(fail("desktop_not_installed:请先运行 nmd desktop install"));
            }
            receipt.check("binary")?;
            receipt.entry("autostart")?;
            setting_set(root, "desktopAutostart", "true")?;
            println!("开机自启已开启: {}", receipt.path("autostart").display());
        }
        ["autostart", "off"] => {
            receipt.remove("autostart")?;
            setting_set(root, "desktopAutostart", "false")?;
            println!("开机自启已关闭");
        }
        ["autostart", ..] => return Err(fail("用法: nmd desktop autostart on|off")),
        _ => {
            return Err(fail(
                "用法: nmd desktop install|uninstall|status 或 nmd desktop autostart on|off",
            ))
        }
    }
    Ok(())
}
