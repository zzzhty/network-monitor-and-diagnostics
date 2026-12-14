//! Interpreter symlink hops. The walk uses lstat and readlink.
//! `Path::canonicalize` is not used. uv's two-hop layout stays under the
//! limit of 8. An untrusted owner is refused before readlink.

use std::path::{Path, PathBuf};

#[cfg(test)]
pub const INTERPRETER_LINK_HOPS: usize = 8;

const SYSTEM_ALIAS: &[(&str, &str)] = &[
    ("/tmp", "/private/tmp"),
    ("/var", "/private/var"),
    ("/etc", "/private/etc"),
];

const STICKY_TEMPS: &[&str] = &["/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp"];

#[derive(Debug, PartialEq, Eq)]
pub struct TakeoverError {
    pub code: String,
}

impl TakeoverError {
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Symlink,
    Dir,
    File,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStat {
    pub uid: u32,
    pub mode: u32,
    pub kind: FileKind,
    pub dev: u64,
    pub ino: u64,
}

#[derive(Debug)]
pub enum MetaError {
    NotFound,
    Other,
}

pub trait MetaFs {
    fn lstat(&self, path: &Path) -> Result<FileStat, MetaError>;
    fn readlink(&self, path: &Path) -> Result<String, MetaError>;
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct TrustEnv {
    pub euid: u32,
    pub sudo_uid: Option<u32>,
}

pub struct RealFs;

impl MetaFs for RealFs {
    fn lstat(&self, path: &Path) -> Result<FileStat, MetaError> {
        let meta = std::fs::symlink_metadata(path).map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                MetaError::NotFound
            } else {
                MetaError::Other
            }
        })?;
        let file_type = meta.file_type();
        let kind = if file_type.is_symlink() {
            FileKind::Symlink
        } else if file_type.is_dir() {
            FileKind::Dir
        } else if file_type.is_file() {
            FileKind::File
        } else {
            FileKind::Other
        };
        use std::os::unix::fs::MetadataExt;
        Ok(FileStat {
            uid: meta.uid(),
            mode: meta.mode() & 0o7777,
            kind,
            dev: meta.dev(),
            ino: meta.ino(),
        })
    }

    fn readlink(&self, path: &Path) -> Result<String, MetaError> {
        std::fs::read_link(path)
            .map_err(|_| MetaError::Other)
            .and_then(|target| {
                target
                    .into_os_string()
                    .into_string()
                    .map_err(|_| MetaError::Other)
            })
    }
}

#[cfg(test)]
fn owner_allowed(uid: u32, env: &TrustEnv) -> bool {
    uid == 0 || uid == env.euid || env.sudo_uid == Some(uid)
}

fn path_key(path: &Path) -> String {
    if path == Path::new("/") {
        return "/".to_string();
    }
    let text = path.to_string_lossy();
    text.trim_end_matches('/').to_string()
}

fn ancestor_writable_ok(path: &Path, info: &FileStat) -> bool {
    if info.mode & 0o022 == 0 {
        return true;
    }
    let text = path_key(path);
    if !STICKY_TEMPS.contains(&text.as_str()) {
        return false;
    }
    info.uid == 0 && info.mode & 0o1000 != 0
}

fn absolute_lexical(path: &Path) -> Result<PathBuf, TakeoverError> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        return Err(TakeoverError::new("untrusted_exec_path"));
    };
    for component in path.components().skip(1) {
        if matches!(
            component,
            std::path::Component::CurDir | std::path::Component::ParentDir
        ) {
            return Err(TakeoverError::new("unsafe_path_component"));
        }
    }
    Ok(path)
}

