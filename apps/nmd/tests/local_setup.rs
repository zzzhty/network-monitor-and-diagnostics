//! Exercise the actual Bash entry points with isolated files and recorded services.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn tool(path: &Path, script: &str) {
    fs::write(path, format!("#!/bin/bash\nset -eu\n{script}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

struct Fixture(TempDir);
impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("bin")).unwrap();
        for name in [
            "sudo",
            "systemctl",
            "tailscale",
            "curl",
            "ping",
            "ip",
            "resolvectl",
            "dpkg",
            "journalctl",
        ] {
            tool(
                &root.join("bin").join(name),
                r#"echo "UNEXPECTED_SIDE_EFFECT $0" >&2; exit 99"#,
            );
        }
        Self(tmp)
    }
    fn root(&self) -> &Path {
        self.0.path()
    }
    fn bash(&self, script: &str) -> Command {
        let mut cmd = Command::new("/bin/bash");
        cmd.current_dir(self.root())
            .env_clear()
            .env("HOME", self.root())
            .env("TMPDIR", self.root())
            .env(
                "PATH",
                format!(
                    "{}/bin:/usr/bin:/bin:/usr/sbin:/sbin",
                    self.root().display()
                ),
            )
            .env("NMD_SOURCES_DIR", self.root().join("sources"))
            .env("NMD_LOCAL_ENV", self.root().join("local.env"))
            .env("ENTRY", repo().join("local-setup.sh"))
            .env("CLI", env!("CARGO_BIN_EXE_nmd"))
            .args(["-c", script]);
        cmd
    }
    fn setup(&self, body: &str, expected: i32) -> String {
        let out = self
            .bash(&format!("source \"$ENTRY\"\n{body}"))
            .output()
            .unwrap();
        check(&out, expected);
        String::from_utf8(out.stderr).unwrap()
    }
    fn manager(
        &self,
        cmd: &str,
        active: bool,
        overrides: &str,
        expected: i32,
    ) -> (String, Vec<String>) {
        tool(&self.root().join("mihomo"), "exit 0");
        let mut shell = self.bash(&format!(
            r#"
source "$ENTRY"
# macOS has no systemd deployment. Exercise the same read-only parser
# using the binary under test, without making a privileged backend available.
if [[ $OSTYPE == darwin* && $EUID != 0 ]]; then native_backend() {{ echo "$CLI"; }}; fi
VPS_TS_IP=100.64.0.2
CONFIG_DIR="$HOME/config"
MIHOMO="$HOME/mihomo"
: > "$HOME/events"
record() {{ echo "$*" >> "$HOME/events"; }}
require_root() {{ :; }}
check_source() {{ record validate-source; }}
check_installed() {{ record validate-installed; }}
deploy_files() {{ record deploy; }}
wait_running() {{ record ready; }}
tailscale() {{
  record "tailscale $*"
  if [[ $1 == debug ]]; then echo '{{"ExitNodeID":"","ExitNodeIP":""}}'; fi
}}
systemctl() {{
  record "systemctl $*"
  if [[ $1 == is-active ]]; then return "$ACTIVE"; fi
}}
resolvectl() {{ record "resolvectl $*"; }}
ip() {{ record "ip $*"; return 1; }}
tailscale_checks() {{ record probes; }}
{overrides}
main "$1"
"#
        ));
        let out = shell
            .args(["fixture", cmd])
            .env("ACTIVE", if active { "0" } else { "3" })
            .output()
            .unwrap();
        check(&out, expected);
        let events = fs::read_to_string(self.root().join("events")).unwrap();
        (
            String::from_utf8(out.stdout).unwrap(),
            events.lines().map(String::from).collect(),
        )
    }
}

fn check(out: &Output, code: i32) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(
        !err.contains("UNEXPECTED_SIDE_EFFECT") && !err.contains("unbound variable"),
        "{err}"
    );
}

