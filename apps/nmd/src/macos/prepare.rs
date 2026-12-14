//! Side-effect-free prefix of native takeover. A plan is not readiness:
//! validation by Mihomo, a durable rollback snapshot and a live independent
//! recovery process are still required before clearing the exit node.

use std::fs::OpenOptions;
use std::io::Read;
use std::net::IpAddr;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

use crate::jsonutil::{object_get, parse_json, Json};

use super::dns::parse_scutil_dns;
use super::preflight_snapshot::read;
use super::rollback::Host;
use super::routes::{parse_ipv4_routes, Ipv4Routes};
use super::trust::{assert_private_ancestors, default_aliases, RealFs};

pub(super) const PLACEHOLDER: &str = "203.0.113.20";
const TAILNET4: &str = "100.64.0.0/10";
const TAILNET6: &str = "fd7a:115c:a1e0::/48";
const DIRECT: &str = "Tailscale-Direct";
const LIMIT: u64 = 65_536;

pub(crate) struct Inputs<'a> {
    pub(crate) server: &'a str,
    pub(crate) port: i64,
    pub(crate) name: &'a str,
}

impl Inputs<'_> {
    pub(super) fn normalized(&self) -> Json {
        Json::object([
            ("proxy_name", str_value(self.name)),
            ("server", str_value(self.server)),
            ("port", Json::Int(self.port)),
        ])
    }
}

pub(super) fn rollback_window(request: &Json) -> Result<Option<i64>, &'static str> {
    match object_get(request, "rollback_after_seconds") {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Int(seconds)) if (60..=28_800).contains(seconds) => Ok(Some(*seconds)),
        _ => Err("invalid_rollback_after"),
    }
}

pub(crate) fn inputs(value: &Json) -> Result<Inputs<'_>, &'static str> {
    let fields = value.as_object().ok_or("invalid_inputs")?;
    if fields
        .iter()
        .any(|(key, _)| !matches!(key.as_str(), "server" | "port" | "proxy_name"))
    {
        return Err("invalid_inputs");
    }
    let server = object_get(value, "server")
        .and_then(Json::as_str)
        .ok_or("invalid_server")?;
    if server != PLACEHOLDER {
        let tailnet = match server.parse::<IpAddr>() {
            Ok(IpAddr::V4(addr)) => {
                addr.octets()[0] == 100 && (64..=127).contains(&addr.octets()[1])
            }
            Ok(IpAddr::V6(addr)) => addr.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
            Err(_) => false,
        };
        if !tailnet || server.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err("invalid_server");
        }
    }
    let port = match object_get(value, "port") {
        Some(Json::Int(port)) if (1..=65_535).contains(port) => *port,
        _ => return Err("invalid_port"),
    };
    if port == 22 {
        return Err("ssh_port_not_allowed");
    }
    if server == PLACEHOLDER && port != 1080 {
        return Err("placeholder_server_requires_placeholder_port");
    }
    let name = match object_get(value, "proxy_name") {
        None => "VPS",
        Some(value) => value.as_str().ok_or("invalid_proxy_name")?,
    };
    let valid_name = name
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name.len() <= 32
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
        && !["DIRECT", "REJECT", DIRECT, "NMD-EXIT"]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved));
    if !valid_name {
        return Err("invalid_proxy_name");
    }
    Ok(Inputs { server, port, name })
}

fn str_value(value: &str) -> Json {
    Json::String(value.to_owned())
}
fn words(values: &[&str]) -> Json {
    Json::Array(values.iter().map(|value| str_value(value)).collect())
}

