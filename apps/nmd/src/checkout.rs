//! Locate the source checkout that contains this binary.
//!
//! The binary lives at `apps/nmd/target/<profile>/nmd`. The nearest ancestor
//! with the launcher and CLI manifest owns native commands. The manager
//! marker remains supported only on platforms with unfinished migration.

use std::path::{Path, PathBuf};

pub fn find_checkout(start: &Path) -> Option<PathBuf> {
    let mut dir = if start.is_dir() {
        start.to_path_buf()
    } else {
        start.parent()?.to_path_buf()
    };
    loop {
        if is_checkout(&dir) {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn is_checkout(dir: &Path) -> bool {
    dir.join("nmd").is_file()
        && (dir.join("apps/nmd/Cargo.toml").is_file()
            || (!cfg!(target_os = "linux") && dir.join("scripts/manager.py").is_file()))
}

pub fn canonical(path: &Path) -> PathBuf {
    match path.canonicalize() {
        Ok(path) => strip_verbatim(&path),
        Err(_) => path.to_path_buf(),
    }
}

fn strip_verbatim(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::find_checkout;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "nmd-checkout-{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn touch(path: &std::path::Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, b"synthetic\n").unwrap();
    }

    #[test]
    fn nearest_ancestor_with_native_manifest_and_entry_wins() {
        let temp = Temp::new();
        let root = &temp.0;
        touch(&root.join("nmd"));
        touch(&root.join("apps/nmd/Cargo.toml"));
        let binary = root.join("apps/nmd/target/debug/nmd");
        touch(&binary);
        assert_eq!(find_checkout(&binary), Some(root.clone()));

        let nested = root.join("apps/nmd");
        touch(&nested.join("nmd"));
        touch(&nested.join("apps/nmd/Cargo.toml"));
        assert_eq!(find_checkout(&binary), Some(nested));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn manager_only_marker_is_no_longer_a_linux_checkout() {
        let temp = Temp::new();
        touch(&temp.0.join("nmd"));
        touch(&temp.0.join("scripts/manager.py"));
        let binary = temp.0.join("apps/nmd/target/debug/nmd");
        touch(&binary);
        assert_eq!(find_checkout(&binary), None);
    }

    #[test]
    fn launcher_alone_is_not_a_checkout_but_a_native_tree_needs_no_manager() {
        let temp = Temp::new();
        touch(&temp.0.join("nmd"));
        let binary = temp.0.join("apps/nmd/target/debug/nmd");
        touch(&binary);
        assert_eq!(find_checkout(&binary), None);
        touch(&temp.0.join("apps/nmd/Cargo.toml"));
        assert_eq!(find_checkout(&binary), Some(temp.0.clone()));
    }
}