#[test]
fn failed_download_preserves_all_assets_and_architecture_selects_the_package() {
    for (machine, arch, fail) in [("x86_64", "amd64", true), ("aarch64", "arm64", false)] {
        let f = Fixture::new();
        let dir = f.root();
        fs::copy(repo().join("fetch-assets.sh"), dir.join("fetch-assets.sh")).unwrap();
        tool(&dir.join("bin/uname"), &format!("echo {machine}"));
        tool(
            &dir.join("bin/curl"),
            r#"
url=${!#}
echo "$url" >> "$HOME/urls"
if [[ $url == */releases/latest ]]; then echo '{"tag_name":"v9.9.9"}'; exit 0; fi
while [[ $1 != -o ]]; do shift; done
printf downloaded > "$2"
if [[ $FAIL == yes && $2 == */GeoSite.dat ]]; then exit 22; fi
"#,
        );
        let assets = ["mihomo.deb", "geoip.metadb", "GeoSite.dat"];
        for name in assets {
            fs::write(dir.join(name), "previous").unwrap();
        }
        let out = f
            .bash("bash ./fetch-assets.sh")
            .env("FAIL", if fail { "yes" } else { "no" })
            .output()
            .unwrap();
        check(&out, if fail { 22 } else { 0 });
        let urls = fs::read_to_string(dir.join("urls")).unwrap();
        assert!(urls.contains("repos/MetaCubeX/mihomo/releases/latest"));
        assert!(urls.contains(&format!("mihomo-linux-{arch}-v9.9.9.deb")));
        for script in ["fetch-assets.sh", "vps-setup.sh"] {
            assert!(!fs::read_to_string(repo().join(script))
                .unwrap()
                .contains("VER=v"));
        }
        for name in assets {
            assert_eq!(
                fs::read_to_string(dir.join(name)).unwrap(),
                if fail { "previous" } else { "downloaded" }
            );
        }
        assert!(fs::read_dir(dir).unwrap().all(|p| !p
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".assets.")));
    }
}

#[test]
fn local_overrides_are_literal_data_even_for_help() {
    let f = Fixture::new();
    let env = f.root().join("local.env");
    for payload in [
        "touch executed",
        "NMD_VPS_PUB=$(touch executed)",
        "NMD_VPS_TS_IP=$(touch executed)",
        "NMD_VPS_PUB=1.2.3.4; touch executed",
    ] {
        fs::write(&env, format!("{payload}\n")).unwrap();
        f.setup("main help", 2);
        assert!(!f.root().join("executed").exists());
    }
    for literal in ["1.2.3.4", "'1.2.3.4'", "\"1.2.3.4\""] {
        fs::write(&env, format!("# data\nNMD_VPS_PUB={literal}\n")).unwrap();
        f.setup("main help; [[ $VPS_PUB == 1.2.3.4 ]]", 0);
    }
}

#[test]
fn legacy_endpoint_is_required_before_sudo_but_optional_for_help_and_sources() {
    let f = Fixture::new();
    for cmd in ["verify", "setup", "apply", "deploy", "test-stop"] {
        assert!(f.setup(&format!("main {cmd}"), 2).contains("NMD_VPS_TS_IP"));
    }
    for cmd in ["cutover", "rollback"] {
        let out = f
            .bash("source \"$ENTRY\"; require_root() { exit 99; }; main \"$1\"")
            .args(["fixture", cmd])
            .env("NMD_VPS_TS_IP", "100.64.0.2")
            .env("NMD_VPS_PUB", "198.18.0.2")
            .output()
            .unwrap();
        check(&out, 2);
        assert!(String::from_utf8_lossy(&out.stderr).contains("未知命令"));
    }
    f.setup("main help", 0);
    fs::create_dir(f.root().join("sources")).unwrap();
    fs::write(f.root().join("sources/sources.json"), "{}").unwrap();
    f.setup("require_legacy_endpoint", 0);
}