fn render(
    profile: &Json,
    input: Inputs<'_>,
    iface: &str,
    geo_auto_update: bool,
) -> Result<Json, &'static str> {
    let profile = super::profile::load(profile, input.name)?;
    let on = Json::Bool(true);
    let off = Json::Bool(false);
    Ok(Json::object([
        ("mode", str_value("rule")),
        ("log-level", str_value("info")),
        ("ipv6", off.clone()),
        ("tcp-concurrent", on.clone()),
        ("unified-delay", on.clone()),
        ("geo-auto-update", Json::Bool(geo_auto_update)),
        ("geo-update-interval", Json::Int(72)),
        (
            "tun",
            Json::object([
                ("enable", on.clone()),
                ("stack", str_value("mixed")),
                ("auto-route", on.clone()),
                ("auto-detect-interface", on.clone()),
                ("dns-hijack", words(&["any:53"])),
                ("dns-mode", str_value("native")),
                ("route-exclude-address", words(&[TAILNET4, TAILNET6])),
                ("exclude-interface", words(&[iface])),
            ]),
        ),
        (
            "dns",
            Json::object([
                ("enable", on.clone()),
                ("listen", str_value("127.0.0.1:1053")),
                ("ipv6", off),
                ("enhanced-mode", str_value("fake-ip")),
                ("fake-ip-range", str_value("198.18.0.1/16")),
                (
                    "fake-ip-filter",
                    words(&[
                        "+.tailscale.com",
                        "+.tailscale.io",
                        "+.ts.net",
                        "+.lan",
                        "+.local",
                        "+.home.arpa",
                        "localhost.*",
                    ]),
                ),
                (
                    "nameserver-policy",
                    Json::object([("+.ts.net", Json::String(format!("100.100.100.100#{iface}")))]),
                ),
                ("nameserver", words(&["223.5.5.5", "119.29.29.29"])),
            ]),
        ),
        (
            "sniffer",
            Json::object([
                ("enable", on.clone()),
                (
                    "sniff",
                    Json::object([
                        (
                            "TLS",
                            Json::object([(
                                "ports",
                                Json::Array(vec![Json::Int(443), Json::Int(8443)]),
                            )]),
                        ),
                        (
                            "HTTP",
                            Json::object([("ports", Json::Array(vec![Json::Int(80)]))]),
                        ),
                    ]),
                ),
            ]),
        ),
        (
            "proxies",
            Json::Array(vec![
                Json::object([
                    ("name", str_value(input.name)),
                    ("type", str_value("socks5")),
                    ("server", str_value(input.server)),
                    ("port", Json::Int(input.port)),
                    ("udp", on),
                    ("interface-name", str_value(iface)),
                ]),
                Json::object([
                    ("name", str_value(DIRECT)),
                    ("type", str_value("direct")),
                    ("interface-name", str_value(iface)),
                ]),
            ]),
        ),
        (
            "proxy-groups",
            Json::Array(vec![Json::object([
                ("name", Json::String(profile.group)),
                ("type", str_value("select")),
                ("proxies", words(&[input.name])),
            ])]),
        ),
        ("rules", Json::Array(profile.rules)),
    ]))
}

pub(super) fn load_config(path: &Path) -> Result<Json, &'static str> {
    load_config_for_uid(path, None)
}

pub(super) fn load_config_for_uid(path: &Path, owner: Option<u32>) -> Result<Json, &'static str> {
    assert_private_ancestors(path, &RealFs, default_aliases()).map_err(|_| "config_untrusted")?;
    let fd = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "config_unreadable")?;
    let meta = fd.metadata().map_err(|_| "config_unreadable")?;
    if !meta.is_file() || meta.nlink() != 1 || meta.mode() & 0o022 != 0 {
        return Err("config_untrusted");
    }
    if owner.is_some_and(|uid| meta.uid() != uid) {
        return Err("config_owner_changed");
    }
    let mut text = String::new();
    fd.take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| "config_unreadable")?;
    if text.len() as u64 > LIMIT {
        return Err("config_too_large");
    }
    parse_json(&text, true).map_err(|_| "config_invalid_json")
}

fn exact_keys(value: &Json, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|fields| {
        fields.len() == keys.len() && fields.iter().all(|(key, _)| keys.contains(&key.as_str()))
    })
}

fn in_range(value: &Json, key: &str, min: i64, max: i64) -> bool {
    matches!(object_get(value, key), Some(Json::Int(number)) if (min..=max).contains(number))
}