fn lexical_join(base: &Path, raw: &str) -> Result<PathBuf, TakeoverError> {
    if raw.starts_with('/') {
        let mut parts = Vec::new();
        for name in Path::new(raw).components() {
            match name {
                std::path::Component::RootDir | std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    if parts.pop().is_none() {
                        return Err(TakeoverError::new("untrusted_exec_path"));
                    }
                }
                std::path::Component::Normal(part) => parts.push(part.to_os_string()),
                std::path::Component::Prefix(_) => {
                    return Err(TakeoverError::new("untrusted_exec_path"));
                }
            }
        }
        let mut out = PathBuf::from("/");
        for part in parts {
            out.push(part);
        }
        return Ok(out);
    }
    let mut current = base.to_path_buf();
    for name in Path::new(raw).components() {
        match name {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if current == Path::new("/") {
                    return Err(TakeoverError::new("untrusted_exec_path"));
                }
                current.pop();
            }
            std::path::Component::Normal(part) => current.push(part),
            _ => return Err(TakeoverError::new("untrusted_exec_path")),
        }
    }
    Ok(current)
}

#[cfg(test)]
fn append_lexical(base: &Path, names: &[&str]) -> Result<PathBuf, TakeoverError> {
    let mut current = base.to_path_buf();
    for name in names {
        if name.is_empty() || *name == "." || *name == ".." {
            return Err(TakeoverError::new("unsafe_path_component"));
        }
        current.push(name);
    }
    Ok(current)
}

fn alias_target<'a>(path: &Path, aliases: &'a [(&'a str, &'a str)]) -> Option<&'a str> {
    let key = path_key(path);
    aliases
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, target)| *target)
}

fn norm_alias(raw: &str) -> String {
    let trimmed = raw.trim_start_matches('/');
    let joined = lexical_join(Path::new("/"), &format!("/{trimmed}"));
    joined
        .map(|path| path_key(&path))
        .unwrap_or_else(|_| String::new())
}

fn trusted_system_alias(
    path: &Path,
    info: &FileStat,
    fs: &dyn MetaFs,
    aliases: &[(&str, &str)],
) -> bool {
    let Some(expected) = alias_target(path, aliases) else {
        return false;
    };
    if info.uid != 0 {
        return false;
    }
    let Ok(raw) = fs.readlink(path) else {
        return false;
    };
    norm_alias(&raw) == expected
}

#[cfg(test)]
fn expand(
    path: &Path,
    fs: &dyn MetaFs,
    env: &TrustEnv,
    aliases: &[(&str, &str)],
) -> Result<(PathBuf, Option<FileStat>), TakeoverError> {
    let path = absolute_lexical(path)?;
    let root_info = fs
        .lstat(Path::new("/"))
        .map_err(|_| TakeoverError::new("path_unusable"))?;
    if root_info.kind != FileKind::Dir {
        return Err(TakeoverError::new("unsafe_path_component"));
    }
    if !ancestor_writable_ok(Path::new("/"), &root_info) {
        return Err(TakeoverError::new("unsafe_path_parent"));
    }
    let parts: Vec<String> = path
        .components()
        .skip(1)
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if parts.is_empty() {
        return Err(TakeoverError::new("untrusted_exec_path"));
    }
    let mut current = PathBuf::from("/");
    for (index, name) in parts.iter().enumerate() {
        if name.is_empty() || name == "." || name == ".." {
            return Err(TakeoverError::new("unsafe_path_component"));
        }
        current.push(name);
        let info = match fs.lstat(&current) {
            Ok(info) => info,
            Err(MetaError::NotFound) => return Err(TakeoverError::new("untrusted_exec_path")),
            Err(MetaError::Other) => return Err(TakeoverError::new("path_unusable")),
        };
        if info.kind == FileKind::Symlink {
            if trusted_system_alias(&current, &info, fs, aliases) {
                continue;
            }
            if alias_target(&current, aliases).is_some() {
                return Err(TakeoverError::new("unsafe_path_symlink"));
            }
            if !owner_allowed(info.uid, env) {
                return Err(TakeoverError::new("untrusted_exec_path"));
            }
            let raw = fs
                .readlink(&current)
                .map_err(|_| TakeoverError::new("untrusted_exec_path"))?;
            let parent = current.parent().unwrap_or(Path::new("/"));
            let target = lexical_join(parent, &raw)?;
            let rest: Vec<&str> = parts[index + 1..].iter().map(String::as_str).collect();
            return Ok((append_lexical(&target, &rest)?, Some(info)));
        }
        let last = index + 1 == parts.len();
        if info.kind == FileKind::Dir {
            if !ancestor_writable_ok(&current, &info) {
                return Err(TakeoverError::new("unsafe_path_parent"));
            }
            if last {
                return Err(TakeoverError::new("untrusted_exec_path"));
            }
            continue;
        }
        if last && info.kind == FileKind::File {
            if info.mode & 0o022 != 0 {
                return Err(TakeoverError::new("unsafe_path_parent"));
            }
            return Ok((path, None));
        }
        return Err(TakeoverError::new("unsafe_path_component"));
    }
    Err(TakeoverError::new("untrusted_exec_path"))
}

