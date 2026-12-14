//! User-level setup. An existing executable must pass a version probe.
//! Never execute a download as part of onboarding.
use super::*;
use crate::{
    jsonutil::upsert, localobs::readonly::TAILSCALE, managed::home_dir, output::current_euid,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, IsTerminal, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    path::PathBuf,
};

fn remediation(code: &str) -> &'static str {
    match code {
        "root_refused" => "请用当前用户运行，不要 sudo。配置不会写进 /var/root。",
        "invalid_arguments" => "用法见 nmd onboard --help。",
        "not_a_terminal" => "当前不是交互终端，不能等待输入。请在终端运行 nmd onboard，或使用 nmd onboard --server ADDR --port PORT，或 nmd onboard --inputs FILE。",
        "input_cancelled" => "输入已结束。没有下载，也没有写入配置。",
        "confirmation_declined" => "未确认。没有下载，也没有写入配置。",
        "invalid_server" => "地址必须是 Tailnet 前缀里的 IP（100.64.0.0/10 或 fd7a:115c:a1e0::/48）。",
        "invalid_port" => "端口必须是 1 到 65535 的整数，且不能是 22。",
        "invalid_proxy_name" => "代理名需以字母或数字开头，最长 32，不能是 DIRECT 或 REJECT。",
        "ssh_port_not_allowed" => "端口 22 不能作为 SOCKS 端口。",
        "placeholder_inputs" => "203.0.113.20 是文档占位，不能写入。换成自己的 Tailnet 地址。",
        "tailscale_missing" => "没有找到官方 Tailscale。请自行安装官方客户端后重试。onboard 不会下载或安装 Tailscale。",
        "tailscale_unusable" => "官方 Tailscale 路径不可用。onboard 不会改它，也不会继续。",
        "mihomo_missing" => "没有可执行的 mihomo，而且没能放到用户可写目录。请自行安装官方 mihomo 后重试。没有写入配置。",
        "mihomo_native_dns_version_unsupported" => "已有 mihomo 不满足 macOS native DNS 的最低版本要求。请自行更新官方二进制后重试；onboard 不会覆盖它，也没有写入配置。",
        "mihomo_native_dns_version_unknown" => "无法确认已有 mihomo 的版本；请检查 mihomo -v 并重试。没有写入配置。",
        "mihomo_unusable" => "mihomo 路径不可用。onboard 不会覆盖它，也不会继续。",
        "mihomo_download_failed" => "官方 mihomo 发布包没有下载成功。没有写入配置，也没有开始接管。",
        "mihomo_download_invalid" => "下载内容不是可用的 mihomo 可执行文件。没有写入配置。",
        "mihomo_checksum_missing" => "当前版本和架构没有固定的 SHA-256 摘要，已停止下载。没有写入配置。",
        "mihomo_checksum_mismatch" => "下载包与该版本和架构的固定 SHA-256 摘要不符，已停止安装。没有写入配置。",
        "mihomo_install_unavailable" => "没有当前用户可写、且不需要 sudo 的目录来放置 mihomo。fetch-assets.sh 只下载 Linux deb，不能代替这一步。没有写入配置。",
        "config_not_regular" => "配置路径不是当前用户拥有的普通文件。没有覆盖它。",
        "config_group_or_world_writable" => "端点文件或其父目录可被其他用户替换。没有改写，也没有下载。",
        "config_unreadable" => "现有配置读不出来。没有改它。",
        _ => "命令已停止，没有写入网络配置。",
    }
}

