//! Explicit Linux fault drill. Tests only use isolated configuration and fake probes.
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod drill {
    use super::bootstrap_dns;
    use socket2::{Domain, Socket, Type};
    use std::{
        error::Error,
        fs,
        net::{Ipv4Addr, SocketAddrV4},
        path::Path,
        process::{Child, Command, Stdio},
        thread,
        time::{Duration, Instant},
    };
    type Result<T> = std::result::Result<T, Box<dyn Error>>;
    const CHECK: &str = "connectivity-check.ubuntu.com";

    fn isolated(mut text: String, interface: &str, ports: [u16; 4]) -> Result<String> {
        if interface.is_empty()
            || !interface
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        {
            return Err("invalid default interface".into());
        }
        let [mixed, dns, api, dead] = ports;
        let servers: Vec<_> = text
            .lines()
            .filter(|l| l.trim_start().starts_with("server:"))
            .collect();
        let [server] = servers.as_slice() else {
            return Err("expected one upstream server".into());
        };
        let server = server.to_string();
        let indent = server.split_once("server:").unwrap().0;
        for (old, new) in [
            ("tun:\n  enable: true", "tun:\n  enable: false".into()),
            ("mixed-port: 7890", format!("mixed-port: {mixed}")),
            ("127.0.0.1:9090", format!("127.0.0.1:{api}")),
            ("127.0.0.1:1053", format!("127.0.0.1:{dns}")),
            ("geo-auto-update: true", "geo-auto-update: false".into()),
            (&server, format!("{indent}server: 127.0.0.1")),
            ("port: 1080", format!("port: {dead}")),
            ("interface-name: tailscale0", "interface-name: lo".into()),
        ] {
            if text.matches(old).count() != 1 {
                return Err("cannot isolate config field".into());
            }
            text = text.replacen(old, &new, 1);
        }
        Ok(format!("{text}\ninterface-name: {interface}\n"))
    }

    fn command(name: &str) -> Command {
        let mut cmd = Command::new(name);
        for (key, _) in std::env::vars_os() {
            if matches!(
                key.to_string_lossy().to_ascii_lowercase().as_str(),
                "http_proxy" | "https_proxy" | "all_proxy" | "no_proxy"
            ) {
                cmd.env_remove(key);
            }
        }
        cmd.stdin(Stdio::null());
        cmd
    }

    fn curl(args: &[&str]) -> Result<(bool, String)> {
        let out = command("curl")
            .args(["-q", "-fsS", "-o", "/dev/null"])
            .args(args)
            .output()?;
        Ok((out.status.success(), String::from_utf8(out.stdout)?))
    }

    fn verify(
        interface: &str,
        mixed: u16,
        ip: Ipv4Addr,
        mut request: impl FnMut(&[&str]) -> Result<(bool, String)>,
    ) -> Result<()> {
        let proxy = format!("http://127.0.0.1:{mixed}");
        let pin = format!("{CHECK}:80:{ip}");
        let url = format!("http://{CHECK}/");
        for (name, mut args) in [
            (
                "physical interface",
                vec![
                    "--noproxy",
                    "*",
                    "--interface",
                    interface,
                    "--resolve",
                    &pin,
                ],
            ),
            ("dead VPS", vec!["--noproxy", "", "--proxy", &proxy]),
        ] {
            args.extend([
                "-4",
                "--connect-timeout",
                "4",
                "--max-time",
                "10",
                "-D",
                "-",
                &url,
            ]);
            let (ok, headers) = request(&args)?;
            if !ok
                || !headers
                    .to_ascii_lowercase()
                    .contains("x-networkmanager-status: online")
            {
                return Err(format!("NetworkManager probe failed with {name}").into());
            }
            println!("PASS NetworkManager probe with {name}");
        }
        for url in [
            "https://login.tailscale.com/",
            "https://controlplane.tailscale.com/derpmap/default",
        ] {
            if !request(&[
                "--noproxy",
                "",
                "--proxy",
                &proxy,
                "--connect-timeout",
                "4",
                "--max-time",
                "10",
                url,
            ])?
            .0
            {
                return Err(format!("failed HTTPS with dead VPS: {url}").into());
            }
            println!("PASS HTTPS with dead VPS: {url}");
        }
        if request(&[
            "--noproxy",
            "",
            "--proxy",
            &proxy,
            "--connect-timeout",
            "3",
            "--max-time",
            "5",
            "https://www.cloudflare.com/cdn-cgi/trace",
        ])?
        .0
        {
            return Err("negative control unexpectedly succeeded".into());
        }
        println!("PASS negative control: ordinary overseas request fails with dead VPS");
        Ok(())
    }

    struct Core(Child);
    impl Drop for Core {
        fn drop(&mut self) {
            if matches!(self.0.try_wait(), Ok(None)) {
                // Only our own unreaped child can still have this pid.
                unsafe {
                    libc::kill(self.0.id() as i32, libc::SIGTERM);
                }
                let deadline = Instant::now() + Duration::from_secs(5);
                while Instant::now() < deadline {
                    if matches!(self.0.try_wait(), Ok(Some(_))) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                let _ = self.0.kill();
            }
            let _ = self.0.wait();
        }
    }

    fn reserve() -> Result<(Socket, u16)> {
        let socket = Socket::new(Domain::IPV4, Type::STREAM, None)?;
        socket.bind(&SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0).into())?;
        let port = socket
            .local_addr()?
            .as_socket_ipv4()
            .ok_or("missing loopback port")?
            .port();
        Ok((socket, port))
    }

    pub(super) fn run() -> Result<()> {
        if !cfg!(target_os = "linux") {
            return Err("requires Linux with a physical default route".into());
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let config = match args.as_slice() {
            [] => root.join("config.yaml"),
            [path] => path.into(),
            _ => return Err("usage: live_proxy_failure [config.yaml]".into()),
        };
        execute(&root, &config, "/usr/bin/mihomo")
    }

    fn execute(root: &Path, config: &Path, binary: &str) -> Result<()> {
        let route = command("ip")
            .args(["-j", "route", "show", "table", "main", "default"])
            .output()?;
        if !route.status.success() {
            return Err("cannot read main default route".into());
        }
        let routes: serde_json::Value = serde_json::from_slice(&route.stdout)?;
        let interface = routes[0]["dev"].as_str().ok_or("no default interface")?;
        let (proxy_slot, mixed) = reserve()?;
        let (dns_slot, dns) = reserve()?;
        let (api_slot, api) = reserve()?;
        let (_dead, dead) = reserve()?;
        let text = isolated(
            fs::read_to_string(config)?.replace("\r\n", "\n"),
            interface,
            [mixed, dns, api, dead],
        )?;
        let tmp = tempfile::Builder::new()
            .prefix("mihomo-test-")
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir()?;
        let dir = tmp.path();
        fs::write(dir.join("config.yaml"), text)?;
        for name in ["geoip.metadb", "GeoSite.dat"] {
            fs::copy(root.join(name), dir.join(name))?;
        }
        let log = fs::File::create(dir.join("mihomo.log"))?;
        drop((proxy_slot, dns_slot, api_slot));
        let mut core = Core(
            command(binary)
                .arg("-d")
                .arg(dir)
                .stdout(log.try_clone()?)
                .stderr(log)
                .spawn()?,
        );
        let url = format!("http://127.0.0.1:{api}/version");
        for _ in 0..60 {
            if core.0.try_wait()?.is_some() {
                return Err("isolated mihomo exited".into());
            }
            if curl(&["--noproxy", "*", "--max-time", "0.2", &url])?.0 {
                let mut ok = true;
                for host in bootstrap_dns::BOOTSTRAP {
                    let answers = bootstrap_dns::addresses(host, Some(dns));
                    if bootstrap_dns::real(&answers) {
                        println!("PASS real DNS: {host} {answers:?}");
                    } else {
                        eprintln!("FAIL DNS: {host}");
                        ok = false;
                    }
                }
                if !ok {
                    return Err("Tailscale DNS failed".into());
                }
                let answers = bootstrap_dns::addresses(CHECK, Some(dns));
                if !bootstrap_dns::real(&answers) {
                    return Err("NetworkManager needs real DNS addresses".into());
                }
                verify(interface, mixed, *answers.first().unwrap(), curl)?;
                if core.0.try_wait()?.is_some() {
                    return Err("isolated mihomo exited during checks".into());
                }
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
        Err("isolated mihomo did not become ready".into())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn isolated_core_is_reaped_even_when_dns_fails() {
            use std::os::unix::fs::PermissionsExt;
            // Change PATH only in a fresh test process. Never spawn the real
            // core, resolver, route tool or HTTP client from the offline suite.
            if std::env::var_os("NMD_DRILL_FIXTURE").is_some() {
                let dir = std::env::current_dir().unwrap();
                let result = execute(&dir, &dir.join("config.yaml"), "./standin");
                if std::env::var_os("BAD_DNS").is_some() {
                    assert_eq!(result.unwrap_err().to_string(), "Tailscale DNS failed");
                } else {
                    result.unwrap();
                }
                return;
            }
            for fail in [false, true] {
                let tmp = tempfile::tempdir().unwrap();
                let dir = tmp.path();
                fs::write(
                    dir.join("config.yaml"),
                    include_str!("../../../config.yaml"),
                )
                .unwrap();
                for file in ["GeoSite.dat", "geoip.metadb"] {
                    fs::write(dir.join(file), "fixture").unwrap();
                }
                for (name, script) in [
                    ("ip", r#"echo '[{"dev":"eno1"}]'"#),
                    (
                        "standin",
                        r#"
[[ $1 == -d && -f "$2/GeoSite.dat" && -f "$2/geoip.metadb" ]]
[[ -z ${HTTP_PROXY:-} ]]
trap 'echo stopped > stopped; exit 0' TERM
echo "$2" > ready
while :; do /bin/sleep 0.05; done"#,
                    ),
                    ("timeout", r#"shift; exec "$@""#),
                    (
                        "dig",
                        r#"if [[ -n ${BAD_DNS:-} ]]; then echo 198.18.0.1; else echo 192.0.2.10; fi"#,
                    ),
                    (
                        "curl",
                        r#"
[[ -f ready && -z ${HTTP_PROXY:-} ]] || exit 1
case "${!#}" in
  https://www.cloudflare.com/*) exit 7 ;;
  http://connectivity-check.ubuntu.com/*) echo 'X-NetworkManager-Status: online' ;;
esac"#,
                    ),
                ] {
                    let path = dir.join(name);
                    fs::write(&path, format!("#!/bin/bash\nset -eu\n{script}\n")).unwrap();
                    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
                }
                let mut cmd = Command::new(std::env::current_exe().unwrap());
                cmd.current_dir(dir)
                    .env_clear()
                    .env("NMD_DRILL_FIXTURE", "1")
                    .env("PATH", dir)
                    .env("TMPDIR", dir)
                    .env("HTTP_PROXY", "must-be-removed")
                    .args([
                        "--exact",
                        "drill::tests::isolated_core_is_reaped_even_when_dns_fails",
                    ]);
                if fail {
                    cmd.env("BAD_DNS", "1");
                }
                let out = cmd.output().unwrap();
                assert!(out.status.success(), "{out:?}");
                assert!(dir.join("stopped").is_file());
                let stage = fs::read_to_string(dir.join("ready")).unwrap();
                assert!(!Path::new(stage.trim()).exists());
            }
        }
        #[test]
        fn isolation_is_complete_or_rejected() {
            let input = include_str!("../../../config.yaml");
            let ports = [1234, 5678, 5679, 7777];
            let text = isolated(input.into(), "eno1", ports).unwrap();
            for phrase in [
                "tun:\n  enable: false",
                "geo-auto-update: false",
                "mixed-port: 1234",
                "127.0.0.1:5678",
                "127.0.0.1:5679",
                "port: 7777",
                "server: 127.0.0.1",
                "interface-name: lo",
                "interface-name: eno1",
            ] {
                assert!(text.contains(phrase), "{phrase}");
            }
            assert!(isolated(format!("{input}\nserver: other"), "eno1", ports).is_err());
            assert!(isolated(input.replace("port: 1080", "port: 2222"), "eno1", ports).is_err());
            assert!(isolated(input.into(), "a\ntun:", ports).is_err());
            let (_slot, port) = reserve().unwrap();
            assert!(std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err());
        }
        #[test]
        fn direct_and_proxy_paths_require_online_and_a_failing_control() {
            for fault in 0..=5 {
                let mut i = 0;
                let result = verify("eno1", 4567, Ipv4Addr::new(192, 0, 2, 1), |args| {
                    i += 1;
                    if i == 1 {
                        assert!(args.windows(2).any(|p| p == ["--interface", "eno1"]));
                        assert!(args.contains(&"connectivity-check.ubuntu.com:80:192.0.2.1"));
                    } else {
                        assert!(args
                            .windows(2)
                            .any(|p| p == ["--proxy", "http://127.0.0.1:4567"]));
                    }
                    let ok = if i <= 2 {
                        true
                    } else {
                        (i != 5) != (i == fault)
                    };
                    Ok((
                        ok,
                        if i == fault {
                            ""
                        } else {
                            "X-NetworkManager-Status: online\r\n"
                        }
                        .into(),
                    ))
                });
                assert_eq!(result.is_ok(), fault == 0);
                assert_eq!(i, if fault == 0 { 5 } else { fault });
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "../src/bootstrap_dns.rs"]
mod bootstrap_dns;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return drill::run();
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    Err("requires Linux".into())
}
