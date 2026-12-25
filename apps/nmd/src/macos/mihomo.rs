//! Root-only native Mihomo staging. Keep the same private directory and exact
//! argv for validation, launch and the independent owner's rollback check.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::jsonutil::{dumps, object_get, upsert, Json};

use super::allow::mutating_allowlisted;
use super::rollback::{owned_regular, Host};
use super::trust::{assert_private_ancestors, default_aliases, RealFs};

const ASSETS: &[&str] = &["Country.mmdb", "geosite.dat"];
const ASSET_LIMIT: u64 = 128 * 1024 * 1024;
static NONCE: AtomicU64 = AtomicU64::new(0);

pub(super) struct Staged {
    executable: String,
    work: PathBuf,
    config: PathBuf,
}

pub(super) fn trusted_root_executable(path: &Path) -> bool {
    if !path.is_absolute() || assert_private_ancestors(path, &RealFs, default_aliases()).is_err() {
        return false;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    meta.is_file()
        && meta.uid() == 0
        && meta.nlink() == 1
        && meta.mode() & 0o022 == 0
        && meta.mode() & 0o111 != 0
        && path.ancestors().skip(1).all(|parent| {
            fs::symlink_metadata(parent)
                .is_ok_and(|meta| meta.is_dir() && meta.uid() == 0 && meta.mode() & 0o022 == 0)
        })
}

fn private_dir(path: &Path) -> Result<(), &'static str> {
    assert_private_ancestors(path, &RealFs, default_aliases())
        .map_err(|_| "mihomo_work_untrusted")?;
    let info = fs::symlink_metadata(path).map_err(|_| "mihomo_work_untrusted")?;
    if !info.is_dir() || info.uid() != unsafe { libc::geteuid() } || info.mode() & 0o077 != 0 {
        return Err("mihomo_work_untrusted");
    }
    Ok(())
}

pub(super) fn write_private(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path.parent().ok_or(ErrorKind::InvalidInput)?;
    let name = parent.join(format!(
        ".nmd-stage-{}-{}",
        std::process::id(),
        NONCE.fetch_add(1, Ordering::Relaxed)
    ));
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&name)?;
    let result = (|| {
        write(&mut output)?;
        output.sync_all()?;
        fs::rename(&name, path)?;
        File::open(parent)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(name);
    }
    result
}

use std::io::ErrorKind;

fn copy_asset(src: &Path, dst: &Path) -> Result<(), &'static str> {
    let input = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(src)
        .map_err(|_| "mihomo_geodata_missing")?;
    let meta = input.metadata().map_err(|_| "mihomo_geodata_untrusted")?;
    if !owned_regular(&meta) || meta.len() == 0 || meta.len() > ASSET_LIMIT {
        return Err("mihomo_geodata_untrusted");
    }
    write_private(dst, |output| {
        let seen = io::copy(&mut input.take(ASSET_LIMIT + 1), output)?;
        if seen != meta.len() {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(())
    })
    .map_err(|_| "mihomo_geodata_stage_failed")
}

pub(super) fn selected_executable(doc: &Json) -> Result<PathBuf, &'static str> {
    let override_path = object_get(doc, "takeover").and_then(|cfg| object_get(cfg, "mihomo_path"));
    let path = match override_path {
        Some(Json::String(path)) => PathBuf::from(path),
        _ => PathBuf::from(super::plist::INSTALLED_DAEMON).with_file_name("mihomo"),
    };
    if path.file_name().and_then(|name| name.to_str()) != Some("mihomo")
        || !trusted_root_executable(&path)
    {
        return Err("native_mihomo_untrusted");
    }
    Ok(path)
}

pub(super) fn stage(
    state: &Path,
    doc: &Json,
    config: Json,
    check: impl FnOnce(&[String]) -> Result<(i32, String), &'static str>,
) -> Result<Staged, &'static str> {
    let executable = selected_executable(doc)?;
    stage_verified(state, &executable, config, check)
}

fn stage_verified(
    state: &Path,
    executable: &Path,
    mut config: Json,
    check: impl FnOnce(&[String]) -> Result<(i32, String), &'static str>,
) -> Result<Staged, &'static str> {
    private_dir(state)?;
    let data = state.join("geodata");
    private_dir(&data).map_err(|_| "mihomo_geodata_untrusted")?;
    let work = state.join("takeover");
    match fs::DirBuilder::new().mode(0o700).create(&work) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(_) => return Err("mihomo_work_unusable"),
    }
    private_dir(&work)?;
    for name in ASSETS {
        copy_asset(&data.join(name), &work.join(name))?;
    }
    let Json::Object(entries) = &mut config else {
        return Err("invalid_candidate_config");
    };
    upsert(entries, "geo-auto-update", Json::Bool(false));
    let text = dumps(&config, Some(2)).map_err(|_| "invalid_candidate_config")?;
    let config = work.join("config.yaml");
    write_private(&config, |output| writeln!(output, "{text}"))
        .map_err(|_| "mihomo_config_write_failed")?;
    let ready = Staged {
        work,
        config,
        executable: executable
            .to_str()
            .ok_or("mihomo_path_invalid")?
            .to_string(),
    };
    let argv = ready.argv(true)?;
    let mut checker = vec![
        "/usr/bin/sandbox-exec".into(),
        "-p".into(),
        "(version 1) (allow default) (deny network*)".into(),
    ];
    checker.extend(argv);
    let (exit, _) = check(&checker)?;
    if exit != 0 {
        return Err("mihomo_t_failed");
    }
    Ok(ready)
}