#[test]
fn render_replaces_both_endpoints_or_leaves_no_partial_output() {
    let f = Fixture::new();
    fs::write(
        f.root().join("local.env"),
        "NMD_VPS_TS_IP=100.64.0.2\nNMD_VPS_PUB=198.18.0.2\n",
    )
    .unwrap();
    f.setup("render_config rendered.yaml", 0);
    let text = fs::read_to_string(f.root().join("rendered.yaml")).unwrap();
    assert!(text.contains("server: 100.64.0.2") && text.contains("198.18.0.2/32"));
    assert!(!text.contains("203.0.113.20") && !text.contains("203.0.113.10"));
    fs::write(
        f.root().join("config.yaml"),
        "# 203.0.113.20\nrules:\n  - IP-CIDR,203.0.113.10/32,DIRECT\n",
    )
    .unwrap();
    let out = f
        .bash("source \"$ENTRY\"; SETUP_DIR=$HOME; render_config invalid.yaml")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(fs::read(f.root().join("invalid.yaml")).unwrap().len(), 0);
}

#[test]
fn service_actions_preserve_tailscale_autostart_and_flush_only_after_stop() {
    let f = Fixture::new();
    for cmd in ["start", "stop", "restart"] {
        let (_, events) = f.manager(cmd, false, "", 0);
        assert!(events.contains(&format!("systemctl {cmd} mihomo")));
        for event in &events {
            assert!(![
                "tailscale set",
                "tailscaled",
                "systemctl enable",
                "systemctl disable"
            ]
            .iter()
            .any(|v| event.contains(v)));
        }
        if cmd == "stop" {
            assert_eq!(
                &events[..2],
                ["systemctl stop mihomo", "resolvectl flush-caches"]
            );
        }
    }
    let (_, events) = f.manager(
        "stop",
        true,
        "systemctl() { record \"systemctl $*\"; return 42; }",
        42,
    );
    assert_eq!(events, ["systemctl stop mihomo"]);
    let (out, events) = f.manager(
        "stop",
        false,
        "resolvectl() { record \"resolvectl $*\"; return 42; }",
        42,
    );
    assert_eq!(events, ["systemctl stop mihomo", "resolvectl flush-caches"]);
    assert!(!out.contains("mihomo 已停止"));
}

#[test]
fn apply_preserves_running_state_and_obeys_failure_boundaries() {
    let f = Fixture::new();
    for active in [false, true] {
        let (out, events) = f.manager("apply", active, "", 0);
        assert_eq!(
            out,
            format!(
                "配置已部署；原运行状态={}（1=运行，0=停止）。\n",
                u8::from(active)
            )
        );
        assert_eq!(events[0], "validate-source");
        assert!(events.iter().any(|v| v == "deploy"));
        assert!(events
            .iter()
            .any(|v| v == "tailscale set --accept-dns=true"));
        assert_eq!(
            events.iter().any(|v| v == "systemctl restart mihomo"),
            active
        );
        assert!(!events.iter().any(|v| v == "systemctl start mihomo"));
    }
    let (_, events) = f.manager(
        "apply",
        true,
        "check_source() { record invalid; return 42; }",
        42,
    );
    assert_eq!(events, ["invalid"]);
    let (_, events) = f.manager(
        "apply",
        true,
        "resolvectl() { record failed-dns; return 42; }",
        42,
    );
    assert!(!events.iter().any(|v| v == "systemctl restart mihomo"));
}

#[test]
fn exit_node_blocks_start_and_apply_before_writes() {
    for cmd in ["start", "apply"] {
        let (_, events) = Fixture::new().manager(
            cmd,
            true,
            r#"tailscale() { record "tailscale $*"; echo '{"ExitNodeID":"selected"}'; }"#,
            1,
        );
        assert!(events.iter().any(|v| v == "tailscale debug prefs"));
        assert!(!events
            .iter()
            .any(|v| v == "deploy" || v.starts_with("systemctl start")));
    }
}

