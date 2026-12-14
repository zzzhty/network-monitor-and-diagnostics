//! A personal installation consumes the release that is running bootstrap or
//! update. Never execute code from the candidate worktree during validation.
use crate::output::Fail;
use std::fs::{self, File, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

fn failure(reason: impl std::fmt::Display) -> Fail {
    Fail::Message(format!("无法安装 Rust 产物: {reason}"))
}

pub(super) fn validated_build() -> bool {
    option_env!("NMD_VALIDATED_REVISION") == Some(env!("NMD_BUILD_REVISION"))
}

pub(super) fn validate(root: &Path, revision: &str) -> Result<(), Fail> {
    if root.join("apps/nmd/Cargo.toml").is_file()
        && revision == env!("NMD_BUILD_REVISION")
        && validated_build()
    {
        return Ok(());
    }
    Err(failure("请在目标提交的干净检出中运行 ./scripts/build-nmd.sh，再从该检出执行安装或 ./nmd update --home 安装目录。"))
}

// An external copy of the same validated release can recover an installation
// interrupted between moving the executable and advancing the branch.
pub(super) fn can_repair(root: &Path, revision: &str) -> bool {
    validate(root, revision).is_ok()
        && std::env::current_exe().is_ok_and(|exe| !exe.starts_with(root))
}

/// Publish before fast-forward. Keep the old executable until Git succeeds.
pub(super) struct Publication {
    path: PathBuf,
    old: Option<NamedTempFile>,
}

impl Publication {
    pub(super) fn publish(root: &Path) -> Result<Self, Fail> {
        let uid = crate::output::current_euid().ok_or_else(|| failure("未知属主"))?;
        let mut dir = root.to_owned();
        let mut builder = fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o755);
        for part in ["apps", "nmd", "target", "release"] {
            dir.push(part);
            if !dir.try_exists().map_err(failure)? {
                builder.create(&dir).map_err(failure)?;
            }
            let m = dir.symlink_metadata().map_err(failure)?;
            if !m.is_dir() || m.uid() != uid || m.mode() & 0o022 != 0 {
                return Err(failure("构建目录类型、属主或权限不安全"));
            }
        }
        let path = dir.join("nmd");
        let old = match path.symlink_metadata() {
            Ok(m) if m.is_file() && m.uid() == uid && m.nlink() == 1 => {
                let backup = NamedTempFile::new_in(&dir).map_err(failure)?;
                fs::copy(&path, backup.path()).map_err(failure)?;
                Some(backup)
            }
            Ok(_) => return Err(failure("拒绝覆盖不安全的旧入口")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(failure(e)),
        };
        let mut next = NamedTempFile::new_in(dir).map_err(failure)?;
        #[cfg(target_os = "linux")]
        let mut source = File::open("/proc/self/exe").map_err(failure)?;
        #[cfg(target_os = "macos")]
        let mut source = {
            use std::os::unix::fs::OpenOptionsExt;
            let exe = std::env::current_exe().map_err(failure)?;
            let file = File::options()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW)
                .open(exe)
                .map_err(failure)?;
            let meta = file.metadata().map_err(failure)?;
            if !meta.is_file() || meta.mode() & 0o022 != 0 || meta.mode() & 0o111 == 0 {
                return Err(failure("源入口类型或权限不安全"));
            }
            file
        };
        std::io::copy(&mut source, &mut next).map_err(failure)?;
        next.as_file()
            .set_permissions(Permissions::from_mode(if uid == 0 { 0o755 } else { 0o700 }))
            .map_err(failure)?;
        next.as_file().sync_all().map_err(failure)?;
        next.persist(&path).map_err(failure)?;
        Ok(Self { path, old })
    }

    pub(super) fn restore(self) -> Result<(), Fail> {
        if let Some(old) = self.old {
            old.persist(self.path).map_err(failure)?;
        } else {
            fs::remove_file(self.path).map_err(failure)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn publication_rolls_back_existing_or_missing_entry_and_rejects_links() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let path = root.join("apps/nmd/target/release/nmd");
        let change = Publication::publish(root).unwrap();
        assert!(path.is_file());
        assert_eq!(path.metadata().unwrap().mode() & 0o022, 0);
        change.restore().unwrap();
        assert!(!path.exists());
        fs::write(&path, "previous").unwrap();
        fs::set_permissions(&path, Permissions::from_mode(0o700)).unwrap();
        Publication::publish(root).unwrap().restore().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "previous");
        assert_eq!(path.metadata().unwrap().mode() & 0o777, 0o700);
        let outside = root.join("foreign");
        fs::rename(&path, &outside).unwrap();
        symlink(&outside, &path).unwrap();
        assert!(Publication::publish(root).is_err());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "previous");
    }
}