// Digest of the official compressed release asset for each architecture.
fn release(arch: &str) -> Result<(&'static str, &'static str)> {
    match arch {
        "aarch64" => Ok((
            "mihomo-darwin-arm64-v1.19.34.gz",
            "1a7a20eca63fbbaec90137717465bfde488d0db2a3a79b8fadebf9b2545b6e4c",
        )),
        "x86_64" => Ok((
            "mihomo-darwin-amd64-v1.19.34.gz",
            "089b033be801ff365b6558851115238b443b237433aa0841bc3fa41ad75a3927",
        )),
        _ => Err("unsupported_architecture"),
    }
}
fn checked(value: &Json) -> Result<prepare::Inputs<'_>> {
    let input = prepare::inputs(value)?;
    if input.server == prepare::PLACEHOLDER {
        return Err("placeholder_inputs");
    }
    Ok(input)
}
fn flags(server: &str, port: &str, name: &str) -> Result<Json> {
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_port");
    }
    let value = Json::object([
        ("server", Json::String(server.into())),
        ("port", Json::Int(port.parse().map_err(|_| "invalid_port")?)),
        ("proxy_name", Json::String(name.into())),
    ]);
    checked(&value)?;
    Ok(value)
}
fn prompt(mut ask: impl FnMut(&str) -> Result<String>) -> Result<Json> {
    eprintln!("逐项填写 Tailnet SOCKS。确认之前不会下载，也不会写配置。");
    let mut fields = [String::new(), "1080".into(), "VPS".into()];
    for (index, label) in ["Tailnet 地址: ", "端口: ", "代理名称 [VPS]: "]
        .iter()
        .enumerate()
    {
        loop {
            let answer = ask(label)?;
            if index == 0 && answer.is_empty() {
                eprintln!("需要自己的 Tailnet 地址，不能留空。");
                continue;
            }
            fields[index] = if index == 2 && answer.is_empty() {
                "VPS".into()
            } else {
                answer
            };
            match flags(&fields[0], &fields[1], &fields[2]) {
                Ok(_) => break,
                Err(e) => eprintln!("{}请重新填写。", remediation(e)),
            }
        }
    }
    let [server, port, name] = fields;
    eprintln!("请核对：\n  地址  {server}\n  端口  {port}\n  代理  {name}\n确认后才会检查 Tailscale 和 mihomo，并可能下载 mihomo。不会安装 Tailscale，也不会开始接管。");
    if !matches!(
        ask("确认并继续？输入“是”继续，直接回车取消: ")?
            .to_ascii_lowercase()
            .as_str(),
        "是" | "yes" | "y"
    ) {
        return Err("confirmation_declined");
    }
    flags(&server, &port, &name)
}
fn parse(args: &[&str]) -> Result<Json> {
    if matches!(args, [] | ["--interactive"]) {
        if !io::stdin().is_terminal() {
            return Err("not_a_terminal");
        }
        return prompt(|question| {
            eprint!("{question}");
            let mut s = String::new();
            if io::stdin().read_line(&mut s).unwrap_or(0) == 0 {
                return Err("input_cancelled");
            }
            Ok(s.trim().into())
        });
    }
    let mut options = std::collections::HashMap::new();
    for pair in args.chunks(2) {
        let [key, value] = pair else {
            return Err("invalid_arguments");
        };
        if !matches!(*key, "--inputs" | "--server" | "--port" | "--proxy-name")
            || value.is_empty()
            || value.starts_with('-')
            || options.insert(*key, *value).is_some()
        {
            return Err("invalid_arguments");
        }
    }
    if let Some(path) = options.get("--inputs") {
        if options.len() != 1 {
            return Err("invalid_arguments");
        }
        let value = cli::trusted_json(path)?;
        return Ok(checked(&value)?.normalized());
    }
    flags(
        options.get("--server").ok_or("invalid_arguments")?,
        options.get("--port").ok_or("invalid_arguments")?,
        options.get("--proxy-name").unwrap_or(&"VPS"),
    )
}

fn unpack(blob: &[u8], expected: &str) -> Result<Vec<u8>> {
    if download::digest(blob) != expected {
        return Err("mihomo_checksum_mismatch");
    }
    let mut bytes = vec![];
    const CAP: u64 = 80 * 1024 * 1024;
    flate2::read::MultiGzDecoder::new(blob)
        .take(CAP + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "mihomo_download_invalid")?;
    if !(64..=CAP as usize).contains(&bytes.len())
        || !matches!(
            u32::from_be_bytes(bytes[..4].try_into().unwrap()),
            0xfeedface | 0xcefaedfe | 0xfeedfacf | 0xcffaedfe | 0xcafebabe | 0xbebafeca
        )
    {
        return Err("mihomo_download_invalid");
    }
    Ok(bytes)
}
fn writable(dir: &Path) -> bool {
    dir.symlink_metadata()
        .is_ok_and(|m| m.is_dir() && Some(m.uid()) == current_euid() && m.mode() & 0o022 == 0)
        && access(dir, libc::W_OK | libc::X_OK)
}
fn destination() -> Result<PathBuf> {
    let fallback = home_dir().join(".local/bin");
    for dir in [
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        fallback.clone(),
    ] {
        let path = dir.join("mihomo");
        if settings::trusted_path(&path).is_err() {
            continue;
        }
        if writable(&dir)
            || (dir == fallback
                && !dir.exists()
                && dir.ancestors().find(|p| p.exists()).is_some_and(writable))
        {
            if path.symlink_metadata().is_ok() {
                return Err("mihomo_install_blocked");
            }
            return Ok(path);
        }
    }
    Err("mihomo_install_unavailable")
}
fn place(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or("mihomo_install_unavailable")?;
    settings::trusted_path(path)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| "mihomo_install_unavailable")?;
    if !writable(dir) {
        return Err("mihomo_install_unavailable");
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| "mihomo_install_failed")?;
    tmp.write_all(bytes)
        .and_then(|_| {
            tmp.as_file()
                .set_permissions(fs::Permissions::from_mode(0o755))
        })
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| "mihomo_install_failed")?;
    if !access(tmp.path(), libc::X_OK) {
        return Err("mihomo_install_failed");
    }
    settings::trusted_path(path)?;
    tmp.persist_noclobber(path)
        .map_err(|_| "mihomo_install_blocked")?;
    Ok(())
}
fn install() -> Result<PathBuf> {
    let path = destination()?;
    let (name, digest) = release(std::env::consts::ARCH)?;
    let url = format!("https://github.com/MetaCubeX/mihomo/releases/download/v1.19.34/{name}");
    let mut blob = Err("mihomo_download_failed");
    for _ in 0..4 {
        blob = download::fetch(&url, 40 * 1024 * 1024);
        if !matches!(
            blob,
            Err("timeout" | "connection_failed" | "http_unavailable" | "truncated")
        ) {
            break;
        }
    }
    let bytes = unpack(&blob.map_err(|_| "mihomo_download_failed")?, digest)?;
    place(&path, &bytes)?;
    Ok(path)
}