#[test]
fn probe_failure_restores_previously_active_service() {
    for active in [true, false] {
        let (_, events) = Fixture::new().manager(
            "test-stop",
            active,
            r#"
count=0
systemctl() {
  record "systemctl $*"
  if [[ $1 == is-active ]]; then
    count=$((count + 1))
    if (( count == 1 )); then return "$ACTIVE"; fi
    return 3
  fi
}
tailscale_checks() { record probes-failed; return 42; }
"#,
            42,
        );
        assert!(events.iter().any(|v| v == "probes-failed"));
        assert_eq!(events.iter().any(|v| v == "systemctl start mihomo"), active);
    }
}

#[test]
fn unknown_commands_and_sudo_failures_propagate() {
    let f = Fixture::new();
    let out = f.bash("exec \"$CLI\" typo").output().unwrap();
    let linux = cfg!(target_os = "linux");
    check(&out, if linux { 2 } else { 1 });
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err.contains("未知命令"), linux);
    if !linux {
        assert!(err.contains("仅支持 Linux"));
    }
    tool(
        &f.root().join("bin/sudo"),
        r#"printf '%s\n' "$@" >&2; exit 42"#,
    );
    let out = f.bash("exec bash \"$ENTRY\" stop").output().unwrap();
    check(&out, 42);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!(
            "--\nbash\n{}\nstop\n",
            repo().join("local-setup.sh").display()
        )
    );
}

#[test]
fn help_distinguishes_code_config_core_and_geo_updates() {
    let f = Fixture::new();
    let out = f.bash("exec bash \"$ENTRY\" help").output().unwrap();
    check(&out, 0);
    let setup = String::from_utf8(out.stdout).unwrap();
    for phrase in [
        "不更换已有的 /usr/bin/mihomo",
        "自动执行 geo-update",
        "nmd geo-update",
    ] {
        assert!(setup.contains(phrase));
    }
    assert!(!setup.contains("vps-setup geo"));
    let prefix = include_str!("../src/text/linux_help_prefix.txt");
    if cfg!(target_os = "linux") {
        let out = f.bash("exec \"$CLI\" help").output().unwrap();
        check(&out, 0);
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("{prefix}{setup}")
        );
    }
    for phrase in [
        "mihomo-update 结束时会再跑 geo-update",
        "然后自动执行 geo-update",
        "只快进这份管理安装里的代码",
        "已有 /usr/bin/mihomo 时不替换它",
        "不必 apply",
        "家里的 nmd 不登录 VPS",
        "NMD_MIHOMO_VERSION=vX.Y.Z",
    ] {
        assert!(prefix.contains(phrase), "{phrase}");
    }
}

#[test]
fn bootstrap_dns_checks_each_host_and_fails_on_empty_mixed_or_failed_answers() {
    let f = Fixture::new();
    tool(
        &f.root().join("bin/timeout"),
        r#"[[ $1 == 4 ]]; shift; exec "$@""#,
    );
    tool(
        &f.root().join("bin/dig"),
        r#"
[[ "$*" == "@127.0.0.1 -p 15353 +short +time=2 +tries=1 $7 A" ]]
echo cname.example.
case "$MODE:$7" in
  empty:log.*) exit 0 ;;
  mixed:controlplane.*) echo 198.19.255.255 ;;
  failed:login.*) echo 192.0.2.10; exit 9 ;;
esac
echo 192.0.2.10
"#,
    );
    for mode in ["pass", "mixed", "empty", "failed"] {
        let out = f
            .bash("exec \"$CLI\" --nmd-tailscale dns 15353")
            .env("MODE", mode)
            .output()
            .unwrap();
        check(&out, i32::from(mode != "pass"));
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(text.lines().count(), 4, "{text}");
        for host in ["login", "controlplane", "log", "derp1"] {
            assert!(text.contains(&format!("{host}.tailscale.com ")));
        }
        assert_eq!(
            text.matches("FAIL DNS:").count(),
            usize::from(mode != "pass")
        );
    }
    for invalid in ["0", "-1", "65536", "abc"] {
        let out = f
            .bash("exec \"$CLI\" --nmd-tailscale dns \"$1\"")
            .args(["test", invalid])
            .output()
            .unwrap();
        check(&out, 2);
    }
}
