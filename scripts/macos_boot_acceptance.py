"""Read-only observations for the isolated macOS boot acceptance controller.

Never imported by the installed supervisor. Snapshot data stays private.
The controller logs only field names and the redacted dual-stack observations.
"""
from __future__ import annotations

import ipaddress
import re
import subprocess
import time
import uuid
from concurrent.futures import ThreadPoolExecutor

OFFSETS = (5, 15, 30, 60)
HOST = "www.apple.com"


def _routes(tables):
    """Preserve route multiplicity and scope. Only link indexes may vary."""
    if set(tables) != {"inet", "inet6"} or not tables["inet"]:
        raise ValueError("missing_route_tables")
    indices, devices, rows = {}, {}, []
    for family, table in tables.items():
        for dst, gateway, dev, scoped in table:
            if re.fullmatch(r"link#[1-9][0-9]*", gateway):
                if (indices.setdefault(dev, gateway) != gateway
                        or devices.setdefault(gateway, dev) != dev):
                    raise ValueError("ambiguous_link_index")
                gateway = "link#"
            rows.append((family, dst, gateway, dev, scoped))
    return sorted(rows)


def _verdict_fields(probe):
    # Per-request timings are evidence, not part of the network baseline.
    if isinstance(probe, dict) and "https6_failure" in probe:
        return {k: v for k, v in probe.items() if k != "https6_failure"}
    return probe


def _verified_ipv6_gain(before, after):
    old, new = before.get("dual_stack"), after.get("dual_stack")
    if not isinstance(old, dict) or not isinstance(new, dict):
        return False
    # Only allow positive new evidence, never a lost capability or a
    # different outcome for an unrelated field in the same observation.
    return (old.get("complete") is True and old.get("a_present") is True
            and isinstance(old.get("aaaa_present"), bool)
            and old.get("system_families") in ([4], [4, 6])
            and old.get("https6") in ("unreachable", "mapped_or_ipv4")
            and old.get("real_ipv6_path_verified") is False
            and new == dict(_verdict_fields(old), system_families=[4, 6], aaaa_present=True,
                            https6="ipv6", real_ipv6_path_verified=True))


def differences(before, after, *, cross_boot=False):
    """Reject accidental cross-boot rollback comparisons even if content matches."""
    try:
        left, right = (uuid.UUID(row["boot_session"]) for row in (before, after))
    except (KeyError, AttributeError, TypeError, ValueError) as exc:
        raise ValueError("missing_boot_identity") from exc
    if not left.int or not right.int or (left != right) != cross_boot:
        raise ValueError("unexpected_boot_identity")
    changed = {k for k in before.keys() | after.keys()
               if k not in before or k not in after or before[k] != after[k]}
    changed.discard("boot_session")
    if ("dual_stack" in before and "dual_stack" in after
            and _verdict_fields(before["dual_stack"]) == _verdict_fields(after["dual_stack"])):
        changed.discard("dual_stack")
    if cross_boot and _verified_ipv6_gain(before, after):
        changed.discard("dual_stack")
        if before.get("ordinary_family") == [4] and after.get("ordinary_family") == [4, 6]:
            changed.discard("ordinary_family")
    if cross_boot and "tables" in changed and (
            before.get("paths") and before["paths"] == after.get("paths")
            and before.get("https") == after.get("https") == "200"
            and before.get("peer_tcp") is after.get("peer_tcp") is True):
        try:
            if _routes(before["tables"]) == _routes(after["tables"]):
                changed.remove("tables")
        except (KeyError, TypeError, ValueError):
            pass  # Missing or ambiguous evidence never excuses a route change.
    return sorted(changed)


def _command(run, argv):
    try:
        return run(argv, capture_output=True, text=True, timeout=4)
    except (OSError, UnicodeError, subprocess.TimeoutExpired):
        return None


def _records(run, kind):
    result = _command(run, ["/usr/bin/dig", "+time=2", "+tries=1", "+noall",
                            "+comments", "+answer", HOST + ".", kind])
    if (result is None or result.returncode
            or not re.search(r"^;; ->>HEADER<<- .*status: NOERROR,", result.stdout, re.M)):
        return None
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) != 5 or fields[2:4] != ["IN", kind]:
            continue
        try:
            addr = ipaddress.ip_address(fields[-1])
        except ValueError:
            return None
        if addr.version == (4 if kind == "A" else 6):
            return True
    return False


_TIMINGS = ("namelookup", "connect", "appconnect", "starttransfer", "total")