fn save(
    path: &Path,
    existing: Option<Json>,
    input: &prepare::Inputs<'_>,
    binary: &str,
    installed: bool,
    probe: impl FnOnce(&str) -> Result<[u16; 3]>,
) -> Result<bool> {
    let custom = (!MIHOMO.contains(&binary)).then_some(binary);
    let mut doc = match &existing {
        Some(doc) => doc.clone(),
        None => cli::new_config(input, custom)?,
    };
    let Json::Object(top) = &mut doc else {
        return Err("invalid_daemon_config");
    };
    let Some((_, Json::Object(fields))) = top.iter_mut().find(|(k, _)| k == "takeover") else {
        return Err("invalid_takeover");
    };
    upsert(fields, "inputs", input.normalized());
    if let Some(custom) = custom {
        upsert(fields, "mihomo_path", Json::String(custom.into()))
    }
    let takeover = prepare::takeover_config(&doc)?;
    let effective = get(takeover, "mihomo_path")
        .and_then(Json::as_str)
        .unwrap_or(binary);
    let profile = get(takeover, "profile").unwrap_or(&Json::Null);
    if *profile != Json::Null {
        super::super::profile::for_settings(profile, input.name).map_err(|_| "invalid_profile")?;
    }
    if !super::super::profile::disabled(profile) && (!installed || effective != binary) {
        let parsed = probe(effective).map_err(|_| "mihomo_native_dns_version_unknown")?;
        if parsed < MIN_VERSION {
            return Err("mihomo_native_dns_version_unsupported");
        }
    }
    let boot = get(takeover, "on_boot") == Some(&Json::Bool(true));
    if let Some(old) = existing {
        settings::store(path, &old, &doc)?
    } else {
        cli::create(path, &doc)?
    }
    Ok(boot)
}

