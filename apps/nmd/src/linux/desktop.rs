//! Linux desktop ownership is recorded in the managed checkout. The same
//! receipt must survive upgrades and a later change of XDG directories.
use crate::{
    desktop::{build, fail, io_error, Receipt, BIN},
    lifecycle::{lock, setting_get, setting_set},
    managed,
    output::Fail,
};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const KEYS: [&str; 4] = ["binary", "icon", "entry", "autostart"];
fn xdg(key: &str, default: &str) -> PathBuf {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| managed::home_dir().join(default))
}

fn defaults(root: &Path) -> Result<Value, Fail> {
    let share = xdg("XDG_DATA_HOME", ".local/share");
    Ok(json!({
        "binary": Path::new(&setting_get(root,"binDir")?).join(BIN),
        "icon": share.join("icons/hicolor/32x32/apps/nmd-desktop.png"),
        "entry": share.join("applications/nmd-desktop.desktop"),
        "autostart": xdg("XDG_CONFIG_HOME",".config").join("autostart/nmd-desktop.desktop")
    }))
}

impl Receipt<'_> {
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
        let built = build(&dir)?;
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
    let mut receipt = Receipt::load(root, &KEYS, || defaults(root))?;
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