impl Staged {
    fn argv(&self, validate: bool) -> Result<Vec<String>, &'static str> {
        let directory = self.work.to_str().ok_or("mihomo_path_invalid")?;
        let config = self.config.to_str().ok_or("mihomo_path_invalid")?;
        let mut argv = vec![self.executable.clone(), "-d".into(), directory.into()];
        if validate {
            argv.push("-t".into());
        }
        argv.extend(["-f".into(), config.into()]);
        let refs: Vec<_> = argv.iter().map(String::as_str).collect();
        if mutating_allowlisted(&refs, Some(&self.executable)) {
            Ok(argv)
        } else {
            Err("mutation_not_allowlisted")
        }
    }

    fn verify_launch_inputs(&self) -> Result<(), &'static str> {
        private_dir(&self.work)?;
        let meta = fs::symlink_metadata(&self.config).map_err(|_| "mihomo_config_untrusted")?;
        if !owned_regular(&meta) || !trusted_root_executable(Path::new(&self.executable)) {
            return Err("mihomo_launch_untrusted");
        }
        Ok(())
    }

    pub(super) fn waiting_launcher(
        &self,
        state: &Path,
        ticket: &str,
    ) -> Result<(Child, ChildStdin), &'static str> {
        self.verify_launch_inputs()?;
        let argv = launcher_argv(state, ticket, &self.executable)?;
        let log = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.work.join("mihomo.log"))
            .map_err(|_| "mihomo_log_untrusted")?;
        if !log.metadata().is_ok_and(|meta| owned_regular(&meta)) {
            return Err("mihomo_log_untrusted");
        }
        let err = log.try_clone().map_err(|_| "mihomo_log_untrusted")?;
        let mut cmd = Command::new(&argv[0]);
        cmd.args(&argv[1..])
            .current_dir(&self.work)
            .env_clear()
            .env("HOME", &self.work)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(log)
            .stderr(err);
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 {
                    Err(io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
        let mut child = cmd.spawn().map_err(|_| "mihomo_start_failed")?;
        let Some(gate) = child.stdin.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("mihomo_gate_unavailable");
        };
        Ok((child, gate))
    }

    pub(super) fn record_owner(
        &self,
        state: &Path,
        pid: u32,
        ticket: &str,
        host: &mut dyn Host,
    ) -> Result<(), &'static str> {
        let argv = [
            "/bin/ps".into(),
            "-p".into(),
            pid.to_string(),
            "-o".into(),
            "uid=,lstart=,args=".into(),
        ];
        let (code, process) = host.run(&argv).map_err(|_| "mihomo_identity_unobserved")?;
        if code != 0 || process.trim().lines().count() != 1 {
            return Err("mihomo_identity_unobserved");
        }
        let row = process.trim_start();
        let (uid, rest) = row
            .split_once(char::is_whitespace)
            .ok_or("mihomo_identity_unobserved")?;
        let rest = rest.trim_start();
        if uid != "0" || !rest.is_char_boundary(24) || rest.len() <= 24 {
            return Err("mihomo_identity_unobserved");
        }
        let time = &rest[..24];
        let normalized = |value: &str| value.split_whitespace().collect::<Vec<_>>().join(" ");
        let args = normalized(&rest[24..]);
        let launcher = launcher_argv(state, ticket, &self.executable)?.join(" ");
        if args != normalized(&launcher) {
            return Err("mihomo_identity_unobserved");
        }
        let obj = Json::object([
            ("schema_version", Json::Int(1)),
            ("pid", Json::Int(i64::from(pid))),
            ("lstart", Json::String(time.into())),
            (
                "args",
                Json::String(normalized(&self.argv(false)?.join(" "))),
            ),
            ("launcher_args", Json::String(args)),
            ("watch_ticket", Json::String(ticket.to_string())),
            ("mihomo", Json::String(self.executable.clone())),
            (
                "work_dir",
                Json::String(self.work.to_str().ok_or("mihomo_path_invalid")?.into()),
            ),
        ]);
        let text = dumps(&obj, None).map_err(|_| "mihomo_owner_write_failed")?;
        write_private(&state.join("owned-mihomo.json"), |file| {
            writeln!(file, "{text}")
        })
        .map_err(|_| "mihomo_owner_write_failed")
    }
}

