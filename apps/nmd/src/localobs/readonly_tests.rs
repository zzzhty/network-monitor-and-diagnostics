use super::*;
use crate::jsonutil::dumps;
struct Fixture;
impl Host for Fixture {
    fn tailscale(&self) -> Option<&'static str> {
        Some("/usr/local/bin/tailscale")
    }
    fn read(&self, a: &[&str]) -> Reading {
        let value = match a[1..] {
                ["-rn","-f","inet"]=>"Destination Gateway Flags Netif\ndefault x UG en0\n100.64/10 x UG utun9",
                ["--dns"]=>"resolver #1\nnameserver[0] : 100.100.100.100\nnameserver[1] : 198.18.0.2",
                ["--proxy"]=>"HTTPEnable : 1\nHTTPProxy : 127.0.0.1\nHTTPPort : 8888\nExceptionsList : <array> {\n0 : secret.example\n}",
                ["-listallnetworkservices"]=>"Wi-Fi\n*Inactive\n-bad",
                ["-getwebproxy","Wi-Fi"]=>"Enabled: No",
                ["-getsecurewebproxy","Wi-Fi"]=>"Enabled: No\nServer: 127.0.0.1\nPort: 9999",
                ["-getsocksfirewallproxy","Wi-Fi"]=>"Enabled: Yes\nServer: secret.example\nPort: 1234",
                ["status","--json"]=>r#"{"BackendState":"Running","Self":{"Online":true},"Peer":{"secret":{"Online":true}}}"#,
                _=>panic!("unexpected command {a:?}")
        };
        Ok(value.into())
    }
    fn tcp(&self, addr: SocketAddr, seconds: u64) -> (&'static str, i64) {
        assert!(matches!(
            (addr.to_string().as_str(), seconds),
            ("127.0.0.1:8888", 1) | ("100.64.0.5:1080", 2)
        ));
        ("refused", 12)
    }
}
#[test]
fn observed_dead_proxy_is_not_cleared_by_healthy_tailscale() {
    let settings = parse_json(
        r#"{"enabled":true,"vps":{"host":"100.64.0.5","port":1080}}"#,
        true,
    )
    .unwrap();
    let report = observe(&settings, &Fixture);
    let field = |name| object_get(&report, name).unwrap();
    assert_eq!(field("dead_proxy_blocks_health_claim"), &Json::Bool(true));
    for (section, key, value) in [
        ("routes", "tailnet_interface", "utun9"),
        ("tailscale", "availability", "healthy"),
        ("system_proxy", "effect", "system_proxy_clients_blocked"),
        ("vps_tcp", "status", "refused"),
    ] {
        assert_eq!(
            object_get(field(section), key).and_then(Json::as_str),
            Some(value)
        );
    }
    assert_eq!(
        object_get(field("dns"), "native_tun_resolver_present"),
        Some(&Json::Bool(true))
    );
    let output = dumps(&report, None).unwrap();
    assert!(
        output.contains("127.0.0.1:9999")
            && !output.contains("secret")
            && !output.contains("100.64.0.5")
    );
}

#[test]
fn scoped_ipv6_nameservers_are_counted_without_exporting_interface_or_dns_addresses() {
    let report = dns(Ok(
        "resolver #1\nnameserver[0] : fe80::1%en7\nnameserver[1] : 100.100.100.100".into(),
    ));
    assert_eq!(field(&report, "status"), Some("observed"));
    assert_eq!(object_get(&report, "nameserver_count"), Some(&Int(2)));
    assert!(!dumps(&report, None).unwrap().contains("en7"));
    for value in ["fe80::1%", "192.0.2.1%en7", "fe80::1%en7%en2"] {
        let broken = dns(Ok(format!("nameserver[0] : {value}")));
        assert_eq!(field(&broken, "reason"), Some("non_ip_nameserver"));
    }
}
#[test]
fn longest_ip_match_is_family_specific_and_equal_routes_are_ambiguous() {
    let v4 = || {
        Ok("Destination Gateway Flags Netif\ndefault x UG en0\n100.64/10 x UG utun5\n100.64.0.7 x UG utun7".into())
    };
    let report = routes::observe(v4(), None, Some("100.64.0.7".parse().unwrap()));
    assert_eq!(field(&report, "tailnet_interface"), Some("utun7"));
    let v6=Ok("Destination Gateway Flags Netif\ndefault x UG en1\nfd7a:115c:a1e0::/48 x UG utun2\nfd7a:115c:a1e0::/48 x UG utun3".into());
    let report = routes::observe(v4(), Some(v6), Some("fd7a:115c:a1e0::9".parse().unwrap()));
    assert_eq!(field(&report, "reason"), Some("ambiguous_route"));
    assert_eq!(
        object_get(&report, "default_interfaces"),
        Some(&strings(["en0"]))
    );
}

#[test]
fn missing_and_truncated_status_never_report_healthy_or_echo_peers() {
    let raw = format!(
        r#"{{"BackendState":"Running","Peer":{{"secret":{{"HostName":"{}"}}}},"Self":{{"Online":true}}}}"#,
        "x".repeat(4096)
    );
    let good = summary(Ok(raw.clone()));
    assert_eq!(field(&good, "availability"), Some("healthy"));
    assert!(!dumps(&good, None).unwrap().contains("secret"));
    for input in [
        Ok(raw[..2000].into()),
        Err("output_too_large"),
        Err("timeout"),
        Ok("{}".into()),
    ] {
        assert!(matches!(
            field(&summary(input), "availability"),
            Some("unknown" | "unavailable")
        ));
    }
}
