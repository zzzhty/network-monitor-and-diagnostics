//! Restore a pinned snapshot, or refuse to touch the exit node.
//!
//! `198.18` still present means `rollback_blocked_dirty_dns` and no
//! mutation. A global resolver set that does not match stays
//! `rollback_incomplete`. This does not claim that a same-second restore
//! on a real Mac, or sleep/wake, has been verified.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::net::IpAddr;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

use crate::jsonutil::{object_get, parse_json, Json};

use super::allow::{
    cli_exit_token_allowed, mutating_allowlisted, service_name_ok, FLUSH_CACHE, RELOAD_MDNS,
};
use super::dns::{
    global_nameserver_set, parse_dnsservers, parse_scutil_dns, DnsParse, SCOPE_CLASSIFICATION,
};
use super::trust::{assert_private_ancestors, default_aliases, RealFs, TakeoverError};

pub(super) mod wifi;

const CLEANUP_TIMEOUT_SECONDS: f64 = 15.0;
const RESOLVER_MATCH_SECONDS: f64 = 15.0;
const PIN_FILE: &str = "rollback-pin.json";
const ENGAGED_FILE: &str = "rollback-engaged";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollbackFailure {
    pub step: String,
    pub error: String,
    pub expected: Option<Vec<String>>,
    pub observed: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollbackReport {
    pub result: String,
    pub steps: Vec<String>,
    pub snapshot: String,
    pub failures: Vec<RollbackFailure>,
}

/// Bounded, nonsensitive summary for the daemon session and read-only IPC.
pub(super) struct Outcome {
    pub result: String,
    pub checks: Vec<String>,
}

impl From<&str> for Outcome {
    fn from(result: &str) -> Self {
        Self {
            result: result.into(),
            checks: Vec::new(),
        }
    }
}

impl From<RollbackReport> for Outcome {
    fn from(report: RollbackReport) -> Self {
        // Do not expose service names, resolver addresses, or raw command output.
        let mut checks = BTreeSet::new();
        for step in &report.steps {
            let code = match step.as_str() {
                "prefs_unreadable"
                | "prefs_unavailable_in_snapshot"
                | "exit_node_unrestorable"
                | "scutil_198_18_leftover"
                | "owner_untrusted"
                | "owner_invalid"
                | "owner_unconfirmed"
                | "owner_signal_failed"
                | "owner_stop_pending" => Some(step.as_str()),
                step if step.ends_with(":failed")
                    && !report.failures.iter().any(|failure| {
                        failure.step == step
                            || step.strip_suffix(":failed") == Some(failure.step.as_str())
                    }) =>
                {
                    Some("service_dns_restore_or_readback_failed")
                }
                _ => None,
            };
            if let Some(code) = code {
                checks.insert(code.to_owned());
            }
        }
        checks.extend(report.failures.into_iter().map(|failure| failure.error));
        Self {
            result: report.result,
            checks: checks.into_iter().collect(),
        }
    }
}

pub trait Host {
    fn run(&mut self, argv: &[String]) -> Result<(i32, String), TakeoverError>;
    fn mutate(&mut self, argv: &[String]) -> Result<(), TakeoverError>;
    fn sleep(&mut self, seconds: f64);
    fn now(&self) -> f64;
    fn signal_owned_session(&mut self, _pid: i32, _signal: i32) -> Result<(), TakeoverError> {
        Err(TakeoverError::new("owner_signal_unavailable"))
    }
}

struct LockGuard {
    file: File,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        unsafe {
            libc::flock(self.file.as_raw_fd(), libc::LOCK_UN);
        }
    }
}

fn lock_state(state: &Path) -> Result<LockGuard, TakeoverError> {
    let path = state.join("rollback.lock");
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
        .map_err(|_| TakeoverError::new("path_unusable"))?;
    let meta = file
        .metadata()
        .map_err(|_| TakeoverError::new("path_unusable"))?;
    if !owned_regular(&meta) {
        return Err(TakeoverError::new("rollback_lock_untrusted"));
    }
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) };
    if rc != 0 {
        return Err(TakeoverError::new("path_unusable"));
    }
    Ok(LockGuard { file })
}

pub(super) fn snapshot_name_ok(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("pre-start-") else {
        return false;
    };
    let Some(rest) = rest.strip_suffix("Z.json") else {
        return false;
    };
    let Some((date, time)) = rest.split_once('T') else {
        return false;
    };
    date.len() == 8
        && time.len() == 6
        && date.bytes().all(|byte| byte.is_ascii_digit())
        && time.bytes().all(|byte| byte.is_ascii_digit())
}

pub(super) fn owned_regular(meta: &fs::Metadata) -> bool {
    meta.is_file()
        && meta.uid() == unsafe { libc::geteuid() }
        && meta.nlink() == 1
        && meta.mode() & 0o022 == 0
}

pub(super) fn read_limited(path: &Path, limit: usize) -> Result<String, TakeoverError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| TakeoverError::new("snapshot_unreadable"))?;
    let meta = file
        .metadata()
        .map_err(|_| TakeoverError::new("snapshot_unreadable"))?;
    if !owned_regular(&meta) || meta.len() > limit as u64 {
        return Err(TakeoverError::new("snapshot_unreadable"));
    }
    let mut buf = String::new();
    file.take(limit as u64 + 1)
        .read_to_string(&mut buf)
        .map_err(|_| TakeoverError::new("snapshot_unreadable"))?;
    if buf.len() > limit {
        return Err(TakeoverError::new("snapshot_unreadable"));
    }
    Ok(buf)
}

pub(super) fn read_pin(state: &Path) -> Result<String, TakeoverError> {
    let path = state.join(PIN_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(TakeoverError::new("rollback_pin_missing"));
        }
        Err(_) => return Err(TakeoverError::new("pin_unreadable")),
    };
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(TakeoverError::new("pin_untrusted"));
    }
    let text = read_limited(&path, 4096).map_err(|_| TakeoverError::new("pin_untrusted"))?;
    let document = parse_json(&text, false).map_err(|_| TakeoverError::new("pin_untrusted"))?;
    let name = object_get(&document, "snapshot")
        .and_then(Json::as_str)
        .ok_or_else(|| TakeoverError::new("pin_untrusted"))?;
    if !snapshot_name_ok(name) {
        return Err(TakeoverError::new("pin_untrusted"));
    }
    Ok(name.to_string())
}

fn select_snapshot(state: &Path, name: &str) -> Result<PathBuf, TakeoverError> {
    if !snapshot_name_ok(name) {
        return Err(TakeoverError::new("invalid_snapshot_name"));
    }
    let path = state.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => Ok(path),
        Ok(_) => Err(TakeoverError::new("snapshot_missing")),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            Err(TakeoverError::new("snapshot_missing"))
        }
        Err(_) => Err(TakeoverError::new("snapshot_unreadable")),
    }
}

pub(super) fn check_named_snapshot(state: &Path, name: &str) -> Result<Json, TakeoverError> {
    load_snapshot(&select_snapshot(state, name)?)
}

fn load_snapshot(path: &Path) -> Result<Json, TakeoverError> {
    let text = read_limited(path, 1_048_576)?;
    let document =
        parse_json(&text, false).map_err(|_| TakeoverError::new("snapshot_unreadable"))?;
    let tailscale = object_get(&document, "tailscale")
        .ok_or_else(|| TakeoverError::new("snapshot_unreadable"))?;
    let dns =
        object_get(&document, "dns").ok_or_else(|| TakeoverError::new("snapshot_unreadable"))?;
    if tailscale.as_object().is_none() || dns.as_object().is_none() {
        return Err(TakeoverError::new("snapshot_unreadable"));
    }
    if object_get(dns, "services")
        .and_then(Json::as_array)
        .is_none()
    {
        return Err(TakeoverError::new("snapshot_unreadable"));
    }
    Ok(document)
}

