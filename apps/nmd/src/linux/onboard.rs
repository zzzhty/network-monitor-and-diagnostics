//! Unprivileged Tailnet setup. Validate addresses and existing endpoint
//! ownership before fetching any missing Linux assets.
use crate::{
    jsonutil::{parse_json, Json},
    lifecycle,
    macos::{prepare, trust},
    managed, output, service,
};
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, &'static str>;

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
        "linux_requires_ipv4" => "Linux 的现有端点文件只接受 IPv4。请改用 Tailnet 的 IPv4 地址。",
        "linux_port_fixed" => "Linux 现有路径把 SOCKS 端口固定为 1080。onboard 不会另写一个端口。",
        "tailscale_missing" => "没有找到官方 Tailscale。请自行安装官方客户端后重试。onboard 不会下载或安装 Tailscale。",
        "tailscale_unusable" => "官方 Tailscale 路径不可用。onboard 不会改它，也不会继续。",
        "mihomo_unusable" => "mihomo 路径不可用。onboard 不会覆盖它，也不会继续。",
        "mihomo_download_failed" => "官方 mihomo 发布包没有下载成功。没有写入配置，也没有开始接管。",
        "mihomo_not_installed" => "已尝试用 fetch-assets.sh 下载 mihomo.deb，但 /usr/bin/mihomo 仍不可执行。仓库里的 dpkg -i 写在 setup/apply 里，那些命令还会改 DNS。onboard 不会执行 dpkg、setup 或 apply。请自行安装到 /usr/bin/mihomo 后重试。",
        "config_not_regular" => "配置路径不是当前用户拥有的普通文件。没有覆盖它。",
        "config_group_or_world_writable" => "端点文件或其父目录可被其他用户替换。没有改写，也没有下载。",
        "config_unreadable" => "现有配置读不出来。没有改它。",
        "env_invalid" => "现有端点文件含有允许之外的内容。没有改写。",
        _ => "命令已停止，没有写入网络配置。",
    }
}

fn checked(value: &Json) -> Result<prepare::Inputs<'_>> {
    let input = prepare::inputs(value)?;
    if input.server == "203.0.113.20" {
        return Err("placeholder_inputs");
    }
    if input.server.contains(':') {
        return Err("linux_requires_ipv4");
    }
    if input.port != 1080 {
        return Err("linux_port_fixed");
    }
    Ok(input)
}
fn flags(server: &str, port: &str, name: &str) -> Result<Json> {
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_port");
    }
    Ok(Json::object([
        ("server", Json::String(server.into())),
        ("port", Json::Int(port.parse().map_err(|_| "invalid_port")?)),
        ("proxy_name", Json::String(name.into())),
    ]))
}
fn ask(prompt: &str) -> Result<String> {
    let mut line = String::new();
    eprint!("{prompt}");
    if io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
        return Err("input_cancelled");
    }
    Ok(line.trim().to_owned())
}
fn interactive() -> Result<Json> {
    if !io::stdin().is_terminal() {
        return Err("not_a_terminal");
    }
    eprintln!("逐项填写 Tailnet SOCKS。确认之前不会下载，也不会写配置。");
    let mut fields = ["".to_owned(), "1080".to_owned(), "VPS".to_owned()];
    for (idx, prompt) in ["Tailnet 地址: ", "端口 [1080]: ", "代理名称 [VPS]: "]
        .iter()
        .enumerate()
    {
        loop {
            let value = ask(prompt)?;
            fields[idx] = match (idx, value.as_str()) {
                (1, "") => "1080".into(),
                (2, "") => "VPS".into(),
                _ => value,
            };
            match flags(&fields[0], &fields[1], &fields[2]).and_then(|v| checked(&v).map(|_| ())) {
                Ok(()) => break,
                Err(e) => eprintln!("{}请重新填写。", remediation(e)),
            }
        }
    }
    let [server, port, name] = fields;
    eprintln!("请核对：\n  地址  {server}\n  端口  {port}\n  代理  {name}\nLinux 只把地址写入当前用户的端点文件。代理名会核对，但该文件没有这个字段。\n确认后才会检查 Tailscale 和 mihomo，并可能下载 mihomo。不会安装 Tailscale，也不会开始接管。");
    if !matches!(
        ask("确认并继续？输入“是”继续，直接回车取消: ")?
            .to_lowercase()
            .as_str(),
        "y" | "yes" | "是"
    ) {
        return Err("confirmation_declined");
    }
    flags(&server, &port, &name)
}