pub(super) fn takeover_config(doc: &Json) -> Result<&Json, &'static str> {
    if !exact_keys(doc, &["schema_version", "dashboard", "takeover"]) {
        return Err("invalid_daemon_config");
    }
    if object_get(doc, "schema_version") != Some(&Json::Int(1)) {
        return Err("unsupported_schema");
    }
    let dash = object_get(doc, "dashboard").ok_or("invalid_dashboard")?;
    if !exact_keys(dash, &["port"]) || !in_range(dash, "port", 1, 65_535) {
        return Err("invalid_dashboard");
    }
    let takeover = object_get(doc, "takeover").ok_or("invalid_takeover")?;
    if !exact_keys(
        takeover,
        &[
            "inputs",
            "profile",
            "on_boot",
            "check_interval_seconds",
            "critical_failures",
            "mihomo_path",
            "state_dir",
        ],
    ) {
        return Err("invalid_takeover");
    }
    if !matches!(object_get(takeover, "on_boot"), Some(Json::Bool(_))) {
        return Err("invalid_on_boot");
    }
    if !in_range(takeover, "check_interval_seconds", 5, 300) {
        return Err("invalid_check_interval");
    }
    if !in_range(takeover, "critical_failures", 1, 10) {
        return Err("invalid_critical_failures");
    }
    for (name, error) in [
        ("mihomo_path", "invalid_mihomo_path"),
        ("state_dir", "invalid_state_dir"),
    ] {
        match object_get(takeover, name) {
            Some(Json::Null) => {}
            Some(Json::String(path))
                if Path::new(path).is_absolute()
                    && !path.chars().any(char::is_control)
                    && !Path::new(path)
                        .components()
                        .any(|part| part == std::path::Component::ParentDir) => {}
            _ => return Err(error),
        }
    }
    Ok(takeover)
}

#[derive(Debug, PartialEq)]
pub(super) struct Prepared {
    pub config: Json,
    pub snapshot: Json,
}

pub(super) fn route_table(host: &mut dyn Host) -> Result<String, &'static str> {
    read(
        host,
        &["/usr/sbin/netstat", "-rn", "-f", "inet"],
        "preflight_routes_unavailable",
    )
}

pub(super) fn usable_routes(text: &str) -> Result<Ipv4Routes<'_>, &'static str> {
    let routes = parse_ipv4_routes(text).ok_or("preflight_routes_unavailable")?;
    if routes.defaults.is_empty() {
        return Err("preflight_default_route_missing");
    }
    Ok(routes)
}

fn validated_inputs(doc: &Json) -> Result<(&Json, Inputs<'_>), &'static str> {
    let takeover = takeover_config(doc)?;
    let input = inputs(object_get(takeover, "inputs").ok_or("invalid_inputs")?)?;
    if input.server == PLACEHOLDER {
        return Err("placeholder_inputs");
    }
    let profile = object_get(takeover, "profile").ok_or("invalid_takeover")?;
    Ok((profile, input))
}

pub(super) fn boot_endpoint(doc: &Json) -> Result<std::net::SocketAddr, &'static str> {
    let (profile, input) = validated_inputs(doc)?;
    if object_get(doc, "takeover").and_then(|obj| object_get(obj, "on_boot"))
        != Some(&Json::Bool(true))
    {
        return Err("experimental_on_boot_unsupported");
    }
    super::profile::load(profile, input.name)?;
    Ok(std::net::SocketAddr::new(
        input.server.parse().map_err(|_| "invalid_server")?,
        input.port as u16,
    ))
}