def _failure_detail(code, fields):
    # Keep only numeric write-out fields, never the peer or curl stderr.
    stage = {6: "dns", 7: "connect", 35: "tls", 60: "tls", 18: "transfer"}.get(code, "unknown")
    detail = {"curl_rc": code, "stage": stage}
    if len(fields) != 2 + len(_TIMINGS):
        return detail
    if re.fullmatch(r"[1-5][0-9]{2}", fields[1]):
        detail["http_status"] = int(fields[1])
    if not all(re.fullmatch(r"[0-9]{1,5}(?:\.[0-9]{1,9})?", v) for v in fields[2:]):
        return detail
    seconds = dict(zip(_TIMINGS, map(float, fields[2:])))
    detail["seconds"] = seconds
    if code == 28:
        if seconds["starttransfer"] or "http_status" in detail:
            detail["stage"] = "transfer"
        elif seconds["appconnect"]:
            detail["stage"] = "first_byte"
        elif seconds["connect"]:
            detail["stage"] = "tls"
        elif seconds["namelookup"]:
            detail["stage"] = "connect"
        else:
            detail["stage"] = "dns_or_startup"
    return detail


def _https6(run, diagnostics):
    write_out = "%{remote_ip} %{http_code} " + " ".join(
        "%{time_" + name + "}" for name in _TIMINGS)
    result = _command(run, ["/usr/bin/curl", "-q", "-6", "--noproxy", "*", "-sS",
                            "--max-time", "3", "-o", "/dev/null", "-w",
                            write_out, "https://" + HOST + "/"])
    if result is None:
        diagnostics["https6_failure"] = {"curl_rc": None, "stage": "probe_unavailable"}
        return None
    # A failed lookup leaves the first field empty.
    fields = result.stdout.rstrip().split(" ")
    if result.returncode:
        diagnostics["https6_failure"] = _failure_detail(result.returncode, fields)
        return "unreachable" if result.returncode in (6, 7, 28) else None
    try:
        addr, status = fields[:2]
        peer = ipaddress.ip_address(addr)
    except ValueError:
        return None
    if peer.version != 6 or peer.ipv4_mapped is not None:
        return "mapped_or_ipv4"
    if not peer.is_global or not re.fullmatch(r"[1-5][0-9]{2}", status):
        return None
    return "ipv6"


def _system_families(run):
    # Match the original AF_UNSPEC sample. Bound getaddrinfo in a child even
    # if the OS resolver hangs. Only the address families leave the child.
    lookup = (
        "import socket,sys; "
        "rows=socket.getaddrinfo(sys.argv[1],None,0,socket.SOCK_STREAM); "
        "print(*sorted({4 if r[0]==socket.AF_INET else 6 for r in rows}))"
    )
    result = _command(run, ["/usr/bin/python3", "-I", "-B", "-c", lookup, HOST])
    if result is not None and not result.returncode:
        value = result.stdout.strip()
        if value in ("4", "6", "4 6"):
            return [int(family) for family in value.split()]
    return None


def dual_stack(run=subprocess.run):
    """Separate DNS evidence from actual HTTPS peer family. Never print peers."""
    diagnostics = {}
    with ThreadPoolExecutor(max_workers=3) as pool:
        a, aaaa = [pool.submit(_records, run, kind) for kind in ("A", "AAAA")]
        system = pool.submit(_system_families, run)
        https6 = _https6(run, diagnostics)
        v4, v6, families = a.result(), aaaa.result(), system.result()
    return {"system_families": families, "a_present": v4, "aaaa_present": v6, "https6": https6,
            "real_ipv6_path_verified": v6 is True and https6 == "ipv6",
            "complete": None not in (families, v4, v6, https6), **diagnostics}


def rechecks(rollback_at, probe, *, clock=time.monotonic, sleep=time.sleep):
    """Offsets are relative to confirmed rollback, never to the previous call."""
    for offset in OFFSETS:
        sleep(max(0, rollback_at + offset - clock()))
        elapsed = clock() - rollback_at
        yield {"offset": offset, "elapsed": round(elapsed, 2), "probe": probe()}


def outcome(baseline, samples):
    """A later good sample cannot erase evidence of an earlier mismatch."""
    if ([row["offset"] for row in samples] != list(OFFSETS)
            or not baseline.get("complete")
            or any(not row["probe"].get("complete") or abs(row["elapsed"] - row["offset"]) > 1
                   for row in samples)):
        return "incomplete"
    expected = _verdict_fields(baseline)
    mismatches = [_verdict_fields(row["probe"]) != expected for row in samples]
    if mismatches[-1]:
        return "persistent" if all(mismatches) else "unstable"
    if any(mismatches):
        return "transient"
    return "matched"


def capture_before_handoff(state, status, collect):
    """Only the local observer may release its private, one-trial hold."""
    pending = state / "boot-baseline.pending"

    def waiting():
        st = status()
        return (st.get("phase") == "direct" and st.get("boot_waiting") is True
                and st.get("boot_reason") == "waiting_for_boot_baseline"
                and st.get("takeover_active") is False and not st.get("mihomo_pid")
                and not pending.is_symlink() and pending.is_file())

    if not waiting():
        raise ValueError("baseline_not_held")
    sample = collect()
    if not sample["dual_stack"]["complete"] or not waiting():
        raise ValueError("baseline_unconfirmed")
    pending.unlink()
    return sample
