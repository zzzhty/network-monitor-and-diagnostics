//! launchd plist text for the installed daemon binary.
//!
//! The program is `/Library/Application Support/nmd/nmd`, a root-owned
//! regular file. A checkout `target/debug` or `target/release` path is
//! refused. The bytes match `scripts/nmd_daemon.py` `_plist`.

#![cfg_attr(not(test), allow(dead_code))]

use std::path::{Component, Path};

pub const LABEL: &str = "io.github.zzzhty.nmd-daemon";
pub const STAGED_RECOVERY: &str = "/Library/Application Support/nmd/nmd-recovery";
pub const INSTALLED_DAEMON: &str = "/Library/Application Support/nmd/nmd";

/// Bound by the installed supervisor. That module is Unix-only, so Windows
/// clippy does not see a use of this path.
#[cfg(unix)]
pub const SOCKET_PATH: &str = "/var/run/nmd-daemon.sock";

pub fn installed_daemon_path() -> &'static Path {
    Path::new(INSTALLED_DAEMON)
}

pub fn is_installed_daemon_path(path: &Path) -> bool {
    path == installed_daemon_path()
}

/// True when a path walks through `target/debug` or `target/release`.
pub fn is_checkout_build(path: &Path) -> bool {
    let parts: Vec<&std::ffi::OsStr> = path
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    parts
        .windows(2)
        .any(|pair| pair[0] == "target" && (pair[1] == "debug" || pair[1] == "release"))
}

pub fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn plist_document(label: &str, program_arguments: &[String]) -> String {
    let mut items = String::new();
    for item in program_arguments {
        items.push_str("\t\t<string>");
        items.push_str(&xml_escape(item));
        items.push_str("</string>\n");
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         \t<key>Label</key><string>{}</string>\n\
         \t<key>ProgramArguments</key>\n\t<array>\n{}\
         \t</array>\n\
         \t<key>RunAtLoad</key><true/>\n\
         \t<key>KeepAlive</key><true/>\n\
         \t<key>ThrottleInterval</key><integer>10</integer>\n\
         </dict>\n</plist>\n",
        xml_escape(label),
        items
    )
}

fn require_launch_target(binary: &Path) -> Result<(), &'static str> {
    if is_checkout_build(binary) {
        return Err("checkout_binary_refused");
    }
    if !is_installed_daemon_path(binary) {
        return Err("installed_binary_untrusted");
    }
    Ok(())
}

fn require_home(home: &Path) -> Result<(), &'static str> {
    if !super::mac_absolute(home) || is_checkout_build(home) {
        return Err(if is_checkout_build(home) {
            "checkout_binary_refused"
        } else {
            "installed_binary_untrusted"
        });
    }
    Ok(())
}

fn require_absolute(path: &Path) -> Result<(), &'static str> {
    if super::mac_absolute(path) && !is_checkout_build(path) {
        Ok(())
    } else if is_checkout_build(path) {
        Err("checkout_binary_refused")
    } else {
        Err("installed_binary_untrusted")
    }
}

pub fn root_program_arguments(
    binary: &Path,
    config_path: &Path,
    state_dir: &Path,
    home: &Path,
) -> Result<Vec<String>, &'static str> {
    require_launch_target(binary)?;
    require_absolute(config_path)?;
    require_absolute(state_dir)?;
    require_home(home)?;
    Ok(vec![
        binary.display().to_string(),
        "macos".into(),
        "daemon".into(),
        "supervise".into(),
        "--config".into(),
        config_path.display().to_string(),
        "--state-dir".into(),
        state_dir.display().to_string(),
        "--home".into(),
        home.display().to_string(),
    ])
}

pub fn user_program_arguments(
    binary: &Path,
    config_path: &Path,
    home: &Path,
) -> Result<Vec<String>, &'static str> {
    require_launch_target(binary)?;
    require_absolute(config_path)?;
    require_home(home)?;
    Ok(vec![
        binary.display().to_string(),
        "macos".into(),
        "daemon".into(),
        "run-user".into(),
        "--config".into(),
        config_path.display().to_string(),
        "--home".into(),
        home.display().to_string(),
    ])
}

pub fn root_plist_text(
    binary: &Path,
    config_path: &Path,
    state_dir: &Path,
    home: &Path,
) -> Result<String, &'static str> {
    let args = root_program_arguments(binary, config_path, state_dir, home)?;
    Ok(plist_document(LABEL, &args))
}