pub fn assert_private_ancestors(
    path: &Path,
    fs: &dyn MetaFs,
    aliases: &[(&str, &str)],
) -> Result<PathBuf, TakeoverError> {
    let path = absolute_lexical(path)?;
    let root_info = fs
        .lstat(Path::new("/"))
        .map_err(|_| TakeoverError::new("path_unusable"))?;
    if root_info.kind != FileKind::Dir {
        return Err(TakeoverError::new("unsafe_path_component"));
    }
    if !ancestor_writable_ok(Path::new("/"), &root_info) {
        return Err(TakeoverError::new("unsafe_path_parent"));
    }
    let parts: Vec<String> = path
        .components()
        .skip(1)
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if parts.is_empty() {
        return Err(TakeoverError::new("unsafe_path_component"));
    }
    let mut current = PathBuf::from("/");
    for (index, name) in parts.iter().enumerate() {
        current.push(name);
        let info = match fs.lstat(&current) {
            Ok(info) => info,
            Err(MetaError::NotFound) => return Ok(path),
            Err(MetaError::Other) => return Err(TakeoverError::new("path_unusable")),
        };
        if info.kind == FileKind::Symlink {
            if !trusted_system_alias(&current, &info, fs, aliases) {
                return Err(TakeoverError::new("unsafe_path_symlink"));
            }
            continue;
        }
        let last = index + 1 == parts.len();
        if info.kind == FileKind::Dir {
            if last && info.mode & 0o022 != 0 {
                return Err(TakeoverError::new("unsafe_path_parent"));
            }
            if !last && !ancestor_writable_ok(&current, &info) {
                return Err(TakeoverError::new("unsafe_path_parent"));
            }
            continue;
        }
        if last && info.kind == FileKind::File {
            if info.mode & 0o022 != 0 {
                return Err(TakeoverError::new("unsafe_path_parent"));
            }
            return Ok(path);
        }
        return Err(TakeoverError::new("unsafe_path_component"));
    }
    Ok(path)
}

#[cfg(test)]
fn trusted_regular(
    path: &Path,
    fs: &dyn MetaFs,
    env: &TrustEnv,
    root_only: bool,
    aliases: &[(&str, &str)],
) -> Result<PathBuf, TakeoverError> {
    let path = assert_private_ancestors(path, fs, aliases)?;
    let info = fs
        .lstat(&path)
        .map_err(|_| TakeoverError::new("untrusted_exec_path"))?;
    if info.kind != FileKind::File {
        return Err(TakeoverError::new("untrusted_exec_path"));
    }
    if info.mode & 0o022 != 0 {
        return Err(TakeoverError::new("untrusted_exec_path"));
    }
    if root_only {
        if info.uid != 0 {
            return Err(TakeoverError::new("untrusted_exec_path"));
        }
    } else if !owner_allowed(info.uid, env) {
        return Err(TakeoverError::new("untrusted_exec_path"));
    }
    Ok(path)
}

#[cfg(test)]
pub fn trusted_interpreter(
    start: &Path,
    fs: &dyn MetaFs,
    env: &TrustEnv,
    aliases: &[(&str, &str)],
) -> Result<PathBuf, TakeoverError> {
    if !start.is_absolute() {
        return Err(TakeoverError::new("untrusted_exec_path"));
    }
    let mut path = start.to_path_buf();
    let mut seen = Vec::<(u64, u64)>::new();
    loop {
        let (expanded, info) = expand(&path, fs, env, aliases)?;
        let Some(info) = info else {
            return trusted_regular(&expanded, fs, env, false, aliases);
        };
        let ident = (info.dev, info.ino);
        if seen.contains(&ident) || seen.len() >= INTERPRETER_LINK_HOPS {
            return Err(TakeoverError::new("untrusted_exec_path"));
        }
        seen.push(ident);
        path = expanded;
    }
}

