//! Interpreter lookup for the remaining Windows bridge.
use std::ffi::OsStr;
use std::path::Path;

pub(super) fn windows_interpreter_on_path(
    name: &str,
    path: Option<&OsStr>,
) -> Option<std::path::PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return None;
    }
    let path = path?;
    for dir in std::env::split_paths(path) {
        let dir = if dir.as_os_str().is_empty() {
            std::path::PathBuf::from(".")
        } else {
            dir
        };
        for candidate in interpreter_candidates(&dir, name) {
            if is_runnable(&candidate)
                && crate::dispatch::blocked_python_reason(candidate.as_os_str()).is_none()
            {
                return absolute_program(candidate);
            }
        }
    }
    None
}

fn interpreter_candidates(dir: &Path, name: &str) -> Vec<std::path::PathBuf> {
    #[cfg(windows)]
    {
        let mut found = vec![dir.join(name)];
        if !name.contains('.') {
            let exts =
                std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
            for ext in exts.split(';').filter(|ext| !ext.is_empty()) {
                let ext = if ext.starts_with('.') {
                    ext.to_string()
                } else {
                    format!(".{ext}")
                };
                found.push(dir.join(format!("{name}{ext}")));
            }
        }
        found
    }
    #[cfg(not(windows))]
    {
        vec![dir.join(name)]
    }
}

fn absolute_program(path: std::path::PathBuf) -> Option<std::path::PathBuf> {
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    path.is_absolute().then_some(path)
}

#[cfg(unix)]
fn is_runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_runnable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "nmd-py-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn place(dir: &Path, name: &str, runnable: bool) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, b"#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if runnable { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let _ = runnable;
        path
    }

    #[cfg(unix)]
    #[test]
    fn skip_non_executable_and_stop_at_the_first_runnable_candidate() {
        let root = scratch("order");
        let dirs = ["blocked", "first", "last"].map(|name| root.join(name));
        for (i, dir) in dirs.iter().enumerate() {
            std::fs::create_dir(dir).unwrap();
            place(dir, "python", i != 0);
        }
        let path = std::env::join_paths(&dirs).unwrap();
        assert_eq!(
            super::windows_interpreter_on_path("python", Some(&path)),
            Some(dirs[1].join("python"))
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn interpreter_from_path_skips_blocked_launchers() {
        let blocked = scratch("win-blocked");
        let local_bin = blocked.join(".local").join("bin");
        std::fs::create_dir_all(&local_bin).unwrap();
        let usable = scratch("win-usable");
        let _ = place(&local_bin, "python.exe", true);
        let program = place(&usable, "python.exe", true);
        let path = std::env::join_paths([&local_bin, &usable]).unwrap();
        let found = super::windows_interpreter_on_path("python", Some(path.as_os_str()))
            .expect("unblocked python");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(blocked);
        let _ = std::fs::remove_dir_all(usable);
    }

    #[test]
    fn bridge_skips_a_blocked_launcher_ahead_of_a_usable_interpreter() {
        let blocked = scratch("blocked-launch");
        let local_bin = blocked.join(".local").join("bin");
        let windows_apps = blocked.join("Microsoft").join("WindowsApps");
        std::fs::create_dir_all(&local_bin).unwrap();
        std::fs::create_dir_all(&windows_apps).unwrap();
        let usable = scratch("usable-launch");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python"
        };
        let _ = place(&windows_apps, filename, true);
        let _ = place(&local_bin, filename, true);
        let program = place(&usable, filename, true);
        let path = std::env::join_paths([&windows_apps, &local_bin, &usable]).unwrap();
        let found = super::windows_interpreter_on_path("python", Some(path.as_os_str()))
            .expect("later interpreter");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(blocked);
        let _ = std::fs::remove_dir_all(usable);
    }

    #[test]
    fn bridge_skips_a_uv_venv_scripts_interpreter() {
        let root = scratch("uv-probe");
        let scripts = root.join("Scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(root.join("pyvenv.cfg"), "uv = 1\n").unwrap();
        let usable = scratch("uv-probe-usable");
        let filename = if cfg!(windows) {
            "python.exe"
        } else {
            "python"
        };
        let _ = place(&scripts, filename, true);
        let program = place(&usable, filename, true);
        let path = std::env::join_paths([&scripts, &usable]).unwrap();
        let found = super::windows_interpreter_on_path("python", Some(path.as_os_str()))
            .expect("interpreter after the uv venv");
        assert_eq!(
            found.canonicalize().unwrap(),
            program.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(usable);
    }
}
