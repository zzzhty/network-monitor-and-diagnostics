"""Independent, read-only resident acceptance. No application dependency."""
import argparse
import hashlib
import hmac
import ipaddress
import json
import os
from pathlib import Path
import re
import sys
import stat
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

from macos_readonly import TAILSCALE_CANDIDATES, bounded_run

LABEL = "io.github.zzzhty.nmd-daemon"
INSTALLED = "/Library/Application Support/nmd/nmd"
FIELDS = {
    "phase": {"direct", "starting", "active", "needs_rollback", "rolled_back"},
    "result": {"critical_failures", "manual_stop", "rollback_after", "ready_timeout",
               "wake_restore", "recovered_leftovers", "watchdog_controller_lost",
               "watchdog_heartbeat_lost", "watchdog_channel_lost", "mihomo_exited",
               "upgrade_recovery", "stopped", "start_abandoned", "takeover_error"},
    "boot_connect": {"not_requested", "requested", "failed"},
    "boot_connect_method": {"tailscale_up", "vpn_start"},
    "last_health_failure": {"tailscale_stopped", "tailscale_not_ready",
                            "tailscale_status_unavailable", "tailnet_interface_unavailable",
                            "takeover_ipv4_https_unavailable",
                            "takeover_dns_unavailable", "takeover_exit_node_changed",
                            "takeover_tailscale_prefs_unavailable",
                            "takeover_proxy_changed_or_unavailable",
                            "preflight_routes_unavailable", "preflight_default_route_missing"},
    "last_rollback_result": {"rollback_restored", "rollback_incomplete",
                             "rollback_blocked_dirty_dns"},
}
BOOL_FIELDS = ("takeover_active", "boot_waiting", "boot_rearm_pending")
INT_FIELDS = ("boot_connect_attempts", "boot_ready_streak",
              "rollback_after_remaining_seconds")
STEPS = ("policy_before", "policy_changed", "policy_restored", "connect_before",
         "connect_after", "network_before", "fault_active", "fault_pending", "fault_restored")
PASS, FAIL, UNKNOWN = "PASS", "FAIL", "UNKNOWN"
NETWORK_KEYS = ("exit_node", "dns", "proxy", "routes4", "routes6")


def obj(value):
    return value if isinstance(value, dict) else {}


def parse_json(value):
    try:
        return obj(json.loads(value))
    except (ValueError, TypeError):
        return {}


def command(argv):
    code, body, error = bounded_run(argv, 6, 131072)
    if error is not None:
        return None
    try:
        return code, body.decode("utf-8")
    except UnicodeError:
        return None


def view(run, argv):
    reply = run(argv)
    return reply[1] if reply is not None and reply[0] == 0 else None


def tag(key, label, value):
    payload = json.dumps([label, value], sort_keys=True, separators=(",", ":"))
    return hmac.new(key, payload.encode(), hashlib.sha256).hexdigest()


def status(run, nmd):
    # bounded_run deliberately strips the environment; supply only this
    # user's HOME because the NMD CLI resolves the saved policy there.
    doc = parse_json(view(run, ["/usr/bin/env", f"HOME={Path.home()}",
                                nmd, "macos", "daemon", "status"]))
    daemon = obj(doc.get("daemon"))
    if daemon.get("schema_version") != 1 or daemon.get("label") != LABEL or "error" in daemon:
        return {}
    data = {k: daemon[k] if daemon.get(k) in v else None for k, v in FIELDS.items()
            if isinstance(daemon.get(k), str)}
    for k in BOOL_FIELDS:
        data[k] = daemon[k] if type(daemon.get(k)) is bool else None
    for k in INT_FIELDS:
        v = daemon.get(k)
        if type(v) is int and v >= 0 or k in daemon and v is None:
            data[k] = v
    pid = daemon.get("mihomo_pid")
    data["mihomo_running"] = pid > 0 if type(pid) is int else (
        False if "mihomo_pid" in daemon and pid is None else None
    )
    for k in ("on_boot_configured", "on_boot_at_daemon_start"):
        data[k] = doc[k] if type(doc.get(k)) is bool else None
    data["legacy_on_boot"] = daemon.get("on_boot") if type(daemon.get("on_boot")) is bool else None
    checks = daemon.get("rollback_checks")
    if isinstance(checks, list):
        data["rollback_checks_empty"] = not checks
    return data


