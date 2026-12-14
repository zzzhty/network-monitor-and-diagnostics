#![cfg(target_os = "macos")]

use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::{symlink, MetadataExt, PermissionsExt},
    process::Command,
};

#[test]
fn managed_desktop_without_python_preserves_ownership_and_migrates_case() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let home = temp
        .path()
        .canonicalize()
        .unwrap()
        .join("home & <test> \"'");
    let root = home.join("checkout");
    let tools = home.join("tools");
    let dir = root.join("apps/desktop/src-tauri");
    for path in [&tools, &dir.join("icons"), &root.join("apps/nmd")] {
        fs::create_dir_all(path).unwrap();
    }
    let git = |args: &[&str]| {
        let out = Command::new("/usr/bin/git")
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    git(&["init", "-q"]);
    for key in ["home", "configDir", "stateDir"] {
        git(&["config", &format!("nmd.{key}"), root.to_str().unwrap()]);
    }
    git(&["config", "nmd.scope", "user"]);
    symlink("/usr/bin/git", tools.join("git")).unwrap();
    for path in [
        root.join("apps/nmd/Cargo.toml"),
        dir.join("Cargo.toml"),
        dir.join("icons/icon.icns"),
    ] {
        fs::write(path, "fixture").unwrap();
    }
    let product = |name: &str| {
        fs::write(
            dir.join("tauri.conf.json"),
            json!({"identifier":"test.nmd","version":"1.2","productName":name}).to_string(),
        )
        .unwrap();
    };
    product("nmd");
    let exe = root.join("nmd");
    fs::copy(env!("CARGO_BIN_EXE_nmd"), &exe).unwrap();
    let run = |args: &[&str], ok: bool, expected: &str| {
        let out = Command::new(&exe)
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &tools)
            .arg("desktop")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
        let stream = String::from_utf8(if ok { out.stdout } else { out.stderr }).unwrap();
        assert!(stream.contains(expected), "{args:?} {stream:?}");
    };
    let app = home.join("Applications/nmd.app");
    let agent = home.join("Library/LaunchAgents/test.nmd.plist");
    run(&["autostart", "on"], false, "desktop_not_installed");
    run(&["install"], false, "desktop_requires_cargo");
    assert!(!app.exists());
    let cargo = tools.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
set -e
[ "$*" = "build --release --locked" ]
/bin/mkdir -p target/release
echo binary > target/release/nmd-desktop
/bin/chmod +x target/release/nmd-desktop
"#,
    )
    .unwrap();
    fs::set_permissions(cargo, fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir_all(&app).unwrap();
    run(&["install"], false, "desktop_file_not_owned");
    assert!(!dir.join("target").exists());
    fs::remove_dir(&app).unwrap();
    run(&["install"], true, "已安装");
    assert!(!agent.exists());
    let inode = app.metadata().unwrap().ino();
    run(&["autostart", "on"], true, "已开启");
    product("NMD");
    run(&["status"], true, "不会重装桌面壳");
    run(&["install"], true, "NMD.app");
    let new = home.join("Applications/NMD.app");
    assert_eq!(new.metadata().unwrap().ino(), inode);
    assert_eq!(
        new.parent()
            .unwrap()
            .read_dir()
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .file_name(),
        "NMD.app"
    );
    let binary = new.join("Contents/MacOS/nmd-desktop");
    let receipt: Value = serde_json::from_str(&git(&["config", "nmd.desktopReceipt"])).unwrap();
    assert_eq!(receipt["paths"]["binary"], json!(binary));
    assert_eq!(binary.metadata().unwrap().mode() & 0o777, 0o755);
    let plist = Command::new("/usr/bin/plutil")
        .args(["-extract", "ProgramArguments.0", "raw", "-o", "-"])
        .arg(&agent)
        .output()
        .unwrap();
    assert!(plist.status.success(), "{plist:?}");
    assert_eq!(
        String::from_utf8(plist.stdout).unwrap().trim(),
        binary.to_str().unwrap()
    );
    let mut forged = receipt.clone();
    forged["paths"]["autostart"] = json!(home.join("elsewhere.plist"));
    git(&["config", "nmd.desktopReceipt", &forged.to_string()]);
    run(&["uninstall"], false, "desktop_invalid_receipt");
    assert!(binary.exists() && agent.exists());
    git(&["config", "nmd.desktopReceipt", &receipt.to_string()]);
    let icon = new.join("Contents/Resources/AppIcon.icns");
    fs::write(&icon, "altered").unwrap();
    for action in ["install", "uninstall"] {
        run(&[action], false, "desktop_file_not_owned");
        assert!(binary.exists() && agent.exists());
    }
    fs::write(&icon, "fixture").unwrap();
    fs::remove_file(dir.join("tauri.conf.json")).unwrap();
    run(&["autostart", "off"], true, "已关闭");
    assert!(!agent.exists());
    run(&["autostart", "on"], true, "已开启");
    run(&["uninstall"], true, "已卸载");
    assert!(!new.exists() && !agent.exists());
    run(&["uninstall"], true, "已卸载");
    fs::create_dir(&new).unwrap();
    run(&["uninstall"], false, "desktop_file_not_owned");
    assert!(new.exists());
}