fn scutil_has_no_198_18(host: &mut dyn Host) -> bool {
    let stop_at = host.now() + CLEANUP_TIMEOUT_SECONDS;
    loop {
        let confirmed = match host.run(&["/usr/sbin/scutil".into(), "--dns".into()]) {
            Ok((code, text)) => parse_scutil_dns(code, &text).has_198_18,
            Err(_) => None,
        };
        if confirmed == Some(false) {
            return true;
        }
        if host.now() >= stop_at {
            return false;
        }
        host.sleep(1.0);
    }
}

fn json_bool(value: &Json) -> Option<bool> {
    match value {
        Json::Bool(item) => Some(*item),
        _ => None,
    }
}

fn nonempty(value: Option<&Json>) -> Option<String> {
    let text = value?.as_str()?.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn ip_text(value: Option<&Json>) -> Option<String> {
    let text = nonempty(value)?;
    text.parse::<IpAddr>().ok().map(|addr| addr.to_string())
}

fn exit_identity(prefs: &Json) -> (Option<String>, Option<String>) {
    if prefs.as_object().is_none() {
        return (None, None);
    }
    (
        nonempty(object_get(prefs, "ExitNodeID")),
        ip_text(object_get(prefs, "ExitNodeIP")),
    )
}

fn exits_match(want: &Json, have: &Json) -> bool {
    let (want_id, want_ip) = exit_identity(want);
    let (have_id, have_ip) = exit_identity(have);
    if want_id.is_some() && have_id.is_some() {
        return want_id == have_id;
    }
    if want_ip.is_some() && have_ip.is_some() {
        return want_ip == have_ip;
    }
    want_id.is_none() && want_ip.is_none() && have_id.is_none() && have_ip.is_none()
}

pub(super) fn parse_prefs(code: i32, text: &str) -> Json {
    if code != 0 {
        return Json::object([
            ("status", Json::String("unavailable".into())),
            ("reason", Json::String("command_failed".into())),
        ]);
    }
    let Ok(document) = parse_json(text, false) else {
        return Json::object([
            ("status", Json::String("unavailable".into())),
            ("reason", Json::String("invalid_json".into())),
        ]);
    };
    if document.as_object().is_none() {
        return Json::object([
            ("status", Json::String("unavailable".into())),
            ("reason", Json::String("invalid_json".into())),
        ]);
    }
    if object_get(&document, "ExitNodeID").is_none()
        && object_get(&document, "ExitNodeIP").is_none()
    {
        return Json::object([
            ("status", Json::String("unavailable".into())),
            ("reason", Json::String("missing_exit_node_fields".into())),
        ]);
    }
    let mut pairs = vec![
        ("status".to_string(), Json::String("observed".into())),
        ("reason".to_string(), Json::Null),
    ];
    for key in [
        "ExitNodeID",
        "ExitNodeIP",
        "CorpDNS",
        "RouteAll",
        "ExitNodeAllowLANAccess",
        "WantRunning",
    ] {
        if let Some(value) = object_get(&document, key) {
            pairs.push((key.to_string(), value.clone()));
        }
    }
    Json::Object(pairs)
}

fn exit_set_argv(tailscale: &str, value: &str) -> Option<Vec<String>> {
    let flag = format!("--exit-node={value}");
    let argv = vec![tailscale.to_string(), "set".into(), flag];
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    if mutating_allowlisted(&refs, None) {
        Some(argv)
    } else {
        None
    }
}

fn apply_mutation(
    host: &mut dyn Host,
    argv: &[String],
    steps: &mut Vec<String>,
    failures: &mut Vec<RollbackFailure>,
    ok_step: &str,
    fail_step: &str,
) {
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    if !mutating_allowlisted(&refs, None) {
        steps.push(fail_step.to_string());
        failures.push(RollbackFailure {
            step: fail_step.to_string(),
            error: "mutation_not_allowlisted".into(),
            expected: None,
            observed: None,
        });
        return;
    }
    match host.mutate(argv) {
        Ok(()) => steps.push(ok_step.to_string()),
        Err(err) => {
            steps.push(fail_step.to_string());
            failures.push(RollbackFailure {
                step: fail_step.to_string(),
                error: err.code,
                expected: None,
                observed: None,
            });
        }
    }
}

fn restore_tailscale(
    prefs: &Json,
    tailscale: &str,
    host: &mut dyn Host,
    exit_node_cli: Option<&str>,
) -> (Vec<String>, Vec<RollbackFailure>) {
    let mut steps = Vec::new();
    let mut failures = Vec::new();
    if prefs.as_object().is_none()
        || object_get(prefs, "status").and_then(Json::as_str) != Some("observed")
    {
        return (vec!["prefs_unavailable_in_snapshot".into()], failures);
    }
    let current = match host.run(&[tailscale.to_string(), "debug".into(), "prefs".into()]) {
        Err(err) => {
            return (
                vec!["prefs_unreadable".into()],
                vec![RollbackFailure {
                    step: "prefs".into(),
                    error: err.code,
                    expected: None,
                    observed: None,
                }],
            );
        }
        Ok((code, text)) => parse_prefs(code, &text),
    };
    if object_get(&current, "status").and_then(Json::as_str) != Some("observed") {
        let reason = object_get(&current, "reason")
            .and_then(Json::as_str)
            .unwrap_or("prefs_unreadable");
        return (
            vec!["prefs_unreadable".into()],
            vec![RollbackFailure {
                step: "prefs".into(),
                error: reason.to_string(),
                expected: None,
                observed: None,
            }],
        );
    }
    if exits_match(prefs, &current) {
        let (want_id, want_ip) = exit_identity(prefs);
        steps.push(
            if want_id.is_some() || want_ip.is_some() {
                "exit_node_already_set"
            } else {
                "exit_node_was_empty"
            }
            .to_string(),
        );
    } else {
        let (want_id, want_ip) = exit_identity(prefs);
        let argv = if want_id.is_none() && want_ip.is_none() {
            exit_set_argv(tailscale, "")
        } else if let Some(ip) = want_ip.clone() {
            if cli_exit_token_allowed(&ip) {
                exit_set_argv(tailscale, &ip)
            } else {
                None
            }
        } else if let Some(cli) = exit_node_cli {
            if cli_exit_token_allowed(cli) && Some(cli) != want_id.as_deref() {
                exit_set_argv(tailscale, cli)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(argv) = argv {
            apply_mutation(
                host,
                &argv,
                &mut steps,
                &mut failures,
                "exit_node_restored",
                "exit_node:failed",
            );
        } else {
            steps.push("exit_node_unrestorable".into());
        }
    }
    let want_dns = object_get(prefs, "CorpDNS").and_then(json_bool);
    let have_dns = object_get(&current, "CorpDNS").and_then(json_bool);
    if let Some(want_dns) = want_dns {
        if Some(want_dns) != have_dns {
            let flag = if want_dns {
                "--accept-dns=true"
            } else {
                "--accept-dns=false"
            };
            apply_mutation(
                host,
                &[tailscale.to_string(), "set".into(), flag.into()],
                &mut steps,
                &mut failures,
                "accept_dns_restored",
                "accept_dns:failed",
            );
        } else {
            steps.push("accept_dns_unchanged".into());
        }
    } else {
        steps.push("accept_dns_unchanged".into());
    }
    let want_lan = object_get(prefs, "ExitNodeAllowLANAccess").and_then(json_bool);
    let have_lan = object_get(&current, "ExitNodeAllowLANAccess").and_then(json_bool);
    if let Some(want_lan) = want_lan {
        if Some(want_lan) != have_lan {
            let flag = if want_lan {
                "--exit-node-allow-lan-access=true"
            } else {
                "--exit-node-allow-lan-access=false"
            };
            apply_mutation(
                host,
                &[tailscale.to_string(), "set".into(), flag.into()],
                &mut steps,
                &mut failures,
                "allow_lan_restored",
                "allow_lan:failed",
            );
        } else {
            steps.push("allow_lan_unchanged".into());
        }
    } else {
        steps.push("allow_lan_unchanged".into());
    }
    (steps, failures)
}

fn verify_tailscale(tailscale: &str, want: &Json, host: &mut dyn Host) -> bool {
    if object_get(want, "status").and_then(Json::as_str) != Some("observed") {
        return false;
    }
    let argv = [tailscale.to_owned(), "debug".into(), "prefs".into()];
    let Ok((code, text)) = host.run(&argv) else {
        return false;
    };
    let have = parse_prefs(code, &text);
    object_get(&have, "status").and_then(Json::as_str) == Some("observed")
        && exits_match(want, &have)
        && [
            "CorpDNS",
            "ExitNodeAllowLANAccess",
            "RouteAll",
            "WantRunning",
        ]
        .iter()
        .all(|key| {
            object_get(want, key)
                .and_then(json_bool)
                .is_none_or(|expected| object_get(&have, key).and_then(json_bool) == Some(expected))
        })
}

fn service_dns(host: &mut dyn Host, service: &str) -> Option<Vec<String>> {
    let (code, text) = host
        .run(&[
            "/usr/sbin/networksetup".into(),
            "-getdnsservers".into(),
            service.into(),
        ])
        .ok()?;
    (code == 0).then(|| parse_dnsservers(&text)).flatten()
}

fn json_string_list(value: &Json) -> Option<Vec<String>> {
    let items = value.as_array()?;
    let mut out = Vec::new();
    for item in items {
        out.push(item.as_str()?.to_string());
    }
    Some(out)
}

fn restore_service_dns(services: &[Json], host: &mut dyn Host) -> Vec<String> {
    let mut steps = Vec::new();
    for row in services {
        let Some(name) = object_get(row, "service").and_then(Json::as_str) else {
            continue;
        };
        let Some(wanted) = object_get(row, "dnsservers").and_then(json_string_list) else {
            continue;
        };
        if !service_name_ok(name) {
            continue;
        }
        let Some(current) = service_dns(host, name) else {
            steps.push(format!("{name}:failed"));
            continue;
        };
        if current == wanted {
            steps.push(format!("{name}:unchanged"));
            continue;
        }
        let mut argv = vec![
            "/usr/sbin/networksetup".to_string(),
            "-setdnsservers".into(),
            name.to_string(),
        ];
        if wanted.is_empty() {
            argv.push("Empty".into());
        } else {
            argv.extend(wanted.iter().cloned());
        }
        let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
        if !mutating_allowlisted(&refs, None) {
            steps.push(format!("{name}:failed"));
            continue;
        }
        if host.mutate(&argv).is_err() {
            steps.push(format!("{name}:failed"));
        } else if service_dns(host, name).as_ref() != Some(&wanted) {
            steps.push(format!("{name}:readback:failed"));
        } else {
            steps.push(format!("{name}:restored"));
        }
    }
    steps
}

fn resolvers_from_json(rows: &[Json]) -> Vec<super::dns::Resolver> {
    let mut out = Vec::new();
    for row in rows {
        let scope = object_get(row, "scope")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let nameservers = object_get(row, "nameservers")
            .and_then(json_string_list)
            .unwrap_or_default();
        out.push(super::dns::Resolver {
            scope,
            nameservers,
            domain: object_get(row, "domain")
                .and_then(Json::as_str)
                .map(str::to_owned),
            if_index: match object_get(row, "if_index") {
                Some(Json::Int(n)) => u32::try_from(*n).ok(),
                _ => None,
            },
            interface: None,
        });
    }
    out
}

fn expected_global(snapshot: &Json) -> Option<BTreeSet<String>> {
    let dns = object_get(snapshot, "dns")?;
    if object_get(dns, "status").and_then(Json::as_str) != Some("observed") {
        return None;
    }
    if object_get(dns, "scope_classification").and_then(Json::as_str) != Some(SCOPE_CLASSIFICATION)
    {
        return None;
    }
    let resolvers = object_get(dns, "resolvers")?.as_array()?;
    Some(global_nameserver_set(&resolvers_from_json(resolvers)))
}

type ResolverDomain = (String, Option<String>, BTreeSet<String>);

fn resolver_domain(row: &super::dns::Resolver) -> ResolverDomain {
    let names = row
        .nameservers
        .iter()
        .filter_map(|name| super::dns::normalize_nameserver(name))
        .collect();
    (row.scope.clone(), row.domain.clone(), names)
}

fn domain_resolvers(rows: &[super::dns::Resolver]) -> BTreeSet<ResolverDomain> {
    rows.iter()
        .filter(|row| !row.nameservers.is_empty())
        .map(resolver_domain)
        .collect()
}

fn resolver_readback(host: &mut dyn Host) -> Option<DnsParse> {
    let (code, text) = host
        .run(&["/usr/sbin/scutil".into(), "--dns".into()])
        .ok()?;
    let parse = parse_scutil_dns(code, &text);
    (parse.status == "observed" && parse.has_198_18 == Some(false)).then_some(parse)
}

fn publish(values: &BTreeSet<String>) -> Vec<String> {
    values.iter().cloned().collect()
}

fn confirm_global(
    snapshot: &Json,
    host: &mut dyn Host,
) -> (&'static str, Option<Vec<String>>, Option<Vec<String>>) {
    let Some(expected) = expected_global(snapshot) else {
        return ("unobserved", None, None);
    };
    let domains = object_get(snapshot, "dns").and_then(|dns| {
        if object_get(dns, "resolver_domains_observed") == Some(&Json::Bool(true)) {
            object_get(dns, "resolvers")?
                .as_array()
                .map(|rows| domain_resolvers(&resolvers_from_json(rows)))
        } else {
            None
        }
    });
    let stop_at = host.now() + RESOLVER_MATCH_SECONDS;
    loop {
        let parsed = resolver_readback(host);
        let live = parsed
            .as_ref()
            .map(|read| global_nameserver_set(&read.resolvers));
        let same_global = live.as_ref() == Some(&expected);
        let same_domains = domains.as_ref().is_none_or(|expected| {
            parsed
                .as_ref()
                .is_some_and(|read| domain_resolvers(&read.resolvers) == *expected)
        });
        if same_global && same_domains {
            return (
                "match",
                Some(publish(&expected)),
                live.as_ref().map(publish),
            );
        }
        if host.now() >= stop_at {
            let status = if same_global {
                "domains_failed"
            } else {
                "failed"
            };
            return (status, Some(publish(&expected)), live.as_ref().map(publish));
        }
        host.sleep(1.0);
    }
}

#[derive(PartialEq)]
enum RouteCheck {
    Unobserved,
    Matched,
    Failed,
    WifiChanged,
}

fn verify_routes(
    snapshot: &Json,
    host: &mut dyn Host,
    same_exit: bool,
    wifi_probe: Option<&str>,
) -> RouteCheck {
    let Some(ipv4) = object_get(snapshot, "routes").and_then(|r| object_get(r, "inet")) else {
        return RouteCheck::Unobserved;
    };
    if object_get(ipv4, "status").and_then(Json::as_str) != Some("observed") {
        return RouteCheck::Unobserved;
    }
    let Some(defaults) = object_get(ipv4, "default").and_then(Json::as_array) else {
        return RouteCheck::Failed;
    };
    let tailnet = object_get(ipv4, "tailnet")
        .filter(|row| object_get(row, "status").and_then(Json::as_str) == Some("observed"));
    let Ok((0, text)) = host.run(&[
        "/usr/sbin/netstat".into(),
        "-rn".into(),
        "-f".into(),
        "inet".into(),
    ]) else {
        return RouteCheck::Failed;
    };
    let Some(live) = super::routes::parse_ipv4_routes(&text) else {
        return RouteCheck::Failed;
    };
    // Tailscale can recreate its tunnel with a different utun number. Only
    // map the observed Tailnet owner, never an unrelated default interface.
    let mut renamed = None;
    if let Some(row) = tailnet {
        let (Some(old), Some(current)) = (
            object_get(row, "interface").and_then(Json::as_str),
            live.tailnet_interface,
        ) else {
            return RouteCheck::Failed;
        };
        if old != current {
            if !is_utun(old) || !is_utun(current) {
                return RouteCheck::Failed;
            }
            renamed = Some((old, current));
        }
    }
    let expected = defaults
        .iter()
        .map(|row| {
            let gateway = object_get(row, "gateway")?.as_str()?;
            let iface = object_get(row, "interface")?.as_str()?;
            let iface = match renamed {
                Some((old, current)) if iface == old => current,
                _ => iface,
            };
            Some((gateway, iface))
        })
        .collect::<Option<BTreeSet<_>>>();
    let Some(expected) = expected else {
        return RouteCheck::Failed;
    };
    let confirmed_tailnet = live.tailnet_interface.filter(|_| {
        same_exit
            && tailnet
                .and_then(|row| object_get(row, "interface"))
                .and_then(Json::as_str)
                .is_some_and(is_utun)
    });
    if defaults_match(&expected, &live.defaults, confirmed_tailnet) {
        return RouteCheck::Matched;
    }
    if let (Some(ts), Some(tunnel), None) = (wifi_probe, confirmed_tailnet, renamed) {
        if !live.duplicate_defaults
            && defaults.len() == expected.len()
            && wifi::verified(snapshot, host, ts, tunnel, &expected, &live.defaults)
        {
            return RouteCheck::WifiChanged;
        }
    }
    RouteCheck::Failed
}

fn defaults_match(
    expected: &BTreeSet<(&str, &str)>,
    live: &BTreeSet<(&str, &str)>,
    confirmed_tailnet: Option<&str>,
) -> bool {
    if expected == live {
        return true;
    }
    let Some(tailnet) = confirmed_tailnet.filter(|iface| is_utun(iface)) else {
        return false;
    };
    let tailnet_default = |routes: &BTreeSet<(&str, &str)>| {
        routes.iter().filter(|(_, iface)| *iface == tailnet).count() == 1
    };
    if !tailnet_default(expected) || !tailnet_default(live) {
        return false;
    }
    let is_link = |(gateway, iface): &(&str, &str)| {
        *iface == tailnet
            && gateway
                .strip_prefix("link#")
                .and_then(|number| {
                    number.parse::<u32>().ok().filter(|index| {
                        *index > 0 && number.bytes().all(|byte| byte.is_ascii_digit())
                    })
                })
                .is_some()
    };
    // Only one difference in each direction is allowed. Keep every other route
    // exact and do not collapse multiple paths into one.
    let mut missing = expected.difference(live);
    let mut extra = live.difference(expected);
    missing.next().is_some_and(is_link)
        && extra.next().is_some_and(is_link)
        && missing.next().is_none()
        && extra.next().is_none()
}

fn is_utun(name: &str) -> bool {
    name.strip_prefix("utun")
        .is_some_and(|index| !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()))
}

fn incomplete(steps: &[String]) -> bool {
    if steps.iter().any(|step| {
        step == "prefs_unreadable"
            || step == "prefs_unavailable_in_snapshot"
            || step == "exit_node_unrestorable"
    }) {
        return true;
    }
    steps.iter().any(|step| step.ends_with(":failed"))
}

// Called under rollback.lock. A failed flush must be retried even when the
// next attempt finds that every saved preference already matches.
fn restore_dns_cache(
    state: &Path,
    snapshot: &str,
    host: &mut dyn Host,
    steps: &mut Vec<String>,
    failures: &mut Vec<RollbackFailure>,
) -> Result<(), TakeoverError> {
    let path = state.join("rollback-dns-cache");
    let previous = match fs::symlink_metadata(&path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Ok(meta) if owned_regular(&meta) => read_limited(&path, 128)
            .map_err(|_| TakeoverError::new("dns_cache_state_unreadable"))?,
        _ => return Err(TakeoverError::new("dns_cache_state_untrusted")),
    };
    let changed = steps.iter().any(|s| {
        matches!(
            s.as_str(),
            "owner_stopped" | "exit_node_restored" | "accept_dns_restored"
        ) || s.ends_with(":restored")
    });
    let pending = format!("pending {snapshot}");
    let save = |value| {
        super::session::write_private(state, &path, value, true)
            .map_err(|_| TakeoverError::new("dns_cache_state_write_failed"))
    };
    if changed {
        save(&pending)?;
    } else if previous.trim() == snapshot {
        return Ok(());
    }
    if incomplete(steps) {
        return Ok(());
    }
    for (command, ok, failed) in [
        (FLUSH_CACHE, "dns_cache_flushed", "dns_cache_flush:failed"),
        (RELOAD_MDNS, "mdns_reloaded", "mdns_reload:failed"),
    ] {
        let argv = command.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        apply_mutation(host, &argv, steps, failures, ok, failed);
        if incomplete(steps) {
            return Ok(());
        }
    }
    save(snapshot)
}

fn stable_tailnet(host: &mut dyn Host, tailscale: &str) -> Result<(), &'static str> {
    let interface = super::boot::ready_interface(host, tailscale)?;
    host.sleep(2.0);
    if super::boot::ready_interface(host, tailscale)? != interface {
        return Err("tailnet_interface_changed");
    }
    Ok(())
}

pub fn rollback(
    state_dir: &Path,
    host: &mut dyn Host,
    tailscale: &str,
) -> Result<RollbackReport, TakeoverError> {
    rollback_snapshot(state_dir, host, tailscale, None, false)
}

pub(super) fn rollback_snapshot(
    state_dir: &Path,
    host: &mut dyn Host,
    tailscale: &str,
    snapshot_name: Option<&str>,
    await_tailnet: bool,
) -> Result<RollbackReport, TakeoverError> {
    let state = if state_dir.is_absolute() {
        state_dir.to_path_buf()
    } else {
        return Err(TakeoverError::new("unsafe_path_component"));
    };
    let meta = fs::symlink_metadata(&state).map_err(|_| TakeoverError::new("path_unusable"))?;
    if meta.file_type().is_symlink() {
        return Err(TakeoverError::new("state_dir_symlink"));
    }
    if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o022 != 0 {
        return Err(TakeoverError::new("rollback_state_untrusted"));
    }
    assert_private_ancestors(&state, &RealFs, default_aliases())?;
    let _lock = lock_state(&state)?;
    let pin;
    let selected = match snapshot_name {
        Some(name) => name,
        None => {
            pin = read_pin(&state)?;
            &pin
        }
    };
    let chosen = select_snapshot(&state, selected)?;
    let snapshot = load_snapshot(&chosen)?;
    let snapshot_name = chosen
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string();
    super::session::write_private(&state, &state.join(ENGAGED_FILE), &snapshot_name, true)
        .map_err(|_| TakeoverError::new("rollback_engaged_write_failed"))?;
    let owner = super::owner::stop_owned_mihomo(&state, host);
    let mut steps = vec![owner.into()];
    if !matches!(
        owner,
        "no_owner"
            | "owner_not_running"
            | "owner_exited_unreaped"
            | "owner_stopped"
            | "owner_identity_mismatch"
    ) {
        return Ok(RollbackReport {
            result: "rollback_incomplete".into(),
            steps,
            snapshot: snapshot_name,
            failures: Vec::new(),
        });
    }
    let clean = scutil_has_no_198_18(host);
    steps.push(
        if clean {
            "scutil_198_18_clear"
        } else {
            "scutil_198_18_leftover"
        }
        .to_string(),
    );
    if !clean {
        return Ok(RollbackReport {
            result: "rollback_blocked_dirty_dns".into(),
            steps,
            snapshot: snapshot_name,
            failures: Vec::new(),
        });
    }
    // Stop the owned tunnel and enforce the resolver cleanup gate first.
    // An automatic restore must not write prefs or DNS during a reconnect.
    if await_tailnet {
        if let Err(error) = stable_tailnet(host, tailscale) {
            return Ok(RollbackReport {
                result: "rollback_waiting_for_tailscale".into(),
                steps,
                snapshot: snapshot_name,
                failures: vec![RollbackFailure {
                    step: "tailscale_ready".into(),
                    error: error.into(),
                    expected: None,
                    observed: None,
                }],
            });
        }
    }
    let tail = object_get(&snapshot, "tailscale")
        .cloned()
        .unwrap_or(Json::Object(Vec::new()));
    let prefs = object_get(&tail, "prefs").cloned().unwrap_or(Json::Null);
    let exit_node_cli = object_get(&tail, "exit_node_cli").and_then(Json::as_str);
    let (restored, mut failures) = restore_tailscale(&prefs, tailscale, host, exit_node_cli);
    steps.extend(restored);
    let mut same_exit = false;
    if object_get(&prefs, "status").and_then(Json::as_str) == Some("observed") {
        if verify_tailscale(tailscale, &prefs, host) {
            let (id, ip) = exit_identity(&prefs);
            same_exit = id.is_some() || ip.is_some();
            steps.push("tailscale_prefs_match".into());
        } else {
            steps.push("tailscale_prefs_readback:failed".into());
            failures.push(RollbackFailure {
                step: "tailscale_prefs_readback".into(),
                error: "tailscale_prefs_unreadable_or_mismatched".into(),
                expected: None,
                observed: None,
            });
        }
    }
    let services = object_get(&snapshot, "dns")
        .and_then(|dns| object_get(dns, "services"))
        .and_then(Json::as_array)
        .map(|items| items.to_vec())
        .unwrap_or_default();
    steps.extend(restore_service_dns(&services, host));
    let (confirmed, expected, observed) = confirm_global(&snapshot, host);
    let wifi_probe = (confirmed == "domains_failed"
        && !incomplete(&steps)
        && failures.is_empty()
        && object_get(&snapshot, "proxy").is_some()
        && super::preflight_snapshot::has_rearm_evidence(&snapshot))
    .then_some(tailscale);
    let routes = verify_routes(&snapshot, host, same_exit, wifi_probe);
    if routes == RouteCheck::WifiChanged {
        steps.push("wifi_dhcp_change_verified".into());
    } else if confirmed == "match" {
        steps.push("global_resolvers_match".into());
    } else if confirmed == "domains_failed" {
        steps.push("resolver_domain_mapping:failed".into());
        failures.push(RollbackFailure {
            step: "resolver_domain_mapping".into(),
            error: "resolver_domain_mapping_mismatch".into(),
            expected: None,
            observed: None,
        });
    } else if confirmed == "failed" {
        steps.push("global_resolvers:failed".into());
        let error = if observed.is_none() {
            "global_resolvers_unreadable"
        } else {
            "global_resolvers_mismatch"
        };
        failures.push(RollbackFailure {
            step: "global_resolvers".into(),
            error: error.into(),
            expected,
            observed,
        });
    }
    match routes {
        RouteCheck::Matched | RouteCheck::WifiChanged => steps.push("ipv4_routes_present".into()),
        RouteCheck::Failed => {
            steps.push("ipv4_routes_readback:failed".into());
            failures.push(RollbackFailure {
                step: "ipv4_routes_readback".into(),
                error: "ipv4_routes_unreadable_or_mismatched".into(),
                expected: None,
                observed: None,
            });
        }
        RouteCheck::Unobserved => steps.push("ipv4_routes_unobserved".into()),
    }
    if let Some(proxy) = object_get(&snapshot, "proxy") {
        if super::preflight_snapshot::proxy_unchanged(host, proxy) {
            steps.push("proxy_unchanged".into());
        } else {
            steps.push("proxy_readback:failed".into());
            failures.push(RollbackFailure {
                step: "proxy_readback".into(),
                error: "proxy_unreadable_or_mismatched".into(),
                expected: None,
                observed: None,
            });
        }
    }
    restore_dns_cache(&state, &snapshot_name, host, &mut steps, &mut failures)?;
    let result = if incomplete(&steps) {
        "rollback_incomplete"
    } else {
        "rollback_restored"
    };
    Ok(RollbackReport {
        result: result.into(),
        steps,
        snapshot: snapshot_name,
        failures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::phase::{Supervisor, PHASE_ACTIVE, PHASE_NEEDS_ROLLBACK};
    use crate::macos::write_fixture;

    #[derive(Default)]
    struct Table {
        clock: f64,
        dns: String,
        prefs: String,
        servers: String,
        mutations: Vec<Vec<String>>,
        signals: Vec<i32>,
        fail_program: Option<&'static str>,
        tailnet_samples: std::collections::VecDeque<&'static str>,
        route_samples: std::collections::VecDeque<&'static str>,
    }

    impl Host for Table {
        fn run(&mut self, argv: &[String]) -> Result<(i32, String), TakeoverError> {
            match argv {
                [cmd, flag] if cmd == "/usr/sbin/scutil" && flag == "--dns" => {
                    Ok((0, self.dns.clone()))
                }
                [cmd, verb, noun]
                    if verb == "debug" && noun == "prefs" && cmd.ends_with("/tailscale") =>
                {
                    Ok((0, self.prefs.clone()))
                }
                [cmd, verb, noun] if cmd == TS && verb == "status" && noun == "--json" => Ok((
                    0,
                    self.tailnet_samples
                        .pop_front()
                        .expect("unexpected Tailnet probe")
                        .into(),
                )),
                [cmd, flags, family, inet]
                    if cmd == "/usr/sbin/netstat"
                        && flags == "-rn"
                        && family == "-f"
                        && inet == "inet" =>
                {
                    let utun = self
                        .route_samples
                        .pop_front()
                        .expect("unexpected route probe");
                    Ok((0, format!("Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#9 UCS {utun}\n")))
                }
                [cmd, flag, _] if cmd == "/usr/sbin/networksetup" && flag == "-getdnsservers" => {
                    Ok((0, self.servers.clone()))
                }
                _ => Err(TakeoverError::new("tool_missing")),
            }
        }

        fn mutate(&mut self, argv: &[String]) -> Result<(), TakeoverError> {
            self.mutations.push(argv.to_vec());
            if self.fail_program == Some(argv[0].as_str()) {
                return Err(TakeoverError::new("mutation_failed"));
            }
            Ok(())
        }

        fn sleep(&mut self, seconds: f64) {
            self.clock += seconds;
        }

        fn now(&self) -> f64 {
            self.clock
        }
    }

    const PINNED: &str = "pre-start-20261117T000000Z.json";

    fn write_snapshot(state: &Path, body: &str) {
        write_fixture(state.join(PINNED), body).unwrap();
        write_fixture(
            state.join(PIN_FILE),
            format!(r#"{{"snapshot":"{PINNED}"}}"#),
        )
        .unwrap();
    }

    const DIRTY: &str = "resolver #1\n  nameserver[0] : 198.18.0.2\n";
    const TS: &str = "/usr/local/bin/tailscale";

    #[test]
    fn independent_restore_uses_the_legacy_pin_without_a_supervisor() {
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("nmd-independent-rollback-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let snapshot = r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},"dns":{"status":"observed","scope_classification":"section_and_flag","resolvers":[{"scope":"global","nameservers":["192.0.2.53"]}],"services":[]}}"#;
        write_snapshot(&dir, snapshot);
        write_fixture(dir.join("pre-start-20261117T000001Z.json"), snapshot).unwrap();
        let pin = r#"{"snapshot":"pre-start-20261117T000000Z.json"}"#;
        let mut host = Table {
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}"#.into(),
            ..Table::default()
        };

        // Even a valid snapshot must not be guessed if the session pin is missing.
        fs::remove_file(dir.join(PIN_FILE)).unwrap();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap_err().code,
            "rollback_pin_missing"
        );
        assert!(host.mutations.is_empty() && host.signals.is_empty());
        assert!(!dir.join(ENGAGED_FILE).exists());
        write_fixture(dir.join(PIN_FILE), pin).unwrap();

        // A failed interlock must stop before calling any host mutation.
        fs::create_dir(dir.join(ENGAGED_FILE)).unwrap();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap_err().code,
            "rollback_engaged_write_failed"
        );
        assert!(host.mutations.is_empty() && host.signals.is_empty());
        fs::remove_dir(dir.join(ENGAGED_FILE)).unwrap();

        let report = rollback(&dir, &mut host, TS).unwrap();
        assert_eq!(report.snapshot, PINNED);
        assert_eq!(report.result, "rollback_restored");
        assert!(report.steps.contains(&"global_resolvers_match".into()));
        assert!(report.steps.contains(&"tailscale_prefs_match".into()));
        assert_eq!(
            fs::read_to_string(dir.join(ENGAGED_FILE)).unwrap().trim(),
            PINNED
        );
        assert_eq!(fs::read_to_string(dir.join(PIN_FILE)).unwrap(), pin);
        assert_eq!(fs::read_to_string(dir.join(PINNED)).unwrap(), snapshot);

        host.mutations.clear();
        fs::remove_file(dir.join(PINNED)).unwrap();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap_err().code,
            "snapshot_missing"
        );
        assert!(host.mutations.is_empty() && host.signals.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pinned_rollback_retries_failed_cache_flush_without_rewriting_settings() {
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("nmd-cache-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},"dns":{"services":[]}}"#,
        );
        write_fixture(
            dir.join(PIN_FILE),
            r#"{"snapshot":"pre-start-20261117T000000Z.json"}"#,
        )
        .unwrap();
        let mut table = Table {
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}"#.into(),
            fail_program: Some("/usr/bin/killall"),
            ..Table::default()
        };
        let failed = rollback(&dir, &mut table, TS).unwrap();
        assert_eq!(failed.result, "rollback_incomplete");
        assert_eq!(failed.failures[0].step, "mdns_reload:failed");
        table.fail_program = None;
        table.mutations.clear();
        assert_eq!(
            rollback(&dir, &mut table, TS).unwrap().result,
            "rollback_restored"
        );
        assert_eq!(
            table.mutations,
            [
                vec!["/usr/bin/dscacheutil", "-flushcache"],
                vec!["/usr/bin/killall", "-HUP", "mDNSResponder"]
            ]
        );
        table.mutations.clear();
        assert_eq!(
            rollback(&dir, &mut table, TS).unwrap().result,
            "rollback_restored"
        );
        assert!(table.mutations.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dirty_dns_blocks_exit_node_changes_and_the_next_start() {
        let dir = std::env::temp_dir().join(format!(
            "nmd-rollback-dirty-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut perms = fs::metadata(&dir).unwrap().permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o700);
        fs::set_permissions(&dir, perms).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"nodekey:abc","ExitNodeIP":"100.64.0.2","CorpDNS":false,"ExitNodeAllowLANAccess":true}},"dns":{"services":[{"service":"Wi-Fi","dnsservers":["192.0.2.53"]}]}}"#,
        );
        let mut table = Table {
            clock: 0.0,
            dns: DIRTY.into(),
            prefs:
                r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#
                    .into(),
            servers: "There aren't any DNS Servers set on Wi-Fi.\n".into(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let report = rollback(&dir, &mut table, TS).unwrap();
        assert_eq!(report.result, "rollback_blocked_dirty_dns");
        assert!(table.mutations.is_empty());
        assert!(table.signals.is_empty());
        assert!(report
            .steps
            .iter()
            .any(|step| step == "scutil_198_18_leftover"));
        let mut supervisor = Supervisor::new(PHASE_ACTIVE);
        supervisor.finish("critical_failures", &report.result);
        assert_eq!(supervisor.phase, PHASE_NEEDS_ROLLBACK);
        let mut mutated = false;
        assert_eq!(
            supervisor.start(&mut || mutated = true).unwrap_err(),
            "rollback_pending"
        );
        assert!(!mutated);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolver_mismatch_stays_incomplete_and_blocks_the_next_start() {
        let dir = std::env::temp_dir().join(format!(
            "nmd-rollback-resolvers-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut perms = fs::metadata(&dir).unwrap().permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o700);
        fs::set_permissions(&dir, perms).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}},"dns":{"status":"observed","scope_classification":"section_and_flag","services":[{"service":"Wi-Fi","dnsservers":["192.0.2.53"]}],"resolvers":[{"scope":"global","nameservers":["100.100.100.100"],"if_index":14}]}}"#,
        );
        let live = "\
DNS configuration\n\
resolver #1\n\
  nameserver[0] : 192.168.1.1\n\
  if_index : 11 (en0)\n\
";
        let mut table = Table {
            clock: 0.0,
            dns: live.into(),
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false,"RouteAll":false,"WantRunning":true}"#.into(),
            servers: "192.0.2.53\n".into(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let report = rollback(&dir, &mut table, TS).unwrap();
        assert_eq!(report.result, "rollback_incomplete");
        assert!(report
            .steps
            .iter()
            .any(|step| step == "global_resolvers:failed"));
        assert!(table.mutations.is_empty(), "{:?}", table.mutations);
        let failure = report
            .failures
            .iter()
            .find(|item| item.step == "global_resolvers")
            .unwrap();
        assert_eq!(failure.error, "global_resolvers_mismatch");
        assert_eq!(
            failure.expected.as_deref(),
            Some(["100.100.100.100".to_string()].as_slice())
        );
        assert_eq!(
            failure.observed.as_deref(),
            Some(["192.168.1.1".to_string()].as_slice())
        );
        let mut supervisor = Supervisor::new(PHASE_ACTIVE);
        supervisor.finish("critical_failures", &report.result);
        assert_eq!(supervisor.phase, PHASE_NEEDS_ROLLBACK);
        let mut mutated = false;
        assert_eq!(
            supervisor.start(&mut || mutated = true).unwrap_err(),
            "rollback_pending"
        );
        assert!(!mutated);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn successful_commands_without_matching_live_values_keep_rollback_pending() {
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "nmd-rollback-readback-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"100.64.0.2","CorpDNS":false,"ExitNodeAllowLANAccess":true}},"dns":{"status":"observed","scope_classification":"section_and_flag","services":[{"service":"Wi-Fi","dnsservers":["192.0.2.53"]}],"resolvers":[{"scope":"global","nameservers":["192.0.2.53"]}]}}"#,
        );
        // A different, newer snapshot and even a valid global pin cannot override a session pin.
        write_fixture(dir.join("pre-start-20261213T000000Z.json"), "{}").unwrap();
        write_fixture(
            dir.join(PIN_FILE),
            r#"{"snapshot":"pre-start-20261213T000000Z.json"}"#,
        )
        .unwrap();
        let mut table = Table {
            clock: 0.0,
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs:
                r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#
                    .into(),
            servers: "192.0.2.54\n".into(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let attempt = rollback_snapshot(
            &dir,
            &mut table,
            TS,
            Some("pre-start-20261117T000000Z.json"),
            false,
        )
        .unwrap();
        assert_eq!(attempt.snapshot, "pre-start-20261117T000000Z.json");
        assert_eq!(attempt.result, "rollback_incomplete");
        assert!(attempt
            .steps
            .iter()
            .any(|s| s == "tailscale_prefs_readback:failed"));
        assert!(attempt.steps.iter().any(|s| s == "Wi-Fi:readback:failed"));
        assert_eq!(table.mutations.len(), 4);

        table.prefs = r#"{"ExitNodeID":"","ExitNodeIP":"100.64.0.2","CorpDNS":false,"ExitNodeAllowLANAccess":true}"#.into();
        table.servers = "192.0.2.53\n".into();
        table.mutations.clear();
        let retry = rollback_snapshot(
            &dir,
            &mut table,
            TS,
            Some("pre-start-20261117T000000Z.json"),
            false,
        )
        .unwrap();
        assert_eq!(retry.result, "rollback_restored");
        // Only finish the pending cache work, never repeat the four settings writes.
        assert_eq!(
            table.mutations,
            [
                vec!["/usr/bin/dscacheutil", "-flushcache"],
                vec!["/usr/bin/killall", "-HUP", "mDNSResponder"]
            ]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn automatic_rollback_waits_for_a_stable_tailnet_before_network_writes() {
        use std::os::unix::fs::DirBuilderExt;
        const RUNNING: &str = r#"{"BackendState":"Running","Self":{"Online":true}}"#;
        const STARTING: &str = r#"{"BackendState":"Starting"}"#;
        let dir = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("nmd-reconnect-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},"dns":{"services":[]}}"#,
        );
        let mut host = Table {
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}"#.into(),
            ..Table::default()
        };
        let name = Some("pre-start-20261117T000000Z.json");
        for (states, interfaces, error) in [
            (vec![STARTING], vec!["utun7"], "tailscale_not_ready"),
            (
                vec![RUNNING, STARTING],
                vec!["utun7", "utun7"],
                "tailscale_not_ready",
            ),
            (
                vec![RUNNING, RUNNING],
                vec!["utun7", "utun8"],
                "tailnet_interface_changed",
            ),
        ] {
            host.tailnet_samples = states.into();
            host.route_samples = interfaces.into();
            let report = rollback_snapshot(&dir, &mut host, TS, name, true).unwrap();
            assert_eq!(report.result, "rollback_waiting_for_tailscale");
            assert_eq!(Outcome::from(report).checks, [error]);
            assert!(host.mutations.is_empty());
        }
        host.tailnet_samples = [RUNNING, RUNNING].into();
        host.route_samples = ["utun8", "utun8"].into();
        let report = rollback_snapshot(&dir, &mut host, TS, name, true).unwrap();
        assert_eq!(report.result, "rollback_restored");
        assert_eq!(host.mutations, [FLUSH_CACHE, RELOAD_MDNS]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rollback_checks_network_readback_even_when_dns_and_prefs_match() {
        struct NetworkHost {
            table: Table,
            routes: String,
            proxy: &'static str,
        }
        impl Host for NetworkHost {
            fn run(&mut self, argv: &[String]) -> Result<(i32, String), TakeoverError> {
                if argv == ["/usr/sbin/netstat", "-rn", "-f", "inet"] {
                    return Ok((0, self.routes.clone()));
                }
                if argv == ["/usr/sbin/scutil", "--proxy"] {
                    return Ok((0, self.proxy.into()));
                }
                self.table.run(argv)
            }
            fn mutate(&mut self, argv: &[String]) -> Result<(), TakeoverError> {
                self.table.mutate(argv)
            }
            fn sleep(&mut self, seconds: f64) {
                self.table.sleep(seconds)
            }
            fn now(&self) -> f64 {
                self.table.now()
            }
        }
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "nmd-rollback-routes-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        write_snapshot(
            &dir,
            r#"{
                "schema_version":1,
                "tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},
                "dns":{"services":[]},
                "proxy":{"status":"observed","protocols":{"HTTP":{"enabled":false},"SOCKS":{"enabled":true}}},
                "routes":{"inet":{"status":"observed","default":[{"gateway":"192.0.2.1","interface":"en0"}],
                    "tailnet":{"status":"observed","interface":"utun4"}}}
            }"#,
        );
        let mut host = NetworkHost {
            table: Table {
                clock: 0.0,
                dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
                prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}"#.into(),
                servers: String::new(),
                mutations: Vec::new(),
                ..Table::default()
            },
            proxy: "<dictionary> {\n SOCKSEnable : 1\n }",
            routes: String::new(),
        };
        for routes in [
            "default 192.0.2.1 UGScg en0",
            "default 192.0.2.2 UGScg en0\n100.64/10 link#4 UCS utun4",
            "default 192.0.2.1 UGScg en1\n100.64/10 link#4 UCS utun4",
            "default 192.0.2.1 UGScg en0\ndefault 192.0.2.2 UGScg en1\n100.64/10 link#4 UCS utun4",
            "default 192.0.2.1 UGScg en0\n100.64/10 link#1 UCS en1",
        ] {
            host.routes = format!("Destination Gateway Flags Netif\n{routes}\n");
            let report = rollback(&dir, &mut host, TS).unwrap();
            assert_eq!(report.result, "rollback_incomplete", "{routes}");
            assert!(report
                .steps
                .iter()
                .any(|s| s == "ipv4_routes_readback:failed"));
        }
        // The utun index is dynamic; recovery verifies a unique current owner, not the old number.
        host.routes = "Destination Gateway Flags Netif\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#9 UCS utun9\n".into();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        for proxy in [
            "<dictionary> {\n HTTPEnable : 1\n SOCKSEnable : 1\n }",
            "<dictionary> {\n SOCKSEnable : 0\n }",
            "<dictionary> {\n SOCKSEnable : 2\n }",
            "unreadable",
        ] {
            host.proxy = proxy;
            let report = rollback(&dir, &mut host, TS).unwrap();
            assert_eq!(report.result, "rollback_incomplete", "{proxy}");
            assert!(report.steps.iter().any(|s| s == "proxy_readback:failed"));
        }
        // The original Python snapshot can record an empty proxy dictionary
        // and multiple defaults. Row order and the Tailnet utun index may change.
        write_snapshot(
            &dir,
            r#"{
                "schema_version":1,
                "tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},
                "dns":{"services":[]},
                "proxy":{"status":"observed","protocols":{},"bypass":[]},
                "routes":{"inet":{"status":"observed","default":[
                    {"gateway":"192.0.2.1","interface":"en0"},
                    {"gateway":"100.64.0.1","interface":"utun4"}
                ],"tailnet":{"status":"observed","interface":"utun4"}}}
            }"#,
        );
        host.proxy = "<dictionary> {\n HTTPEnable : 0\n }";
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_incomplete"
        );
        host.routes = "Destination Gateway Flags Netif\ndefault 100.64.0.1 UCSIg utun9\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#9 UCS utun9\n".into();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        assert_eq!(host.table.mutations, [FLUSH_CACHE, RELOAD_MDNS]);
        host.table.mutations.clear();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        assert!(host.table.mutations.is_empty());
        write_snapshot(
            &dir,
            r#"{
                "schema_version":1,
                "tailscale":{"prefs":{"status":"observed","ExitNodeID":"n-test","ExitNodeIP":"","CorpDNS":true}},
                "dns":{"services":[]},
                "routes":{"inet":{"status":"observed","default":[
                    {"gateway":"192.0.2.1","interface":"en0"},
                    {"gateway":"link#14","interface":"utun4"}
                ],"tailnet":{"status":"observed","interface":"utun4"}}}
            }"#,
        );
        host.routes = "Destination Gateway Flags Netif\ndefault link#22 UCSIg utun9\ndefault 192.0.2.1 UGScg en0\n100.64/10 link#22 UCS utun9\n".into();
        let mismatched = rollback(&dir, &mut host, TS).unwrap();
        assert!(mismatched
            .steps
            .iter()
            .any(|s| s == "ipv4_routes_readback:failed"));
        host.table.prefs = r#"{"ExitNodeID":"n-test","ExitNodeIP":"","CorpDNS":true}"#.into();
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn default_link_id_change_requires_the_same_confirmed_tailnet_exit() {
        let baseline = BTreeSet::from([("192.0.2.1", "en0"), ("link#14", "utun2")]);
        let renumbered = BTreeSet::from([("192.0.2.1", "en0"), ("link#22", "utun2")]);
        assert!(defaults_match(&baseline, &renumbered, Some("utun2")));
        assert!(!defaults_match(&baseline, &renumbered, None));
        assert!(!defaults_match(&baseline, &renumbered, Some("utun9")));
        for routes in [
            vec![("192.0.2.1", "en0")],
            vec![("192.0.2.1", "en0"), ("100.64.0.1", "utun2")],
            vec![("192.0.2.2", "en0"), ("link#22", "utun2")],
            vec![("192.0.2.1", "en0"), ("link#bad", "utun2")],
            vec![
                ("192.0.2.1", "en0"),
                ("link#22", "utun2"),
                ("link#23", "utun2"),
            ],
            vec![
                ("192.0.2.1", "en0"),
                ("link#22", "utun2"),
                ("link#23", "en1"),
            ],
        ] {
            assert!(!defaults_match(
                &baseline,
                &routes.into_iter().collect(),
                Some("utun2")
            ));
        }
    }

    #[test]
    fn same_nameserver_set_with_swapped_domains_must_not_report_restored() {
        use std::os::unix::fs::DirBuilderExt;
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "nmd-rollback-domain-map-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}},"dns":{"status":"observed","scope_classification":"section_and_flag","resolver_domains_observed":true,"services":[],"resolvers":[{"scope":"global","domain":"a.example","nameservers":["192.0.2.53"]},{"scope":"global","domain":"b.example","nameservers":["192.0.2.54"]}]}}"#,
        );
        let listing = |a, b| {
            format!("DNS configuration\nresolver #1\n  domain : a.example\n  nameserver[0] : {a}\nresolver #2\n  domain : b.example\n  nameserver[0] : {b}\n")
        };
        let mut host = Table {
            clock: 0.0,
            dns: listing("192.0.2.54", "192.0.2.53"),
            prefs: r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true}"#.into(),
            servers: String::new(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let failed = rollback(&dir, &mut host, TS).unwrap();
        assert_eq!(failed.result, "rollback_incomplete");
        assert!(failed
            .steps
            .iter()
            .any(|step| step == "resolver_domain_mapping:failed"));
        host.dns = listing("192.0.2.53", "192.0.2.54");
        assert_eq!(
            rollback(&dir, &mut host, TS).unwrap().result,
            "rollback_restored"
        );
        assert_eq!(host.mutations, [FLUSH_CACHE, RELOAD_MDNS]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unavailable_prefs_do_not_clear_the_live_exit_node() {
        let dir = std::env::temp_dir().join(format!(
            "nmd-rollback-prefs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut perms = fs::metadata(&dir).unwrap().permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o700);
        fs::set_permissions(&dir, perms).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"unavailable","reason":"invalid_json"}},"dns":{"services":[{"service":"Wi-Fi","dnsservers":["192.0.2.53"]}]}}"#,
        );
        let mut table = Table {
            clock: 0.0,
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs: r#"{"ExitNodeID":"nodekey:abc","ExitNodeIP":"100.64.0.2"}"#.into(),
            servers: "There aren't any DNS Servers set on Wi-Fi.\n".into(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let report = rollback(&dir, &mut table, TS).unwrap();
        assert_eq!(report.result, "rollback_incomplete");
        assert!(report
            .steps
            .iter()
            .any(|step| step == "prefs_unavailable_in_snapshot"));
        assert!(table
            .mutations
            .iter()
            .all(|argv| argv.first().map(String::as_str) != Some(TS)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nodekey_is_not_written_when_no_cli_token_exists() {
        let dir = std::env::temp_dir().join(format!(
            "nmd-rollback-nodekey-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut perms = fs::metadata(&dir).unwrap().permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o700);
        fs::set_permissions(&dir, perms).unwrap();
        write_snapshot(
            &dir,
            r#"{"schema_version":1,"tailscale":{"prefs":{"status":"observed","ExitNodeID":"nodekey:abc","ExitNodeIP":null,"CorpDNS":true,"ExitNodeAllowLANAccess":false},"exit_node_cli":"nodekey:abc"},"dns":{"services":[]}}"#,
        );
        let mut table = Table {
            clock: 0.0,
            dns: "resolver #1\n  nameserver[0] : 192.0.2.53\n".into(),
            prefs:
                r#"{"ExitNodeID":"","ExitNodeIP":"","CorpDNS":true,"ExitNodeAllowLANAccess":false}"#
                    .into(),
            servers: "".into(),
            mutations: Vec::new(),
            ..Table::default()
        };
        let report = rollback(&dir, &mut table, TS).unwrap();
        assert!(report
            .steps
            .iter()
            .any(|step| step == "exit_node_unrestorable"));
        assert!(table.mutations.iter().all(|argv| {
            !argv
                .iter()
                .any(|item| item.contains("nodekey:") || item.contains("auto:any"))
        }));
        let _ = fs::remove_dir_all(&dir);
    }
}
