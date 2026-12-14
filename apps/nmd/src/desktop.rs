//! Shared v1 desktop receipt, atomic file replacement and release build.
use crate::{
    lifecycle::{setting_get, setting_set},
    output::Fail,
    scope_install::plain_path,
    sha256::sha256,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) const BAD: &str = "desktop_invalid_receipt:安装归属记录无效;未修改文件";
pub(crate) const BIN: &str = "nmd-desktop";
pub(crate) fn fail(reason: &str) -> Fail {
    Fail::Message(reason.to_owned())
}
pub(crate) fn io_error(e: io::Error) -> Fail {
    fail(&format!("desktop_io_error: {e}"))
}

pub(crate) struct Receipt<'a> {
    pub(crate) root: &'a Path,
    pub(crate) data: Value,
    pub(crate) recorded: bool,
}

pub(crate) fn fingerprint(bytes: &[u8]) -> Value {
    use std::fmt::Write;
    let mut digest = String::with_capacity(64);
    for byte in sha256(bytes) {
        write!(&mut digest, "{byte:02x}").unwrap();
    }
    json!({"size":bytes.len(),"sha256":digest})
}

impl<'a> Receipt<'a> {
    pub(crate) fn load(
        root: &'a Path,
        keys: &[&str],
        defaults: impl FnOnce() -> Result<Value, Fail>,
    ) -> Result<Self, Fail> {
        let raw = setting_get(root, "desktopReceipt")?;
        let recorded = !raw.is_empty();
        let data = if recorded {
            serde_json::from_str(&raw).map_err(|_| fail(BAD))?
        } else {
            json!({"version":1,"root":root,"files":{},"paths":defaults()?})
        };
        Self::validate(root, keys, data, recorded)
    }
    pub(crate) fn validate(
        root: &'a Path,
        keys: &[&str],
        data: Value,
        recorded: bool,
    ) -> Result<Self, Fail> {
        let paths = data["paths"].as_object().ok_or_else(|| fail(BAD))?;
        let files = data["files"].as_object().ok_or_else(|| fail(BAD))?;
        if data["version"] != 1
            || data["root"] != json!(root)
            || paths.len() != keys.len()
            || keys.iter().any(|k| {
                !data["paths"][k].as_str().is_some_and(|p| {
                    Path::new(p).is_absolute()
                        && !p.chars().any(|c| c.is_ascii_control())
                        && !p.split('/').any(|s| s == "..")
                })
            })
            || files.iter().any(|(k, v)| {
                !keys.contains(&k.as_str())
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
    pub(crate) fn path(&self, key: &str) -> &Path {
        Path::new(self.data["paths"][key].as_str().expect("validated path"))
    }
    pub(crate) fn save(&self) -> Result<(), Fail> {
        setting_set(self.root, "desktopReceipt", &self.data.to_string())
    }
    pub(crate) fn check(&self, key: &str) -> Result<(), Fail> {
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
    pub(crate) fn remove(&mut self, key: &str) -> Result<(), Fail> {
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
    pub(crate) fn write(&mut self, key: &str, bytes: &[u8], mode: u32) -> Result<(), Fail> {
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
}

pub(crate) fn build(dir: &Path) -> Result<PathBuf, Fail> {
    if !dir.join("Cargo.toml").is_file() {
        return Err(fail(
            "desktop_crate_missing:管理安装缺少桌面壳源码;请先 nmd update 后重试",
        ));
    }
    println!("正在构建桌面壳(cargo build --release --locked,首次可能需要数分钟)...");
    match Command::new("cargo")
        .args(["build", "--release", "--locked"])
        .current_dir(dir)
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
    Ok(built)
}