pub(super) fn preflight(
    doc: &Json,
    host: &mut dyn Host,
    tailscale: &str,
) -> Result<Prepared, &'static str> {
    let (profile, input) = validated_inputs(doc)?;
    let route_text = route_table(host)?;
    let routes = usable_routes(&route_text)?;
    let iface = routes
        .tailnet_interface
        .filter(|iface| !iface.starts_with("lo"))
        .ok_or("tailnet_interface_unavailable")?;
    let rendered = render(profile, input, iface, true)?;
    let dns = read(
        host,
        &["/usr/sbin/scutil", "--dns"],
        "preflight_dns_unavailable",
    )?;
    let dns = parse_scutil_dns(0, &dns);
    match dns.has_198_18 {
        Some(false) => {}
        Some(true) => return Err("preflight_dirty_dns"),
        None => return Err("preflight_dns_unavailable"),
    }
    let ps = read(
        host,
        &["/bin/ps", "-axo", "pid=,comm="],
        "preflight_processes_unavailable",
    )?;
    check_processes(&ps)?;
    let snapshot = super::preflight_snapshot::collect(host, tailscale, routes, dns)?;
    Ok(Prepared {
        config: rendered,
        snapshot,
    })
}

pub(super) fn check_processes(ps: &str) -> Result<(), &'static str> {
    let mut count = 0;
    for line in ps.lines().filter(|line| !line.trim().is_empty()) {
        let Some((pid, command)) = line.trim().split_once(char::is_whitespace) else {
            return Err("preflight_processes_unavailable");
        };
        let command = command.trim();
        if pid.parse::<u32>().is_err() || command.is_empty() {
            return Err("preflight_processes_unavailable");
        }
        count += 1;
        if command
            .rsplit('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case("mihomo"))
        {
            return Err("preflight_mihomo_running");
        }
    }
    if count == 0 {
        return Err("preflight_processes_unavailable");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonutil::sort_keys;
    use std::process::Command;

    const TAILSCALE: &str = "/usr/local/bin/tailscale";
    const ROUTES: &str = "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#9 UCS utun12\n";
    const DNS: &str = "DNS configuration\nresolver #1\n  nameserver[0] : 192.0.2.53\n";
    const PREFS: &str = r#"{"ExitNodeID":"","ExitNodeIP":"100.64.0.2","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#;
    const CONFIG: &str = include_str!("../../../../examples/macos-daemon.json");

    const VPN: &str = r#"* (Disconnected) 12345678-1234-1234-1234-123456789ABC VPN (io.tailscale.ipn.macsys) "Tailscale"  [VPN:io.tailscale.ipn.macsys]"#;
    struct Fixture {
        vpn: &'static str,
        status: &'static str,
        routes: &'static str,
        dns: &'static str,
        ps: &'static str,
        prefs: &'static str,
    }

    impl Default for Fixture {
        fn default() -> Self {
            Self {
                vpn: VPN,
                status: r#"{"Peer":{"nodekey:abc":{"ID":"stable","ExitNodeOption":true,"TailscaleIPs":["fd7a:115c:a1e0::54","100.64.0.54"]}}}"#,
                routes: ROUTES,
                dns: DNS,
                ps: "42 /sbin/launchd\n",
                prefs: PREFS,
            }
        }
    }

    impl Host for Fixture {
        fn run(
            &mut self,
            argv: &[String],
        ) -> Result<(i32, String), super::super::trust::TakeoverError> {
            let args = argv.iter().map(String::as_str).collect::<Vec<_>>();
            let result = match args.as_slice() {
                ["/usr/sbin/netstat", "-rn", "-f", "inet"] => self.routes,
                ["/usr/sbin/scutil", "--dns"] => self.dns,
                ["/usr/sbin/scutil", "--nc", "list"] => self.vpn,
                ["/bin/ps", "-axo", "uid=,comm="] => self.ps,
                ["/bin/ps", "-axo", "pid=,comm="] => self.ps,
                [TAILSCALE, "debug", "prefs"] => self.prefs,
                [TAILSCALE, "status", "--json"] => self.status,
                ["/usr/sbin/scutil", "--proxy"] => "<dictionary> {\n HTTPEnable : 0\n }",
                ["/usr/sbin/networksetup", "-listallnetworkservices"] => "An asterisk (*) denotes that a network service is disabled.\nWi-Fi\n*Disabled\n",
                ["/usr/sbin/networksetup", "-getdnsservers", "Wi-Fi"] => "192.0.2.53\n",
                _ => panic!("not a preflight command: {argv:?}"),
            };
            Ok((0, result.to_string()))
        }
        fn mutate(&mut self, _: &[String]) -> Result<(), super::super::trust::TakeoverError> {
            panic!("preflight must not mutate")
        }
        fn sleep(&mut self, _: f64) {
            panic!("preflight must not sleep")
        }
        fn now(&self) -> f64 {
            0.0
        }
    }

    fn document() -> Json {
        parse_json(&CONFIG.replace(PLACEHOLDER, "100.64.0.2"), true).unwrap()
    }

    #[test]
    fn builtin_runtime_document_matches_python() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let py = "import json,sys;sys.path.insert(0,'scripts');import macos_prepare as p;profile=json.load(open('examples/macos-mihomo-coexist.experiment.json'));inputs=p.validate_inputs(json.loads(sys.argv[1]));print(json.dumps(p.build_mihomo_document(profile, inputs, geo_auto_update=sys.argv[2]=='true', tailscale_interface=sys.argv[3])))";
        for (server, port, geo, iface) in [
            ("100.64.0.2", 1080, true, "utun12"),
            ("fd7a:115c:a1e0::35", 65535, false, "utun39"),
        ] {
            let raw =
                format!(r#"{{"server":"{server}","port":{port},"proxy_name":"Exit.Proxy-1"}}"#);
            let input = parse_json(&raw, true).unwrap();
            let native = render(&Json::Null, inputs(&input).unwrap(), iface, geo).unwrap();
            let result = Command::new("python3")
                .arg("-c")
                .arg(py)
                .args([raw.as_str(), if geo { "true" } else { "false" }, iface])
                .current_dir(&fixture)
                .env("PYTHONDONTWRITEBYTECODE", "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let expected = parse_json(&String::from_utf8(result.stdout).unwrap(), true).unwrap();
            assert_eq!(sort_keys(&native), sort_keys(&expected));
        }
    }

    #[test]
    fn custom_runtime_document_matches_checked_python_profile() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let builtin = include_str!("../../../../examples/macos-mihomo-coexist.experiment.json");
        let profile = builtin
            .replace("NMD-EXIT", "SECOND-EXIT")
            .replace("203.0.113.20", "198.51.100.20")
            .replace(
                r#""GEOSITE,cn,DIRECT","#,
                r#""DOMAIN-SUFFIX,intranet.example,DIRECT","GEOSITE,cn,DIRECT","#,
            );
        let input = r#"{"server":"100.64.0.2","port":1080,"proxy_name":"VPS"}"#;
        let profile_json = parse_json(&profile, true).unwrap();
        let input_json = parse_json(input, true).unwrap();
        let native = render(&profile_json, inputs(&input_json).unwrap(), "utun8", false).unwrap();
        let script = r#"import json,sys
sys.path.insert(0,'scripts')
import macos_prepare as p
import macos_coexist as c
profile=json.loads(sys.argv[1])
assert not c.validate_experiment_profile(profile)
inputs=p.validate_inputs(json.loads(sys.argv[2]))
doc=p.build_mihomo_document(profile,inputs,geo_auto_update=False,tailscale_interface='utun8')
assert not p.validate_document(doc,profile['egress']['group'],tailscale_interface='utun8')
print(json.dumps(doc))
"#;
        let tested = Command::new("python3")
            .args(["-c", script, &profile, input])
            .current_dir(root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output()
            .unwrap();
        assert!(
            tested.status.success(),
            "{}",
            String::from_utf8_lossy(&tested.stderr)
        );
        let rendered = parse_json(&String::from_utf8(tested.stdout).unwrap(), true).unwrap();
        assert_eq!(sort_keys(&native), sort_keys(&rendered));
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires explicit Mihomo binary and offline geodata"]
    fn builtin_json_is_accepted_by_mihomo_in_a_network_denied_sandbox() {
        use std::fs;
        use std::os::unix::fs::DirBuilderExt;
        let executable = std::env::var_os("NMD_TEST_MIHOMO_BIN").expect("set NMD_TEST_MIHOMO_BIN");
        let assets = std::path::PathBuf::from(
            std::env::var_os("NMD_TEST_MIHOMO_GEO").expect("set NMD_TEST_MIHOMO_GEO"),
        );
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "nmd-mihomo-validation-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let _cleanup = Cleanup(root.clone());
        for name in ["Country.mmdb", "geosite.dat"] {
            assert!(assets.join(name).symlink_metadata().unwrap().is_file());
            fs::copy(assets.join(name), root.join(name)).unwrap();
        }
        let doc = document();
        let takeover = takeover_config(&doc).unwrap();
        let input = inputs(object_get(takeover, "inputs").unwrap()).unwrap();
        let rendered = render(&Json::Null, input, "utun12", false).unwrap();
        let config = root.join("config.yaml");
        fs::write(&config, crate::jsonutil::dumps(&rendered, Some(2)).unwrap()).unwrap();
        let validate = || {
            Command::new("/usr/bin/sandbox-exec")
                .arg("-p")
                .arg("(version 1) (allow default) (deny network*)")
                .arg(&executable)
                .arg("-d")
                .arg(&root)
                .arg("-t")
                .arg("-f")
                .arg(&config)
                .env_clear()
                .env("HOME", &root)
                .env("PATH", "/usr/bin:/bin")
                .output()
                .unwrap()
        };
        let valid = validate();
        assert!(
            valid.status.success(),
            "Mihomo validation failed: {}{}",
            String::from_utf8_lossy(&valid.stdout),
            String::from_utf8_lossy(&valid.stderr)
        );
        fs::write(&config, b"{\"tun\": [").unwrap();
        assert!(
            !validate().status.success(),
            "Mihomo accepted a malformed config"
        );
    }

    #[test]
    fn boot_connect_requires_valid_opt_in_and_real_inputs() {
        assert!(boot_endpoint(&document()).is_err());
        let enabled = CONFIG.replace("false", "true");
        assert!(boot_endpoint(&parse_json(&enabled, true).unwrap()).is_err());
        let valid = enabled.replace(PLACEHOLDER, "100.64.0.2");
        assert_eq!(
            boot_endpoint(&parse_json(&valid, true).unwrap()).unwrap(),
            "100.64.0.2:1080".parse().unwrap()
        );
        let ipv6 = valid
            .replace("100.64.0.2", "fd7a:115c:a1e0::9")
            .replace("1080", "3819");
        assert_eq!(
            boot_endpoint(&parse_json(&ipv6, true).unwrap()).unwrap(),
            "[fd7a:115c:a1e0::9]:3819".parse().unwrap()
        );
        let invalid = valid.replace("1080", "22");
        assert!(boot_endpoint(&parse_json(&invalid, true).unwrap()).is_err());
    }

    #[test]
    fn boot_can_connect_before_the_tailnet_interface_exists_only_after_login() {
        use super::super::boot::{observe, Readiness};
        let mut host = Fixture {
            routes: "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0",
            ps: "  501 /Applications/Tailscale.app/Contents/MacOS/Tailscale\n",
            ..Fixture::default()
        };
        for uid in [None, Some(0), Some(502)] {
            assert!(observe(&mut host, TAILSCALE, uid).is_err());
        }
        let Ok(Readiness::Disconnected(vpn)) = observe(&mut host, TAILSCALE, Some(501)) else {
            panic!("missing connection request");
        };
        assert_eq!(
            vpn.start_command(),
            [
                "/usr/sbin/scutil",
                "--nc",
                "start",
                "12345678-1234-1234-1234-123456789ABC"
            ]
        );
        host.routes = "Destination Gateway Flags Netif\n";
        assert!(observe(&mut host, TAILSCALE, Some(501)).is_err());
        host.routes = ROUTES;
        host.status = r#"{"BackendState":"Stopped"}"#;
        assert!(matches!(
            observe(&mut host, TAILSCALE, Some(501)),
            Ok(Readiness::Disconnected(_))
        ));
        host.status = r#"{"BackendState":"NeedsLogin"}"#;
        assert!(observe(&mut host, TAILSCALE, Some(501)).is_err());
        host.status = r#"{"BackendState":"Running","Self":{"Online":true}}"#;
        assert!(matches!(
            observe(&mut host, TAILSCALE, Some(501)),
            Ok(Readiness::Ready)
        ));
    }

    #[test]
    fn stopped_backend_with_a_connected_extension_needs_a_plain_up() {
        use super::super::boot::{observe, Readiness};
        let mut host = Fixture {
            routes: "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0",
            ps: "501 /Applications/Tailscale.app/Contents/MacOS/Tailscale\n",
            vpn: r#"* (Connected) 12345678-1234-1234-1234-123456789ABC VPN (io.tailscale.ipn.macsys) "Tailscale" [VPN:io.tailscale.ipn.macsys]"#,
            status: r#"{"BackendState":"Stopped","AuthURL":""}"#,
            prefs: r#"{"WantRunning":false,"LoggedOut":false}"#,
            ..Fixture::default()
        };
        for routes in [host.routes, ROUTES] {
            host.routes = routes;
            assert!(observe(&mut host, TAILSCALE, None).is_err());
            let Ok(Readiness::Disconnected(vpn)) = observe(&mut host, TAILSCALE, Some(501)) else {
                panic!("missed the stopped backend");
            };
            assert_eq!(vpn.start_command().as_slice(), &[TAILSCALE, "up"]);
            assert!(!super::super::allow::mutating_allowlisted(
                &[TAILSCALE, "up"],
                None
            ));
        }
        let stopped = host.status;
        for status in [
            r#"{"BackendState":"NeedsLogin"}"#,
            r#"{"BackendState":"Starting"}"#,
            r#"{"BackendState":"Stopped","AuthURL":"login-required"}"#,
            r#"{"BackendState":"Running","Self":{"Online":false}}"#,
            "bad json",
        ] {
            host.status = status;
            assert!(observe(&mut host, TAILSCALE, Some(501)).is_err());
        }
        host.status = stopped;
        for prefs in [
            r#"{"WantRunning":true,"LoggedOut":false}"#,
            r#"{"WantRunning":false,"LoggedOut":true}"#,
            r#"{"WantRunning":false}"#,
            r#"{"WantRunning":false,"LoggedOut":false,"LoggedOut":true}"#,
        ] {
            host.prefs = prefs;
            assert!(observe(&mut host, TAILSCALE, Some(501)).is_err());
        }
    }

    #[test]
    fn boot_needs_a_usable_route_and_online_tailscale_even_without_an_exit_id() {
        use super::super::boot::probe;
        let mut host = Fixture {
            status: r#"{"BackendState":"Running","Self":{"Online":true}}"#,
            ..Fixture::default()
        };
        for routes in [
            "Destination Gateway Flags Netif\n100.64/10 link#8 UCS utun8",
            "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0",
            "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#8 UCS en0",
        ] {
            host.routes = routes;
            assert!(probe(&mut host, TAILSCALE).is_err(), "unready routes {routes}");
        }
        host.routes = ROUTES;
        let online = host.status;
        for status in [
            "not json",
            r#"{"BackendState":"Starting","Self":{"Online":true}}"#,
            r#"{"BackendState":"Running","Self":{"Online":false}}"#,
            r#"{"BackendState":"Running","Self":{"Online":"true"}}"#,
            r#"{"BackendState":"Running"}"#,
            r#"{"BackendState":"Running","Self":{"Online":false,"Online":true}}"#,
        ] {
            host.status = status;
            assert!(probe(&mut host, TAILSCALE).is_err());
        }
        host.status = online;
        assert_eq!(probe(&mut host, TAILSCALE), Ok(()));
    }

    #[test]
    fn preflight_refuses_ambiguous_route_dirty_dns_live_mihomo_and_unknown_prefs() {
        let doc = document();
        for (mut fixture, expected) in [
            (Fixture { routes: "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#1 UCS utun1\n100.64/10 link#2 UCS utun2", ..Fixture::default() }, "tailnet_interface_unavailable"),
            (Fixture { dns: "DNS configuration\nresolver #1\n nameserver[0] : 198.18.0.2\n", ..Fixture::default() }, "preflight_dirty_dns"),
            (Fixture { dns: "success but no DNS observation", ..Fixture::default() }, "preflight_dns_unavailable"),
            (Fixture { ps: "9 /Applications/Mihomo/bin/mihomo\n", ..Fixture::default() }, "preflight_mihomo_running"),
            (Fixture { ps: "", ..Fixture::default() }, "preflight_processes_unavailable"),
            (Fixture { prefs: "{}", ..Fixture::default() }, "snapshot_prefs_unavailable"),
        ] {
            assert_eq!(preflight(&doc, &mut fixture, TAILSCALE), Err(expected));
        }
        assert!(preflight(&doc, &mut Fixture::default(), TAILSCALE).is_ok());
    }

    #[test]
    fn snapshot_pins_a_restorable_exit_and_captures_dns_without_writes() {
        let doc = document();
        let mut host = Fixture {
            prefs: r#"{"ExitNodeID":"stable","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#,
            ..Fixture::default()
        };
        let plan = preflight(&doc, &mut host, TAILSCALE).unwrap();
        let tail = object_get(&plan.snapshot, "tailscale").unwrap();
        assert_eq!(
            object_get(tail, "exit_node_cli").and_then(Json::as_str),
            Some("100.64.0.54")
        );
        let dns = object_get(&plan.snapshot, "dns").unwrap();
        let services = object_get(dns, "services")
            .and_then(Json::as_array)
            .unwrap();
        assert_eq!(services.len(), 1);
        assert_eq!(
            object_get(&services[0], "dnsservers"),
            Some(&words(&["192.0.2.53"]))
        );
        host.prefs = r#"{"ExitNodeID":"someone-else","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#;
        assert_eq!(
            preflight(&doc, &mut host, TAILSCALE).err(),
            Some("snapshot_exit_unrestorable")
        );
    }

    #[test]
    fn unsupported_profile_and_invalid_inputs_fail_closed() {
        let placeholder = parse_json(CONFIG, true).unwrap();
        assert_eq!(
            preflight(&placeholder, &mut Fixture::default(), TAILSCALE),
            Err("placeholder_inputs")
        );
        let custom = parse_json(
            &CONFIG
                .replace(PLACEHOLDER, "100.64.0.2")
                .replace(r#""profile": null"#, r#""profile": {"rules":[]}"#),
            true,
        )
        .unwrap();
        assert_eq!(
            preflight(&custom, &mut Fixture::default(), TAILSCALE),
            Err("invalid_profile")
        );
        for (server, port, name, error) in [
            ("192.0.2.1", "1080", "VPS", "invalid_server"),
            ("fd7a:115c:a1e1::2", "1080", "VPS", "invalid_server"),
            ("100.64.0.2", "22", "VPS", "ssh_port_not_allowed"),
            ("100.64.0.2", "true", "VPS", "invalid_port"),
            (
                "100.64.0.2",
                "1080",
                "Tailscale-Direct",
                "invalid_proxy_name",
            ),
            (
                PLACEHOLDER,
                "8000",
                "VPS",
                "placeholder_server_requires_placeholder_port",
            ),
        ] {
            let doc = parse_json(
                &format!(r#"{{"server":"{server}","port":{port},"proxy_name":"{name}"}}"#),
                true,
            )
            .unwrap();
            assert_eq!(inputs(&doc).err(), Some(error));
        }
    }
}