pub fn user_plist_text(
    binary: &Path,
    config_path: &Path,
    home: &Path,
) -> Result<String, &'static str> {
    let args = user_program_arguments(binary, config_path, home)?;
    Ok(plist_document(LABEL, &args))
}

/// Metadata the installed binary must have before this process runs it.
#[derive(Clone, Copy, Debug)]
pub struct BinaryMeta {
    pub uid: u32,
    pub mode: u32,
    pub symlink: bool,
    pub regular: bool,
    pub nlink: u64,
}

/// One ancestor of the installed binary. The parent is first.
#[derive(Clone, Copy, Debug)]
pub struct DirMeta {
    pub uid: u32,
    pub mode: u32,
    pub symlink: bool,
    pub directory: bool,
}

pub fn ancestors_trusted(ancestors: &[DirMeta]) -> Result<(), &'static str> {
    if ancestors.is_empty() {
        return Err("installed_binary_untrusted");
    }
    for dir in ancestors {
        if dir.symlink || !dir.directory || dir.uid != 0 || dir.mode & 0o022 != 0 {
            return Err("installed_binary_untrusted");
        }
    }
    Ok(())
}

pub fn launch_verdict(
    path: &Path,
    meta: &BinaryMeta,
    ancestors: &[DirMeta],
) -> Result<(), &'static str> {
    if path != Path::new(STAGED_RECOVERY) {
        require_launch_target(path)?;
    }
    if meta.symlink || !meta.regular || meta.nlink != 1 || meta.uid != 0 || meta.mode & 0o022 != 0 {
        return Err("installed_binary_untrusted");
    }
    ancestors_trusted(ancestors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn golden_root() -> String {
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         \t<key>Label</key><string>io.github.zzzhty.nmd-daemon</string>\n\
         \t<key>ProgramArguments</key>\n\t<array>\n\
         \t\t<string>/Library/Application Support/nmd/nmd</string>\n\
         \t\t<string>macos</string>\n\
         \t\t<string>daemon</string>\n\
         \t\t<string>supervise</string>\n\
         \t\t<string>--config</string>\n\
         \t\t<string>/etc/nmd/daemon.json</string>\n\
         \t\t<string>--state-dir</string>\n\
         \t\t<string>/var/lib/nmd-monitor</string>\n\
         \t\t<string>--home</string>\n\
         \t\t<string>/opt/nmd</string>\n\
         \t</array>\n\
         \t<key>RunAtLoad</key><true/>\n\
         \t<key>KeepAlive</key><true/>\n\
         \t<key>ThrottleInterval</key><integer>10</integer>\n\
         </dict>\n</plist>\n"
            .to_string()
    }

    #[test]
    fn root_plist_names_the_installed_binary_and_matches_the_reviewed_text() {
        let text = root_plist_text(
            installed_daemon_path(),
            Path::new("/etc/nmd/daemon.json"),
            Path::new("/var/lib/nmd-monitor"),
            Path::new("/opt/nmd"),
        )
        .unwrap();
        assert_eq!(text, golden_root());
        assert!(text.contains("\t\t<string>/Library/Application Support/nmd/nmd</string>\n"));
        assert!(text.contains("\t\t<string>macos</string>\n"));
        assert!(text.contains("\t\t<string>daemon</string>\n"));
        assert!(text.contains("\t\t<string>supervise</string>\n"));
        assert!(!text.contains("target/debug"));
        assert!(!text.contains("target/release"));
        assert!(!text.contains("nmd_daemon.py"));
        let args = root_program_arguments(
            installed_daemon_path(),
            Path::new("/etc/nmd/daemon.json"),
            Path::new("/var/lib/nmd-monitor"),
            Path::new("/opt/nmd"),
        )
        .unwrap();
        assert_eq!(args[0], INSTALLED_DAEMON);
    }

    #[test]
    fn checkout_build_products_are_refused() {
        for path in [
            "/tmp/repo/apps/nmd/target/release/nmd",
            "/tmp/repo/apps/nmd/target/debug/nmd",
            "/tmp/repo/apps/nmd/target/release/nmd.exe",
        ] {
            let err = root_plist_text(
                Path::new(path),
                Path::new("/etc/nmd/daemon.json"),
                Path::new("/var/lib/nmd-monitor"),
                Path::new("/opt/nmd"),
            )
            .unwrap_err();
            assert_eq!(err, "checkout_binary_refused", "{path}");
            assert!(is_checkout_build(Path::new(path)));
        }
        assert_eq!(
            root_plist_text(
                Path::new("/usr/local/bin/nmd"),
                Path::new("/etc/nmd/daemon.json"),
                Path::new("/var/lib/nmd-monitor"),
                Path::new("/opt/nmd"),
            )
            .unwrap_err(),
            "installed_binary_untrusted"
        );
        assert_eq!(
            root_plist_text(
                installed_daemon_path(),
                Path::new("/etc/nmd/daemon.json"),
                Path::new("/var/lib/nmd-monitor"),
                Path::new("/tmp/repo/apps/nmd/target/release"),
            )
            .unwrap_err(),
            "checkout_binary_refused"
        );
    }

    #[test]
    fn user_plist_uses_the_same_installed_binary() {
        let args = user_program_arguments(
            installed_daemon_path(),
            Path::new("/etc/nmd/daemon.json"),
            Path::new("/opt/nmd"),
        )
        .unwrap();
        assert_eq!(
            args,
            vec![
                INSTALLED_DAEMON.to_string(),
                "macos".into(),
                "daemon".into(),
                "run-user".into(),
                "--config".into(),
                "/etc/nmd/daemon.json".into(),
                "--home".into(),
                "/opt/nmd".into(),
            ]
        );
        let text = user_plist_text(
            installed_daemon_path(),
            Path::new("/etc/nmd/daemon.json"),
            Path::new("/opt/nmd"),
        )
        .unwrap();
        assert!(text.contains("\t\t<string>/Library/Application Support/nmd/nmd</string>\n"));
        assert!(text.contains("\t\t<string>run-user</string>\n"));
        assert!(!text.contains("target/debug"));
        assert!(!text.contains("target/release"));
    }

    fn trusted_chain() -> Vec<DirMeta> {
        vec![
            DirMeta {
                uid: 0,
                mode: 0o755,
                symlink: false,
                directory: true,
            },
            DirMeta {
                uid: 0,
                mode: 0o755,
                symlink: false,
                directory: true,
            },
        ]
    }

    #[test]
    fn launch_verdict_requires_a_root_owned_unwritable_regular_file() {
        let ok = BinaryMeta {
            uid: 0,
            mode: 0o755,
            symlink: false,
            regular: true,
            nlink: 1,
        };
        let chain = trusted_chain();
        assert!(launch_verdict(installed_daemon_path(), &ok, &chain).is_ok());
        let mut group = ok;
        group.mode = 0o775;
        assert_eq!(
            launch_verdict(installed_daemon_path(), &group, &chain).unwrap_err(),
            "installed_binary_untrusted"
        );
        let mut user = ok;
        user.uid = 501;
        assert!(launch_verdict(installed_daemon_path(), &user, &chain).is_err());
        let mut link = ok;
        link.symlink = true;
        link.regular = false;
        assert!(launch_verdict(installed_daemon_path(), &link, &chain).is_err());
        assert_eq!(
            launch_verdict(
                Path::new("/tmp/repo/apps/nmd/target/debug/nmd"),
                &ok,
                &chain
            )
            .unwrap_err(),
            "checkout_binary_refused"
        );
    }

    #[test]
    fn launch_refuses_a_user_owned_group_writable_or_symlink_parent() {
        let file = BinaryMeta {
            uid: 0,
            mode: 0o755,
            symlink: false,
            regular: true,
            nlink: 1,
        };
        let mut user_owned = trusted_chain();
        user_owned[0].uid = 501;
        assert_eq!(
            launch_verdict(installed_daemon_path(), &file, &user_owned).unwrap_err(),
            "installed_binary_untrusted"
        );
        let mut group_writable = trusted_chain();
        group_writable[0].mode = 0o775;
        assert_eq!(
            launch_verdict(installed_daemon_path(), &file, &group_writable).unwrap_err(),
            "installed_binary_untrusted"
        );
        let mut parent_link = trusted_chain();
        parent_link[0].symlink = true;
        parent_link[0].directory = false;
        assert_eq!(
            launch_verdict(installed_daemon_path(), &file, &parent_link).unwrap_err(),
            "installed_binary_untrusted"
        );
        let mut ancestor = trusted_chain();
        ancestor[1].mode = 0o775;
        assert_eq!(
            launch_verdict(installed_daemon_path(), &file, &ancestor).unwrap_err(),
            "installed_binary_untrusted"
        );
        assert!(launch_verdict(installed_daemon_path(), &file, &[]).is_err());
    }
}