pub(super) fn launcher_argv(
    state: &Path,
    ticket: &str,
    binary: &str,
) -> Result<Vec<String>, &'static str> {
    if !state.is_absolute()
        || !super::session::ticket_ok(ticket)
        || !Path::new(binary).is_absolute()
    {
        return Err("invalid_mihomo_launcher");
    }
    let state = state.to_str().ok_or("invalid_mihomo_launcher")?;
    Ok([
        super::plist::INSTALLED_DAEMON,
        "macos",
        "daemon",
        "exec-child",
        "--state-dir",
        state,
        "--ticket",
        ticket,
        "--binary",
        binary,
    ]
    .into_iter()
    .map(str::to_string)
    .collect())
}

fn release_proved(mut input: impl Read) -> bool {
    let mut gate = [0u8];
    input.read_exact(&mut gate).is_ok() && gate == *b"X"
}

pub(super) fn exec_child(state: &Path, ticket: &str, binary: &str) -> i32 {
    use crate::output::error_line;
    if !super::live::enabled() || unsafe { libc::getpgrp() } != unsafe { libc::getpid() } {
        return error_line("mihomo_launcher_refused");
    }
    // Without this byte, loss of the parent closes the pipe and the launcher
    // exits without creating any TUN or resolver.
    if !release_proved(std::io::stdin()) {
        return error_line("mihomo_gate_closed");
    }
    let work = state.join("takeover");
    let staged = Staged {
        executable: binary.into(),
        config: work.join("config.yaml"),
        work,
    };
    match super::session::while_exec_permitted(state, 0, ticket, || {
        staged.verify_launch_inputs()?;
        let argv = staged.argv(false)?;
        let _ = Command::new(&argv[0])
            .args(&argv[1..])
            .stdin(Stdio::null())
            .exec();
        Err::<(), &'static str>("mihomo_exec_failed")
    }) {
        Ok(Ok(())) => 0,
        Ok(Err(code)) | Err(code) => error_line(code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::write_fixture;

    struct State(PathBuf);
    impl State {
        fn new() -> Self {
            let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
                "nmd-mihomo-stage-{}-{}",
                std::process::id(),
                NONCE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
            fs::DirBuilder::new()
                .mode(0o700)
                .create(root.join("geodata"))
                .unwrap();
            for name in ASSETS {
                write_fixture(root.join("geodata").join(name), b"offline fixture").unwrap();
            }
            Self(root)
        }
    }
    impl Drop for State {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn config() -> Json {
        Json::object([("geo-auto-update", Json::Bool(true))])
    }

    #[test]
    fn parent_loss_before_release_does_not_prove_exec_permission() {
        let (reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        drop(writer);
        assert!(!release_proved(reader));
        assert!(!release_proved(&b"?"[..]));
        assert!(release_proved(&b"X"[..]));
    }

    #[test]
    fn validates_staged_offline_artifacts_before_returning_a_launch_plan() {
        let state = State::new();
        let executable = Path::new("/nmd-test/mihomo");
        let result = stage_verified(&state.0, executable, config(), |argv| {
            assert_eq!(
                &argv[..3],
                [
                    "/usr/bin/sandbox-exec",
                    "-p",
                    "(version 1) (allow default) (deny network*)"
                ]
            );
            assert_eq!(&argv[3..5], ["/nmd-test/mihomo", "-d"]);
            assert_eq!(&argv[6..8], ["-t", "-f"]);
            let work = Path::new(&argv[5]);
            for name in ASSETS {
                assert_eq!(fs::read(work.join(name)).unwrap(), b"offline fixture");
            }
            let value = fs::read_to_string(&argv[8]).unwrap();
            assert!(value.contains(r#""geo-auto-update": false"#));
            Ok((0, String::new()))
        })
        .unwrap();
        assert_eq!(result.config, state.0.join("takeover/config.yaml"));
        let fail = stage_verified(&state.0, executable, config(), |_| Ok((1, String::new())));
        assert_eq!(fail.err(), Some("mihomo_t_failed"));
    }

    #[test]
    fn rejects_symlinked_geodata_without_invoking_the_validator() {
        let state = State::new();
        let path = state.0.join("geodata/geosite.dat");
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("Country.mmdb", &path).unwrap();
        let result = stage_verified(&state.0, Path::new("/nmd-test/mihomo"), config(), |_| {
            panic!("candidate with missing trusted geodata reached execution")
        });
        assert_eq!(result.err(), Some("mihomo_geodata_missing"));
    }
}