def identity(run, key):
    boot = view(run, ["/usr/sbin/sysctl", "-n", "kern.bootsessionuuid"])
    try:
        boot = str(uuid.UUID((boot or "").strip()))
    except ValueError:
        boot = None
    job = view(run, ["/bin/launchctl", "print", "system/" + LABEL]) or ""
    pid = re.search(r"^\s*pid = ([1-9]\d*)\s*$", job, re.M)
    runs = re.search(r"^\s*runs = (\d+)\s*$", job, re.M)
    return {
        "boot": tag(key, "boot", boot) if boot else None,
        "daemon": tag(key, "daemon", [boot, pid[1], runs[1]]) if boot and pid and runs else None,
    }


def tailnet():
    return next((p for p in TAILSCALE_CANDIDATES if os.access(p, os.X_OK)), None)


def prefs(run, binary):
    if binary is None:
        return None
    raw = parse_json(view(run, [binary, "debug", "prefs"]))
    if not ({"ExitNodeID", "ExitNodeIP"} & raw.keys()):
        return None
    values = [raw.get(k) for k in ("ExitNodeID", "ExitNodeIP")]
    if not all(v is None or isinstance(v, str) for v in values):
        return None
    for name in ("ExitNodeAllowLANAccess", "CorpDNS"):
        value = raw.get(name)
        if type(value) is not bool:
            return None
        values.append(value)
    return values


def backend(run, binary):
    if binary is None:
        return None
    # Stopped installations may return nonzero with valid JSON; never infer
    # stopped/online from an exit code, a running GUI, or an absent response.
    response = run([binary, "status", "--json"])
    if response is None:
        return None
    doc = parse_json(response[1])
    state = doc.get("BackendState")
    online = obj(doc.get("Self")).get("Online")
    if state == "Stopped" and doc.get("AuthURL", "") == "":
        return "stopped"
    if state == "Running" and type(online) is bool:
        return "online" if online else "offline"
    if state in ("NeedsLogin", "NeedsMachineAuth", "Starting"):
        return "not_ready"
    return None


def route_rows(text):
    # Keep all defaults with multiplicity and flags. Capture the CGN prefix
    # only to identify the one Tailnet interface whose link index may drift.
    if not text:
        return None, None
    rows, interfaces, columns = [], set(), None
    for line in text.splitlines():
        fields = line.split()
        if fields[:3] == ["Destination", "Gateway", "Flags"] and "Netif" in fields:
            columns = fields.index("Netif")
        elif fields and fields[0] in ("default", "100.64/10", "100.64.0.0/10"):
            if columns is None or len(fields) <= columns:
                return None, None
            dev = fields[columns]
            if fields[0] == "default":
                rows.append((fields[1], fields[2], dev))
            elif re.fullmatch(r"utun\d+", dev):
                interfaces.add(dev)
    return (rows if columns is not None else None,
            next(iter(interfaces)) if len(interfaces) == 1 else None)


def canonical_routes(rows, interface, eligible):
    if rows is None:
        return None
    allow = (eligible and interface is not None
             and sum(dev == interface for _, _, dev in rows) == 1)
    return sorted(("link#" if allow and dev == interface and re.fullmatch(r"link#[1-9]\d*", gate)
                   else gate, flags, dev) for gate, flags, dev in rows)


def scutil(run, mode):
    text = view(run, ["/usr/sbin/scutil", mode])
    if not text or (("resolver #" if mode == "--dns" else "<dictionary>") not in text):
        return None
    # Preserve ordering, flags, names and addresses for comparison, but omit
    # presentation whitespace and the transient numeric Darwin interface index
    # only when the interface name itself is present.
    return [" ".join(re.sub(r"(if_index\s*:\s*)\d+\s*(\([\w.-]+\))",
                            r"\1\2", line).split())
            for line in text.splitlines() if line.strip()]