#[cfg(test)]
pub fn reexec_argv(
    interpreter: &Path,
    script: &Path,
    script_argv: &[String],
    fs: &dyn MetaFs,
    env: &TrustEnv,
) -> Result<Vec<String>, TakeoverError> {
    let sudo = trusted_regular(Path::new("/usr/bin/sudo"), fs, env, true, SYSTEM_ALIAS)?;
    let python = trusted_interpreter(interpreter, fs, env, SYSTEM_ALIAS)?;
    let script = trusted_regular(script, fs, env, false, SYSTEM_ALIAS)?;
    let mut argv = vec![
        path_key(&sudo),
        "--".to_string(),
        path_key(&python),
        path_key(&script),
    ];
    argv.extend(script_argv.iter().cloned());
    if argv
        .iter()
        .any(|item| crate::macos::plist::is_checkout_build(Path::new(item)))
    {
        return Err(TakeoverError::new("checkout_binary_refused"));
    }
    Ok(argv)
}

pub fn default_aliases() -> &'static [(&'static str, &'static str)] {
    SYSTEM_ALIAS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    struct Node {
        stat: FileStat,
        link: Option<String>,
    }

    struct MemFs {
        nodes: HashMap<String, Node>,
        reads: RefCell<Vec<String>>,
    }

    impl MemFs {
        fn new() -> Self {
            let mut fs = Self {
                nodes: HashMap::new(),
                reads: RefCell::new(Vec::new()),
            };
            fs.dir("/", 0, 0o755);
            fs
        }

        fn dir(&mut self, path: &str, uid: u32, mode: u32) {
            self.nodes.insert(
                path.to_string(),
                Node {
                    stat: FileStat {
                        uid,
                        mode,
                        kind: FileKind::Dir,
                        dev: 1,
                        ino: self.nodes.len() as u64 + 1,
                    },
                    link: None,
                },
            );
        }

        fn file(&mut self, path: &str, uid: u32, mode: u32) {
            self.nodes.insert(
                path.to_string(),
                Node {
                    stat: FileStat {
                        uid,
                        mode,
                        kind: FileKind::File,
                        dev: 1,
                        ino: self.nodes.len() as u64 + 1,
                    },
                    link: None,
                },
            );
        }

        fn link(&mut self, path: &str, target: &str, uid: u32) {
            self.nodes.insert(
                path.to_string(),
                Node {
                    stat: FileStat {
                        uid,
                        mode: 0o777,
                        kind: FileKind::Symlink,
                        dev: 1,
                        ino: self.nodes.len() as u64 + 1,
                    },
                    link: Some(target.to_string()),
                },
            );
        }
    }

    impl MemFs {
        fn resolve_intermediates(&self, path: &Path, hops: usize) -> Result<PathBuf, MetaError> {
            if hops > INTERPRETER_LINK_HOPS {
                return Err(MetaError::Other);
            }
            let key = path_key(path);
            if self.nodes.contains_key(&key) {
                return Ok(PathBuf::from(key));
            }
            let parts: Vec<String> = path
                .components()
                .skip(1)
                .filter_map(|component| match component {
                    std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            let mut current = PathBuf::from("/");
            for (index, name) in parts.iter().enumerate() {
                current.push(name);
                let last = index + 1 == parts.len();
                if let Some(node) = self.nodes.get(&path_key(&current)) {
                    if node.stat.kind == FileKind::Symlink && !last {
                        let target = node.link.clone().ok_or(MetaError::Other)?;
                        let parent = current.parent().unwrap_or(Path::new("/"));
                        let joined = lexical_join(parent, &target).map_err(|_| MetaError::Other)?;
                        let mut next = joined;
                        for item in &parts[index + 1..] {
                            next.push(item);
                        }
                        return self.resolve_intermediates(&next, hops + 1);
                    }
                }
            }
            Ok(current)
        }
    }

    impl MetaFs for MemFs {
        fn lstat(&self, path: &Path) -> Result<FileStat, MetaError> {
            let key = path_key(path);
            if let Some(node) = self.nodes.get(&key) {
                return Ok(node.stat.clone());
            }
            let resolved = self.resolve_intermediates(path, 0)?;
            self.nodes
                .get(&path_key(&resolved))
                .map(|node| node.stat.clone())
                .ok_or(MetaError::NotFound)
        }

        fn readlink(&self, path: &Path) -> Result<String, MetaError> {
            let key = path_key(path);
            self.reads.borrow_mut().push(key.clone());
            self.nodes
                .get(&key)
                .and_then(|node| node.link.clone())
                .ok_or(MetaError::Other)
        }
    }

    fn env(euid: u32) -> TrustEnv {
        TrustEnv {
            euid,
            sudo_uid: None,
        }
    }

    #[test]
    fn uv_layout_is_two_hops_and_lands_on_the_real_file() {
        let mut fs = MemFs::new();
        let uid = 501;
        for dir in [
            "/home",
            "/home/user",
            "/home/user/.local",
            "/home/user/.local/bin",
            "/home/user/share",
            "/home/user/share/uv",
            "/home/user/share/uv/python",
            "/home/user/share/uv/python/cpython-3.13.15-macos-aarch64-none",
            "/home/user/share/uv/python/cpython-3.13.15-macos-aarch64-none/bin",
        ] {
            fs.dir(dir, uid, 0o755);
        }
        fs.file(
            "/home/user/share/uv/python/cpython-3.13.15-macos-aarch64-none/bin/python3.13",
            uid,
            0o755,
        );
        fs.link(
            "/home/user/share/uv/python/cpython-3.13-macos-aarch64-none",
            "cpython-3.13.15-macos-aarch64-none",
            uid,
        );
        fs.link(
            "/home/user/.local/bin/python3",
            "../../share/uv/python/cpython-3.13-macos-aarch64-none/bin/python3.13",
            uid,
        );
        let resolved = trusted_interpreter(
            Path::new("/home/user/.local/bin/python3"),
            &fs,
            &env(uid),
            SYSTEM_ALIAS,
        )
        .unwrap();
        assert_eq!(
            path_key(&resolved),
            "/home/user/share/uv/python/cpython-3.13.15-macos-aarch64-none/bin/python3.13"
        );
        assert!(path_key(&resolved).contains("cpython-3.13.15"));
        assert_eq!(fs.reads.borrow().len(), 2);
    }

    #[test]
    fn eight_hops_resolve_and_the_ninth_is_refused() {
        let uid = 501;
        let mut fs = MemFs::new();
        fs.dir("/hops", uid, 0o755);
        fs.file("/hops/real", uid, 0o755);
        let mut current = "/hops/real".to_string();
        for index in 0..INTERPRETER_LINK_HOPS {
            let link = format!("/hops/hop{index}");
            fs.link(&link, &current, uid);
            current = link;
        }
        let resolved =
            trusted_interpreter(Path::new(&current), &fs, &env(uid), SYSTEM_ALIAS).unwrap();
        assert_eq!(path_key(&resolved), "/hops/real");

        let mut fs = MemFs::new();
        fs.dir("/hops", uid, 0o755);
        fs.file("/hops/real", uid, 0o755);
        let mut current = "/hops/real".to_string();
        for index in 0..=INTERPRETER_LINK_HOPS {
            let link = format!("/hops/hop{index}");
            fs.link(&link, &current, uid);
            current = link;
        }
        let err =
            trusted_interpreter(Path::new(&current), &fs, &env(uid), SYSTEM_ALIAS).unwrap_err();
        assert_eq!(err.code, "untrusted_exec_path");
    }

    #[test]
    fn untrusted_symlink_owner_is_not_followed() {
        let mut fs = MemFs::new();
        fs.dir("/opt", 501, 0o755);
        fs.file("/opt/python", 501, 0o755);
        fs.link("/opt/shim", "/opt/python", 999);
        let err =
            trusted_interpreter(Path::new("/opt/shim"), &fs, &env(501), SYSTEM_ALIAS).unwrap_err();
        assert_eq!(err.code, "untrusted_exec_path");
        assert!(fs.reads.borrow().is_empty());
    }

    #[test]
    fn a_cycle_is_refused() {
        let mut fs = MemFs::new();
        fs.dir("/cycle", 501, 0o755);
        fs.link("/cycle/left", "/cycle/right", 501);
        fs.link("/cycle/right", "/cycle/left", 501);
        let err = trusted_interpreter(Path::new("/cycle/left"), &fs, &env(501), SYSTEM_ALIAS)
            .unwrap_err();
        assert_eq!(err.code, "untrusted_exec_path");
    }

    #[test]
    fn reexec_argv_uses_the_resolved_interpreter() {
        let uid = 501;
        let mut fs = MemFs::new();
        fs.dir("/usr", 0, 0o755);
        fs.dir("/usr/bin", 0, 0o755);
        fs.file("/usr/bin/sudo", 0, 0o755);
        fs.dir("/opt", uid, 0o755);
        fs.file("/opt/python", uid, 0o755);
        fs.dir("/work", uid, 0o755);
        fs.dir("/work/scripts", uid, 0o755);
        fs.file("/work/scripts/macos_takeover.py", uid, 0o644);
        fs.link("/opt/python3", "/opt/python", uid);
        let argv = reexec_argv(
            Path::new("/opt/python3"),
            Path::new("/work/scripts/macos_takeover.py"),
            &[
                "rollback".into(),
                "--state-dir".into(),
                "/work/state".into(),
            ],
            &fs,
            &env(uid),
        )
        .unwrap();
        assert_eq!(
            argv,
            vec![
                "/usr/bin/sudo".to_string(),
                "--".into(),
                "/opt/python".into(),
                "/work/scripts/macos_takeover.py".into(),
                "rollback".into(),
                "--state-dir".into(),
                "/work/state".into(),
            ]
        );
        assert!(argv.iter().all(|item| !item.contains("target/debug")));
        assert!(argv.iter().all(|item| !item.contains("target/release")));
    }

    #[test]
    fn directory_symlink_outside_the_system_alias_is_refused() {
        let mut fs = MemFs::new();
        fs.dir("/private", 501, 0o755);
        fs.dir("/private/state", 501, 0o755);
        fs.link("/state", "/private/state", 501);
        let err = assert_private_ancestors(Path::new("/state"), &fs, SYSTEM_ALIAS).unwrap_err();
        assert_eq!(err.code, "unsafe_path_symlink");
    }

    #[test]
    fn root_owned_system_alias_stays_in_the_path() {
        let mut fs = MemFs::new();
        fs.dir("/private", 0, 0o755);
        fs.dir("/private/tmp", 0, 0o755);
        fs.file("/private/tmp/python3.13", 0, 0o755);
        fs.link("/tmp", "/private/tmp", 0);
        let resolved =
            trusted_interpreter(Path::new("/tmp/python3.13"), &fs, &env(0), SYSTEM_ALIAS).unwrap();
        assert_eq!(path_key(&resolved), "/tmp/python3.13");
        fs.link("/tmp", "/elsewhere", 0);
        let err = trusted_interpreter(Path::new("/tmp/python3.13"), &fs, &env(0), SYSTEM_ALIAS)
            .unwrap_err();
        assert_eq!(err.code, "unsafe_path_symlink");
    }

    #[test]
    fn a_relative_interpreter_name_is_refused_before_the_walk() {
        let fs = MemFs::new();
        let err =
            trusted_interpreter(Path::new("python3"), &fs, &env(501), SYSTEM_ALIAS).unwrap_err();
        assert_eq!(err.code, "untrusted_exec_path");
    }

    #[test]
    fn a_group_writable_interpreter_file_is_refused() {
        let mut fs = MemFs::new();
        fs.dir("/opt", 501, 0o755);
        fs.file("/opt/python", 501, 0o666);
        let err = trusted_interpreter(Path::new("/opt/python"), &fs, &env(501), SYSTEM_ALIAS)
            .unwrap_err();
        assert_eq!(err.code, "unsafe_path_parent");
    }
}