fn trusted(path: &Path) -> Result<()> {
    trust::assert_private_ancestors(path, &trust::RealFs, &[])
        .map(|_| ())
        .map_err(|e| {
            if e.code == "unsafe_path_parent" {
                "config_group_or_world_writable"
            } else {
                "config_not_regular"
            }
        })
}

fn read(path: &Path, input: bool) -> Result<Option<String>> {
    trusted(path)?;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound && !input => return Ok(None),
        Err(_) => return Err("config_unreadable"),
    };
    let m = file.metadata().map_err(|_| "config_unreadable")?;
    if !m.is_file()
        || m.nlink() != 1
        || m.mode() & 0o022 != 0
        || (Some(m.uid()) != output::current_euid() && !(input && m.uid() == 0))
    {
        return Err("config_not_regular");
    }
    let mut text = String::new();
    file.take(65537)
        .read_to_string(&mut text)
        .map_err(|_| "config_unreadable")?;
    if text.len() > 65536 {
        return Err("config_too_large");
    }
    Ok(Some(text))
}

fn parse(args: &[&str]) -> Result<Json> {
    if matches!(args, [] | ["--interactive"]) {
        return interactive();
    }
    let mut options = std::collections::HashMap::new();
    for pair in args.chunks(2) {
        let [key, value] = pair else {
            return Err("invalid_arguments");
        };
        if !matches!(*key, "--server" | "--proxy-name" | "--inputs" | "--port")
            || value.starts_with('-')
            || value.is_empty()
            || options.insert(*key, *value).is_some()
        {
            return Err("invalid_arguments");
        }
    }
    if let Some(input) = options.get("--inputs") {
        if options.len() != 1 {
            return Err("invalid_arguments");
        }
        let path = env_path(input)?;
        let text = read(&path, true)?.ok_or("config_unreadable")?;
        return parse_json(&text, true).map_err(|_| "invalid_inputs");
    }
    flags(
        options.get("--server").ok_or("invalid_arguments")?,
        options.get("--port").ok_or("invalid_arguments")?,
        options.get("--proxy-name").unwrap_or(&"VPS"),
    )
}

fn env_path(input: &str) -> Result<PathBuf> {
    std::env::current_dir()
        .map(|cwd| cwd.join(input))
        .map_err(|_| "config_unreadable")
}
fn endpoint(path: &Path, server: &str) -> Result<Option<String>> {
    let text = read(path, false)?.unwrap_or_default();
    let (mut public, mut saved) = (None, None);
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (key, v) = line.split_once('=').ok_or("env_invalid")?;
        if v.is_empty() || !v.bytes().all(|b| b == b'.' || b.is_ascii_digit()) {
            return Err("env_invalid");
        }
        match key {
            "NMD_VPS_TS_IP" => saved = Some(v),
            "NMD_VPS_PUB" => public = Some(v),
            _ => return Err("env_invalid"),
        }
    }
    let mut payload = format!("NMD_VPS_TS_IP={server}\n");
    if let Some(ip) = public {
        if ["192.0.2.", "198.51.100.", "203.0.113."]
            .iter()
            .any(|prefix| ip.starts_with(prefix))
        {
            return Err("placeholder_inputs");
        }
        payload.push_str(&format!("NMD_VPS_PUB={ip}\n"));
    }
    Ok((saved != Some(server)).then_some(payload))
}
fn write_endpoint(path: &Path, server: &str) -> Result<()> {
    let Some(payload) = endpoint(path, server)? else {
        return Ok(());
    };
    let dir = path.parent().ok_or("config_not_regular")?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| "config_unreadable")?;
    trusted(path)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| "config_unreadable")?;
    tmp.write_all(payload.as_bytes())
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| "config_unreadable")?;
    tmp.persist(path).map_err(|_| "config_unreadable")?;
    Ok(())
}