fn configure(root: &Path, args: &[&str]) -> Result<Value> {
    let raw = parse(args)?;
    let input = checked(&raw)?;
    let tailscale = find(&TAILSCALE)
        .map_err(|_| "tailscale_unusable")?
        .ok_or("tailscale_missing")?;
    let path = cli::config_path(root);
    settings::trusted_path(&path)?;
    if path.starts_with(root) {
        return Err("config_not_regular");
    }
    let existing = match path.symlink_metadata() {
        Ok(_) => Some(settings::load(&path)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(_) => return Err("config_unreadable"),
    };
    let (binary, installed) = match find(&MIHOMO).map_err(|_| "mihomo_unusable")? {
        Some(path) => (path.to_owned(), false),
        None => (
            install()?
                .into_os_string()
                .into_string()
                .map_err(|_| "mihomo_install_failed")?,
            true,
        ),
    };
    let on_boot = save(&path, existing, &input, &binary, installed, version)?;
    let placed = if installed {
        "已把官方 mihomo 放到当前用户可写的目录。"
    } else {
        ""
    };
    Ok(
        json!({"schema_version":1,"command":"nmd onboard","result":"configured","platform":"macos","path":path,"mihomo":binary,"mihomo_installed":installed,"tailscale":tailscale,"loaded_daemon":false,"takeover_started":false,"apply_ran":false,
        "note":format!("{placed}已记录 Tailnet 地址。没有下载或安装 Tailscale，没有加载 LaunchDaemon，没有把 on_boot 从 false 改成 true，没有改路由、DNS 或代理，也没有执行 nmd apply。"),"on_boot":on_boot}),
    )
}
pub(super) fn run(root: &Path, args: &[&str], help: &str) -> i32 {
    match configure(root, args) {
        Ok(body) => emit(body, 0, false),
        Err("invalid_arguments") => {
            write_stderr(help);
            2
        }
        Err(code) => emit(
            json!({"schema_version":1,"command":"nmd onboard","error":code,"remediation":remediation(code)}),
            1,
            true,
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_download_execution_and_explicit_boot_policy_survives() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("daemon.json");
        let raw = flags("fd7a:115c:a1e0::7", "1081", "srv").unwrap();
        let input = checked(&raw).unwrap();
        assert_eq!(
            save(
                &path,
                None,
                &input,
                "/private/bin/mihomo",
                true,
                |_| panic!()
            ),
            Ok(false)
        );
        let config = settings::load(&path).unwrap();
        settings::replace(&path, &config, "on_boot", Json::Bool(true)).unwrap();
        let update = flags("100.64.0.4", "8080", "new").unwrap();
        let raw = checked(&update).unwrap();
        let original = settings::load(&path).unwrap();
        let apply = |v| {
            save(
                &path,
                Some(original.clone()),
                &raw,
                MIHOMO[0],
                false,
                |exe| {
                    assert_eq!(exe, "/private/bin/mihomo");
                    Ok(v)
                },
            )
        };
        assert_eq!(
            apply([1, 19, 32]),
            Err("mihomo_native_dns_version_unsupported")
        );
        assert_eq!(settings::load(&path).unwrap(), original);
        assert_eq!(apply([1, 19, 33]), Ok(true));
        assert_eq!(
            get(
                prepare::takeover_config(&settings::load(&path).unwrap()).unwrap(),
                "inputs"
            ),
            Some(&crate::jsonutil::sort_keys(&raw.normalized()))
        );
    }
    #[test]
    fn checked_archive_is_placed_once_without_clobbering() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bin/mihomo");
        let mut bytes = vec![0; 128];
        bytes[..4].copy_from_slice(&0xcffaedfe_u32.to_be_bytes());
        let mut compressor =
            flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        compressor.write_all(&bytes).unwrap();
        let blob = compressor.finish().unwrap();
        let checked = unpack(&blob, &download::digest(&blob)).unwrap();
        place(&path, &checked).unwrap();
        assert!(access(&path, libc::X_OK));
        assert_eq!(place(&path, b"replacement"), Err("mihomo_install_blocked"));
        assert_eq!(fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn disabled_dns_is_preserved_only_for_user_preparation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daemon.json");
        let raw = flags("100.64.0.4", "1080", "VPS").unwrap();
        let input = checked(&raw).unwrap();
        let mut doc = cli::new_config(&input, None).unwrap();
        let mut custom: Value = serde_json::from_str(include_str!(
            "../../../../../examples/macos-mihomo-coexist.experiment.json"
        ))
        .unwrap();
        custom["dns_mode"]["selected"] = json!("disabled");
        custom["dns_mode"]["system_dns"] = Value::Null;
        let profile = crate::jsonutil::parse_json(&custom.to_string(), true).unwrap();
        assert!(crate::macos::profile::load(&profile, input.name).is_err());
        let Json::Object(fields) = &mut doc else {
            unreachable!()
        };
        let (_, Json::Object(fields)) = fields.iter_mut().find(|(k, _)| k == "takeover").unwrap()
        else {
            unreachable!()
        };
        upsert(fields, "profile", profile);
        cli::create(&path, &doc).unwrap();
        let before = settings::load(&path).unwrap();
        assert_eq!(
            save(
                &path,
                Some(before.clone()),
                &input,
                MIHOMO[0],
                false,
                |_| panic!()
            ),
            Ok(false)
        );
        assert_eq!(settings::load(&path).unwrap(), before);
    }
    #[test]
    fn cancel_and_invalid_archives() {
        let mut answers = ["100.64.0.1", "22", "1080", "", "no"].into_iter();
        assert_eq!(
            prompt(|_| Ok(answers.next().unwrap().into())).unwrap_err(),
            "confirmation_declined"
        );
        assert_eq!(
            unpack(b"unverified", "bad"),
            Err("mihomo_checksum_mismatch")
        );
        assert_eq!(
            unpack(b"invalid", &download::digest(b"invalid")),
            Err("mihomo_download_invalid")
        );
        assert_eq!(parse_version("Mihomo Meta v1.19.34 darwin arm64"), None);
        assert_eq!(
            parse_version("Mihomo Meta 1.19.34 darwin arm64"),
            Some([1, 19, 34])
        );
    }
}