def https(run, family):
    result = run(["/usr/bin/curl", "-q", f"-{family}", "--noproxy", "*", "-sS",
                  "--max-time", "5", "-o", "/dev/null", "-w", "%{remote_ip} %{http_code}",
                  "https://www.cloudflare.com/cdn-cgi/trace"])
    if result is None:
        return None
    code, value = result
    if code in (6, 7, 28, 35, 60):
        return False
    if code:
        return None
    fields = value.split()
    if len(fields) != 2 or not re.fullmatch(r"[1-5]\d\d", fields[1]):
        return None
    try:
        ip = ipaddress.ip_address(fields[0])
    except ValueError:
        return None
    return (ip.version == family and ip.is_global and
            getattr(ip, "ipv4_mapped", None) is None and 200 <= int(fields[1]) < 300)


def network(run, key, binary, probes):
    before = prefs(run, binary)
    route4, iface = route_rows(view(run, ["/usr/sbin/netstat", "-rn", "-f", "inet"]))
    route6, _ = route_rows(view(run, ["/usr/sbin/netstat", "-rn", "-f", "inet6"]))
    state = backend(run, binary)
    dns = scutil(run, "--dns")
    proxy = scutil(run, "--proxy")
    with ThreadPoolExecutor(max_workers=2) as pool:
        https4, https6 = list(pool.map(lambda family: https(run, family), (4, 6))) if probes else (None, None)
    after = prefs(run, binary)
    exit_node = before if before == after else None
    eligible = state == "online" and exit_node is not None
    values = dict(exit_node=exit_node, dns=dns, proxy=proxy,
                  routes4=canonical_routes(route4, iface, eligible),
                  routes6=canonical_routes(route6, iface, eligible))
    return {**{k: tag(key, k, v) if v is not None else None for k, v in values.items()},
            "tailnet_route": iface is not None if route4 is not None else None,
            "defaults4": bool(route4) if route4 is not None else None,
            "defaults6": bool(route6) if route6 is not None else None,
            "backend": state, "https4": https4, "https6": https6}


def collect(step, key, nmd, probes, run=command, clock=time.time):
    start = clock()
    ident = identity(run, key)
    before = status(run, nmd)
    build = view(run, [INSTALLED, "version", "--build"]) or ""
    revision = re.fullmatch(r"NMD_BUILD_REVISION=([0-9a-f]{40});", build.strip())
    binary = tailnet()
    if step in ("network_before", "connect_after", "fault_restored"):
        net = network(run, key, binary, probes)
    elif step == "connect_before":
        net = {"backend": backend(run, binary)}
    else:
        net = {}
    after = status(run, nmd)
    stable = ident == identity(run, key) and bool(before)
    # The timer and health counters can legitimately tick during observation.
    # Status relevant to the captured step must not change.
    stable = stable and all(before.get(k) == after.get(k) for k in
                            (before.keys() | after.keys()) - {"rollback_after_remaining_seconds"})
    client_build = view(run, [nmd, "version", "--build"]) or ""
    if client_build.strip() != build.strip():
        revision = None
    return {"schema": 1, "trial": tag(key, "trial", 1), "step": step, "start": start,
            "end": clock(), "revision": revision[1] if revision else None,
            "identity": ident if stable else {}, "status": before if stable else {},
            "network": net if stable else {}}


def combine(*checks):
    return FAIL if FAIL in checks else UNKNOWN if UNKNOWN in checks else PASS


def equal(a, b):
    return UNKNOWN if a is None or b is None else PASS if type(a) is type(b) and a == b else FAIL


def ordered(*rows):
    if len({r.get("trial") for r in rows}) != 1 or not rows[0].get("trial"):
        return UNKNOWN
    times = [r.get(k) for r in rows for k in ("start", "end")]
    if not all(type(t) in (int, float) and 0 < t < 1e11 for t in times):
        return UNKNOWN
    return PASS if (times == sorted(times) and
                    all(a["end"] < b["start"] for a, b in zip(rows, rows[1:]))) else FAIL


def different(a, b):
    return UNKNOWN if a is None or b is None else PASS if type(a) is type(b) and a != b else FAIL