fn locate(paths: &[&'static str], bad: &'static str) -> Result<Option<&'static str>> {
    let mut unusable = false;
    for name in paths {
        match fs::metadata(name) {
            Ok(m) if m.is_file() && m.mode() & 0o111 != 0 => return Ok(Some(name)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            _ => unusable = true,
        }
    }
    if unusable {
        Err(bad)
    } else {
        Ok(None)
    }
}
fn configure(root: &Path, args: &[&str]) -> Result<Value> {
    if super::current_root() {
        return Err("root_refused");
    }
    let raw = parse(args)?;
    let input = checked(&raw)?;
    let tailscale = locate(
        &["/usr/bin/tailscale", "/usr/local/bin/tailscale"],
        "tailscale_unusable",
    )?
    .ok_or("tailscale_missing")?;
    let recorded =
        PathBuf::from(managed::read_setting(root, "configDir").map_err(|_| "config_unreadable")?);
    let path = if recorded.is_absolute() {
        recorded
    } else {
        service::user_config_dir()
    }
    .join("nmd-local.env");
    if path.starts_with(root) {
        return Err("config_not_regular");
    }
    endpoint(&path, input.server)?;
    let mihomo = "/usr/bin/mihomo";
    if locate(&[mihomo], "mihomo_unusable")?.is_none() {
        lifecycle::ensure_assets(root).map_err(|_| "mihomo_download_failed")?;
        locate(&[mihomo], "mihomo_unusable")?.ok_or("mihomo_not_installed")?;
    }
    write_endpoint(&path, input.server)?;
    Ok(
        json!({"schema_version":1,"command":"nmd onboard","result":"configured","platform":"linux","path":path,
        "mihomo":mihomo,"mihomo_installed":false,"tailscale":tailscale,"loaded_daemon":false,"takeover_started":false,
        "apply_ran":false,"note":"已把 Tailnet 地址写入当前用户的端点文件，没有写入 /etc。没有执行 dpkg、setup 或 apply，没有改 DNS、路由或代理。"}),
    )
}
pub(super) fn run(root: &Path, args: &[&str]) -> i32 {
    match configure(root, args) {
        Ok(result) => output::print_line(&format!("{result:#}")),
        Err("invalid_arguments") => {
            eprint!("{}", crate::usage::usage("onboard").unwrap());
            2
        }
        Err(code) => {
            let data = json!({"schema_version":1,"command":"nmd onboard","error":code,"remediation":remediation(code)});
            eprintln!("{data:#}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_unusable_endpoints_before_component_lookup() {
        for (server, port, code) in [
            ("203.0.113.20", "1080", "placeholder_inputs"),
            ("100.64.0.3", "22", "ssh_port_not_allowed"),
            ("100.64.0.3", "1081", "linux_port_fixed"),
            ("fd7a:115c:a1e0::1", "1080", "linux_requires_ipv4"),
        ] {
            assert_eq!(
                checked(&flags(server, port, "VPS").unwrap()).err(),
                Some(code)
            );
        }
    }
    #[test]
    fn preserve_public_value_refuse_foreign_data_and_links() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nmd-local.env");
        fs::write(&file, "NMD_VPS_PUB=127.0.0.1\n").unwrap();
        fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
        write_endpoint(&file, "100.64.0.2").unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "NMD_VPS_TS_IP=100.64.0.2\nNMD_VPS_PUB=127.0.0.1\n"
        );
        assert_eq!(file.metadata().unwrap().mode() & 0o777, 0o600);
        fs::write(&file, "other=private\n").unwrap();
        assert_eq!(write_endpoint(&file, "100.64.0.3"), Err("env_invalid"));
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(
            write_endpoint(&link, "100.64.0.3"),
            Err("config_not_regular")
        );
        assert_eq!(fs::read_to_string(file).unwrap(), "other=private\n");
    }
}