def same(rows, *keys):
    return combine(*(equal(obj(rows[0].get("identity")).get(k), obj(row.get("identity")).get(k))
                     for row in rows[1:] for k in keys))


def stack(net):
    return combine(equal(net.get("https4"), True), equal(net.get("https6"), True))


def verdicts(rows, revision, no_manual, no_manual_connect):
    indexed = {r.get("step"): r for r in rows}
    if len(indexed) != len(rows) or any(r.get("schema") != 1 or r.get("step") not in STEPS
                                         for r in rows):
        raise ValueError("duplicate_or_invalid_sample")

    def group(*names):
        records = [indexed.get(name, {}) for name in names]
        statuses = [obj(r.get("status")) for r in records]
        networks = [obj(r.get("network")) for r in records]
        match = combine(ordered(*records), *(equal(r.get("revision"), revision) for r in records))
        return records, statuses, networks, match

    abc, (a, b, c), _, provenance = group("policy_before", "policy_changed", "policy_restored")
    original = a.get("on_boot_configured")
    flip = not original if type(original) is bool else None
    policy = combine(provenance, same(abc, "boot", "daemon"),
                     equal(a.get("on_boot_at_daemon_start"), original),
                     equal(b.get("on_boot_configured"), flip),
                     equal(c.get("on_boot_configured"), original),
                     *(equal(s.get("on_boot_at_daemon_start"), original) for s in (b, c)),
                     *(equal(s.get("legacy_on_boot"), original) for s in (a, b, c)))

    cd, (a, b), (x, y), provenance = group("connect_before", "connect_after")
    attempts = a.get("boot_connect_attempts"), b.get("boot_connect_attempts")
    attempted = (PASS if attempts[1] > attempts[0] else FAIL) if all(
        type(i) is int for i in attempts) else UNKNOWN
    method = b.get("boot_connect_method")
    streak = b.get("boot_ready_streak")
    prior_boot = obj(indexed.get("policy_restored", {}).get("identity")).get("boot")
    new_boot = obj(cd[0].get("identity")).get("boot")
    connect = combine(provenance, same(cd, "boot", "daemon"), different(prior_boot, new_boot),
                      ordered(indexed.get("policy_restored", {}), cd[0]),
                      PASS if no_manual_connect else UNKNOWN,
                      equal(a.get("on_boot_at_daemon_start"), True), equal(a.get("boot_waiting"), True),
                      equal(x.get("backend"), "stopped"), attempted,
                      equal(b.get("boot_connect"), "requested"),
                      UNKNOWN if method is None else PASS if method in FIELDS["boot_connect_method"] else FAIL,
                      UNKNOWN if type(streak) is not int else PASS if streak >= 3 else FAIL,
                      equal(b.get("phase"), "active"), equal(b.get("takeover_active"), True),
                      equal(y.get("backend"), "online"), equal(y.get("tailnet_route"), True),
                      equal(y.get("defaults4"), True),
                      PASS if y.get("dns") else UNKNOWN, stack(y))

    records, (a, b, d), (x, _, y), provenance = group(
        "network_before", "fault_active", "fault_restored")
    health = d.get("last_health_failure")
    pending = PASS
    if "fault_pending" in indexed:
        middle, (_, c, _), _, observed = group("fault_active", "fault_pending", "fault_restored")
        pending = combine(observed, same(middle, "boot", "daemon"),
                          equal(c.get("phase"), "needs_rollback"),
                          equal(c.get("result"), "critical_failures"),
                          equal(c.get("last_health_failure"), health))
    fault = combine(provenance, same(records, "boot", "daemon"), PASS if no_manual else UNKNOWN,
                    equal(b.get("phase"), "active"), equal(b.get("takeover_active"), True),
                    equal(b.get("mihomo_running"), True),
                    PASS if "rollback_after_remaining_seconds" in b
                    and b["rollback_after_remaining_seconds"] is None else
                    FAIL if "rollback_after_remaining_seconds" in b else UNKNOWN,
                    pending,
                    UNKNOWN if health is None else PASS if health in
                    {"tailscale_stopped", "tailscale_not_ready", "tailscale_status_unavailable",
                     "tailnet_interface_unavailable"} else FAIL,
                    equal(d.get("result"), "critical_failures"))
    classification = d.get("result")
    if not isinstance(classification, str) or classification not in FIELDS["result"]:
        classification = "unknown"
    # A terminal manual/timer outcome fails even if the pending sample was missed.
    restore = combine(provenance, same(records, "boot", "daemon"),
                      UNKNOWN if a.get("phase") is None else
                      PASS if a["phase"] in ("direct", "rolled_back") else FAIL,
                      equal(d.get("phase"), "rolled_back"),
                      equal(d.get("takeover_active"), False),
                      equal(d.get("mihomo_running"), False),
                      equal(d.get("last_rollback_result"), "rollback_restored"),
                      equal(d.get("rollback_checks_empty"), True),
                      *(equal(x.get(k), y.get(k)) for k in NETWORK_KEYS),
                      *(equal(n.get("backend"), "online") for n in (x, y)),
                      *(equal(n.get(k), True) for n in (x, y)
                        for k in ("defaults4", "defaults6", "tailnet_route")))
    dual = combine(provenance, same(records, "boot", "daemon"), stack(x), stack(y))
    checks = {"saved_vs_startup_policy": policy, "nmd_boot_connect": connect,
              "watchdog_fault_rollback": fault, "original_network_restored": restore,
              "actual_dual_stack": dual}
    return {"verdict": combine(*checks.values()), "checks": checks,
            "observed_rollback_cause": classification}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    capture = sub.add_parser("collect", help="print one redacted observation (macOS only)")
    capture.add_argument("step", choices=STEPS)
    capture.add_argument("--key-file", type=Path, required=True)
    capture.add_argument("--nmd", type=Path, required=True, help="absolute path to candidate CLI")
    capture.add_argument("--https", action="store_true", help="opt in to bounded IPv4+IPv6 HTTPS")
    check = sub.add_parser("verify", help="evaluate a JSONL evidence file offline")
    check.add_argument("evidence", type=Path)
    check.add_argument("--revision", required=True, help="expected installed build commit")
    check.add_argument("--no-manual-recovery", action="store_true")
    check.add_argument("--no-manual-connect", action="store_true")
    args = parser.parse_args(argv)
    try:
        if args.action == "collect":
            if sys.platform != "darwin" or os.geteuid() == 0:
                raise ValueError("collect_requires_macos_regular_user")
            if not args.nmd.is_absolute():
                raise ValueError("require_absolute_candidate")
            fd = os.open(args.key_file, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
            with os.fdopen(fd, "rb") as handle:
                mode = os.fstat(handle.fileno())
                if not stat.S_ISREG(mode.st_mode) or mode.st_uid != os.geteuid() or mode.st_mode & 0o077:
                    raise ValueError("key_must_be_private_regular_file")
                key = handle.read(33)
            if len(key) != 32:
                raise ValueError("require_32_byte_trial_key")
            record = collect(args.step, key, str(args.nmd), args.https)
            print(json.dumps(record, sort_keys=True, allow_nan=False))
            return 0
        if not re.fullmatch(r"[0-9a-f]{40}", args.revision):
            raise ValueError("invalid_expected_revision")
        with args.evidence.open("rb") as handle:
            body = handle.read(65537)
        if len(body) > 65536:
            raise ValueError("evidence_too_large")
        rows = [json.loads(line) for line in body.splitlines() if line.strip()]
        if not all(isinstance(row, dict) and isinstance(row.get("step"), str) for row in rows):
            raise ValueError("invalid_sample")
        report = verdicts(rows, args.revision, args.no_manual_recovery, args.no_manual_connect)
    except (ValueError, TypeError, AttributeError, OSError):
        print(json.dumps({"verdict": UNKNOWN, "error": "invalid_or_unavailable_evidence"}))
        return 3
    print(json.dumps(report, sort_keys=True))
    return {PASS: 0, FAIL: 1, UNKNOWN: 3}[report["verdict"]]


if __name__ == "__main__":
    raise SystemExit(main())
