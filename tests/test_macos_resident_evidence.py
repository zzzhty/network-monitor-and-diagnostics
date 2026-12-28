"""Synthetic resident acceptance, without network or macOS subprocesses."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/macos_resident_evidence.py"
sys.path.insert(0, str(SCRIPT.parent))
import macos_resident_evidence as evidence

REV = "a" * 40


def fixture():
    def row(step, number, boot="a", **status):
        return dict(schema=1, trial="trial", step=step, start=10 + number * 3,
                    end=11 + number * 3, revision=REV, identity=dict(boot=boot, daemon=boot),
                    status=status, network={})

    def policy(step, number, configured):
        return row(step, number, on_boot_configured=configured, on_boot_at_daemon_start=False,
                   legacy_on_boot=False)

    def good_network():
        return dict({key: "sample-" + key for key in evidence.NETWORK_KEYS},
                    backend="online", defaults4=True, defaults6=True,
                    tailnet_route=True, https4=True, https6=True)

    out = [policy("policy_before", 0, False), policy("policy_changed", 1, True),
           policy("policy_restored", 2, False),
           row("connect_before", 3, boot="b", on_boot_at_daemon_start=True, boot_waiting=True,
               boot_connect_attempts=0),
           row("connect_after", 4, boot="b", boot_connect_attempts=1, boot_connect="requested",
               boot_connect_method="tailscale_up", boot_ready_streak=3, phase="active",
               takeover_active=True),
           row("network_before", 5, phase="direct"),
           row("fault_active", 6, phase="active", takeover_active=True,
               rollback_after_remaining_seconds=None, mihomo_running=True),
           row("fault_pending", 7, phase="needs_rollback", result="critical_failures",
               last_health_failure="tailscale_not_ready"),
           row("fault_restored", 8, phase="rolled_back", takeover_active=False,
               result="critical_failures", last_health_failure="tailscale_not_ready",
               last_rollback_result="rollback_restored", rollback_checks_empty=True, mihomo_running=False)]
    out[3]["network"] = {"backend": "stopped"}
    for index in (4, 5, 8):
        out[index]["network"] = good_network()
    return out


class ResidentEvidence(unittest.TestCase):
    def verify(self, rows, manual=False, connect=False):
        return evidence.verdicts(rows, REV, not manual, not connect)

    def test_three_verdicts_and_explicit_attestation(self):
        self.assertEqual(self.verify(fixture())["verdict"], "PASS")
        self.assertEqual(self.verify(fixture(), manual=True)["verdict"], "UNKNOWN")
        self.assertEqual(self.verify(fixture(), connect=True)["verdict"], "UNKNOWN")
        rows = fixture()
        rows[-1]["network"]["https6"] = None
        self.assertEqual(self.verify(rows)["verdict"], "UNKNOWN")
        rows[-1]["network"]["https6"] = False
        self.assertEqual(self.verify(rows)["verdict"], "FAIL")

    def test_first_attempt_success_need_not_publish_pending(self):
        rows = fixture()
        rows.pop(-2)
        self.assertEqual(self.verify(rows)["verdict"], "PASS")

    def test_rollback_reason_not_inferred_from_restoration(self):
        for reason in ("manual_stop", "rollback_after", "recovered_leftovers", "ready_timeout"):
            with self.subTest(reason=reason):
                rows = fixture()
                rows[-1]["status"]["result"] = reason
                rows.pop(-2)
                self.assertEqual(self.verify(rows)["checks"]["watchdog_fault_rollback"], "FAIL")
        rows = fixture()
        rows[6]["status"]["rollback_after_remaining_seconds"] = 300
        self.assertEqual(self.verify(rows)["checks"]["watchdog_fault_rollback"], "FAIL")

    def test_stale_or_mismatched_evidence_cannot_pass(self):
        for field, value in [("trial", "different"), ("start", 7), ("revision", "b" * 40),
                             ("identity", {"boot": "a", "daemon": "restarted"})]:
            rows = fixture()
            rows[-1][field] = value
            self.assertNotEqual(self.verify(rows)["verdict"], "PASS")
        rows = fixture()
        rows[1]["status"]["on_boot_at_daemon_start"] = None
        self.assertEqual(self.verify(rows)["checks"]["saved_vs_startup_policy"], "UNKNOWN")
        rows = fixture()
        rows[4]["status"]["boot_connect_attempts"] = 0
        self.assertEqual(self.verify(rows)["checks"]["nmd_boot_connect"], "FAIL")
        for k in evidence.NETWORK_KEYS:
            rows = fixture()
            rows[-1]["network"][k] = "different"
            self.assertEqual(self.verify(rows)["checks"]["original_network_restored"], "FAIL")

    def test_route_index_tolerance_is_scoped_and_keeps_flags_and_multiplicity(self):
        row = lambda n: f"Destination Gateway Flags Netif\ndefault link#{n} UCSIg utun2\n" \
                        f"default 192.0.2.1 UGSc en0\n100.64/10 link#{n} UCS utun2"
        old, new = [evidence.route_rows(row(index)) for index in (11, 22)]
        self.assertEqual(evidence.canonical_routes(*old, True), evidence.canonical_routes(*new, True))
        self.assertNotEqual(evidence.canonical_routes(*old, False), evidence.canonical_routes(*new, False))
        doubled = copy.deepcopy(new[0]) + [("link#22", "UCSIg", "utun2")]
        self.assertNotEqual(evidence.canonical_routes(doubled, new[1], True),
                            evidence.canonical_routes(*old, True))

    def test_https_is_actual_matching_family_and_not_proxy(self):
        def run(argv):
            self.assertEqual(argv[:3], ["/usr/bin/curl", "-q", "-6"])
            self.assertEqual(argv[3:5], ["--noproxy", "*"])
            return 0, "2606:4700::1 200"
        self.assertIs(evidence.https(run, 6), True)
        self.assertIs(evidence.https(lambda argv: (0, "::ffff:1.1.1.1 200"), 6), False)
        self.assertIs(evidence.https(lambda argv: (0, "1.1.1.1 503"), 4), False)
        self.assertIsNone(evidence.https(lambda argv: None, 6))

    def test_collect_redacts_raw_values_and_uses_only_read_commands(self):
        sensitive = "private-host-example"
        calls = []

        def run(argv):
            calls.append(argv)
            mapping = {
                "kern.bootsessionuuid": "11111111-1111-1111-1111-111111111111",
                "system/" + evidence.LABEL: "pid = 100\nruns = 2\n" + sensitive,
                "status": json.dumps(dict(on_boot_configured=False, on_boot_at_daemon_start=False,
                    daemon=dict(schema_version=1, label=evidence.LABEL, phase="direct",
                                takeover_active=False, boot_rearm_pending=True,
                                on_boot=False, secret=sensitive, next_boot_rearm={"watch_ticket": sensitive}))),
                "--build": "NMD_BUILD_REVISION=" + REV + ";",
                "prefs": json.dumps({"ExitNodeID": sensitive, "ExitNodeIP": "", "ExitNodeAllowLANAccess": True, "CorpDNS": True}),
                "inet": "Destination Gateway Flags Netif\ndefault 192.0.2.3 UGSc en0\n100.64/10 link#9 UCS utun2",
                "inet6": "Destination Gateway Flags Netif\ndefault fe80::%en0 UGSc en0",
                "--json": '{"BackendState":"Running","Self":{"Online":true}}',
                "--dns": "resolver #1\n  domain : " + sensitive,
                "--proxy": "<dictionary> {\n}",
            }
            return 0, mapping[argv[-1]]

        with patch.object(evidence, "tailnet", return_value="/usr/local/bin/tailscale"):
            result = evidence.collect("network_before", b"k" * 32, "/candidate/nmd", False, run)
        self.assertNotIn(sensitive, json.dumps(result))
        self.assertNotIn("192.0.2.3", json.dumps(result))
        self.assertNotIn("mihomo_pid", result["status"])
        self.assertIs(result["status"]["boot_rearm_pending"], True)
        self.assertNotIn("next_boot_rearm", result["status"])
        self.assertEqual(result["network"]["backend"], "online")
        self.assertIsNone(result["network"]["https6"])
        self.assertNotIn("/usr/bin/curl", [x[0] for x in calls])
        self.assertIn(["/usr/bin/env", f"HOME={Path.home()}", "/candidate/nmd",
                       "macos", "daemon", "status"], calls)

    def test_cli_offline_and_wrong_platform_never_collects(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "evidence.jsonl"
            args = [sys.executable, "-B", str(SCRIPT), "verify", str(path), "--revision", REV,
                    "--no-manual-recovery", "--no-manual-connect"]
            for expected, rows in ((0, fixture()), (3, []), (1, fixture())):
                if expected == 1:
                    rows[-1]["status"]["result"] = "manual_stop"
                path.write_text("".join(json.dumps(r) + "\n" for r in rows))
                run = subprocess.run(args, capture_output=True, text=True, check=False)
                self.assertEqual(run.returncode, expected, run.stderr)
            path.write_text("not json")
            self.assertEqual(subprocess.run(args, capture_output=True).returncode, 3)
        with patch.object(evidence.sys, "platform", "linux"), patch.object(evidence, "collect") as collect:
            self.assertEqual(evidence.main(["collect", "fault_active", "--key-file", "/not-opened",
                                            "--nmd", "/not-run"]), 3)
            collect.assert_not_called()


# Raw fixtures mirror the current Rust session and native acceptance receipts.
# The sentinel result's pid is the watchdog PID, not its own.
PIN = "pre-start-20261225T000000Z.json"
TICKET = "1234567890abcdef1234567890abcdef"
DEADLINE = 140
KEY = b"f" * 32


def foreground_raw(trigger="watchdog_dead"):
    session = dict(schema_version=1, label=evidence.LABEL, phase="active",
                   result=None, snapshot_name=PIN, watch_ticket=TICKET,
                   rollback_deadline_unix=DEADLINE, acceptance_guard=True,
                   mutation_eligible=True)
    generation = dict(schema_version=1, pin=PIN, deadline_unix=DEADLINE,
                      watch_ticket=TICKET)
    ready = dict(**generation, ready=True, reason="ready", euid=0, parent_pid=10)
    active = dict(session=session, pin=dict(schema_version=1, snapshot=PIN),
                  watchdog_ready=dict(**ready, pid=20, pgid=20),
                  sentinel_ready=dict(**ready, pid=30, pgid=30, watchdog_pid=20,
                                      guarantees_restore_if_watchdog_dies=False))
    result = dict(**generation, pid=20, snapshot=PIN, result="rollback_restored",
                  guarantees_restore_if_watchdog_dies=False)
    restored = copy.deepcopy(active)
    reason = {"deadline": "rollback_after", "parent_dead": "watchdog_controller_lost"}.get(
        trigger, trigger)
    restored["session"].update(phase="rolled_back", result=reason,
                               rollback_checks=[], last_rollback_result="rollback_restored",
                               rollback_deadline_unix=None)
    if trigger in ("watchdog_dead", "watchdog_stuck"):
        restored["sentinel_result"] = dict(**result, trigger=trigger, steps=["native_session_restore"])
    else:
        restored["watchdog_result"] = dict(**result, trigger=trigger, steps=["native_session_restore"])
        restored["sentinel_result"] = dict(**result, trigger="watchdog_restored", steps=[])
    return active, restored


def foreground_fixture(trigger="watchdog_dead", raw=None):
    active, restored = raw if raw is not None else foreground_raw(trigger)
    net = dict({key: "sample-" + key for key in evidence.NETWORK_KEYS}, backend="online",
               defaults4=True, defaults6=True, tailnet_route=True, https4=True, https6=True)
    def row(step, start, data, net):
        return dict(schema=1, trial="trial", step=step, start=start, end=start + 1,
                    revision=REV, identity={"boot": "same"}, network=net,
                    foreground=evidence.foreground_receipts(data, KEY))
    return [row("foreground_before", 10, {}, net.copy()),
            row("foreground_active", 30, active, {}),
            row("foreground_restored", 200, restored, net.copy())]


class ForegroundEvidence(unittest.TestCase):
    def verify(self, rows, trigger="watchdog_dead", no_manual=True, verified_export=True):
        return evidence.foreground_verdicts(rows, REV, trigger, no_manual, verified_export)

    def test_native_actor_and_deadline_are_distinct(self):
        for trigger in sorted(evidence.FOREGROUND_TRIGGERS):
            with self.subTest(trigger=trigger):
                rows = foreground_fixture(trigger)
                result = self.verify(rows, trigger)
                self.assertEqual(result["verdict"], "PASS", result)
                self.assertEqual(result["restore_actor"], "sentinel" if trigger in (
                    "watchdog_dead", "watchdog_stuck") else "watchdog")
                self.assertEqual(self.verify(rows, trigger, False)["verdict"], "UNKNOWN")
                self.assertEqual(self.verify(rows, "watchdog_dead" if trigger == "deadline"
                                             else "deadline")["verdict"], "FAIL")
        self.assertEqual(self.verify(foreground_fixture(), verified_export=False)["verdict"], "UNKNOWN")
        rows = foreground_fixture("watchdog_stuck")
        rows[-1].update(start=180, end=181)
        self.assertEqual(self.verify(rows, "watchdog_stuck")["verdict"], "FAIL")
        rows = foreground_fixture("deadline")
        rows[-1].update(start=130, end=131)
        self.assertEqual(self.verify(rows, "deadline")["verdict"], "FAIL")
        rows = foreground_fixture("deadline")
        rows[1].update(start=140, end=141)
        self.assertEqual(self.verify(rows, "deadline")["verdict"], "FAIL")

    def test_controller_restore_is_not_claimed_by_observing_guards(self):
        active, restored = foreground_raw("watchdog_controller_lost")
        restored["watchdog_result"]["steps"] = []
        restored["session"]["result"] = "manual_stop"
        result = self.verify(foreground_fixture(raw=(active, restored)), "watchdog_controller_lost")
        self.assertEqual(result["checks"]["guard_restore_attribution"], "FAIL")
        self.assertEqual(result["checks"]["original_network_restored"], "PASS")
        self.assertEqual(result["restore_actor"], "unknown")
        active, restored = foreground_raw()
        restored["sentinel_result"]["steps"] = []
        self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "FAIL")

    def test_stale_or_wrong_generation_never_attests(self):
        for file, field, value in [
            ("session", "watch_ticket", "e" * 32), ("session", "snapshot_name", "pre-start-20261224T000000Z.json"),
            ("pin", "snapshot", "pre-start-20261224T000000Z.json"),
            ("watchdog_ready", "pid", 21), ("sentinel_ready", "watchdog_pid", 21),
            ("sentinel_result", "pid", 30), ("sentinel_result", "deadline_unix", DEADLINE + 1),
            ("sentinel_result", "pin", "pre-start-20261224T000000Z.json"),
            ("sentinel_result", "snapshot", "pre-start-20261224T000000Z.json"),
            ("sentinel_result", "watch_ticket", "e" * 32),
            ("session", "rollback_checks", ["private check text"]),
            ("session", "phase", "needs_rollback"),
            ("session", "last_rollback_result", "rollback_incomplete"),
        ]:
            with self.subTest(file=file, field=field):
                active, restored = foreground_raw()
                restored[file][field] = value
                self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "FAIL")
        active, restored = foreground_raw()
        active["sentinel_ready"]["pgid"] = 20
        restored["sentinel_ready"]["pgid"] = 20
        self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "FAIL")

    def test_missing_incomplete_or_unsafe_receipts_are_unknown(self):
        for file, field in [("sentinel_result", "steps"), ("sentinel_result", "snapshot"),
                            ("session", "watch_ticket"), ("session", "mutation_eligible")]:
            active, restored = foreground_raw()
            restored[file].pop(field)
            self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "UNKNOWN")
        active, restored = foreground_raw("deadline")
        del restored["sentinel_result"]
        self.assertEqual(self.verify(foreground_fixture("deadline", (active, restored)), "deadline")["verdict"], "UNKNOWN")
        active, restored = foreground_raw()
        del restored["sentinel_result"]
        self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "UNKNOWN")
        self.assertEqual(self.verify([])["verdict"], "UNKNOWN")
        active, restored = foreground_raw()
        restored["watchdog_result"] = None
        self.assertEqual(self.verify(foreground_fixture(raw=(active, restored)))["verdict"], "UNKNOWN")
        rows = foreground_fixture()
        rows[-1]["identity"]["boot"] = "other"
        self.assertEqual(self.verify(rows)["verdict"], "FAIL")
        rows = foreground_fixture()
        rows[-1]["network"]["https6"] = None
        self.assertEqual(self.verify(rows)["verdict"], "UNKNOWN")
        rows[-1]["network"]["https6"] = False
        self.assertEqual(self.verify(rows)["verdict"], "FAIL")

    @unittest.skipUnless(sys.platform != "win32", "POSIX read-only file checks")
    def test_private_bundle_reader_refuses_nonregular_unsafe_and_oversized_inputs(self):
        _, restored = foreground_raw()
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            file = path / evidence.FOREGROUND_FILES["session"][0]
            file.write_text(json.dumps(restored["session"]))
            file.chmod(0o600)
            self.assertEqual(evidence.private_receipts(path)["session"], restored["session"])
            file.chmod(0o644)
            self.assertEqual(evidence.private_receipts(path), {"session": None})
            file.chmod(0o600)
            link = path / evidence.FOREGROUND_FILES["pin"][0]
            link.symlink_to(file)
            self.assertIsNone(evidence.private_receipts(path)["pin"])
            link.unlink()
            import os
            os.link(file, link)
            self.assertEqual(evidence.private_receipts(path), {"session": None, "pin": None})
            link.unlink()
            file.write_bytes(b"x" * 65537)
            self.assertEqual(evidence.private_receipts(path), {"session": None})
            file.write_text('{"schema_version": 1, "schema_version": 1}')
            self.assertEqual(evidence.private_receipts(path), {"session": None})
            file.unlink()
            os.mkfifo(file, 0o600)
            self.assertEqual(evidence.private_receipts(path), {"session": None})

    def test_foreground_capture_only_reads_fixed_allowlist_and_redacts(self):
        active, _ = foreground_raw()
        active["session"]["ignored"] = "private-host"
        calls = []
        def run(argv):
            calls.append(argv)
            if argv[-1] == "--build":
                return 0, "NMD_BUILD_REVISION=" + REV + ";"
            if argv[-1] == "kern.bootsessionuuid":
                return 0, "11111111-1111-1111-1111-111111111111"
            raise AssertionError(argv)
        with patch.object(evidence, "private_receipts", return_value=active):
            row = evidence.foreground_capture("foreground_active", KEY, "/candidate/nmd", False,
                                              "/operator/export", run, clock=lambda: 30)
        serialized = json.dumps(row)
        for value in (PIN, TICKET, "private-host", "11111111-1111-1111-1111-111111111111"):
            self.assertNotIn(value, serialized)
        self.assertEqual(row["foreground"]["watchdog_ready"]["pid"], evidence.tag(KEY, "pid", 20))
        self.assertEqual(row["foreground"]["sentinel_ready"]["watchdog_pid"],
                         row["foreground"]["watchdog_ready"]["pid"])
        self.assertEqual(row["revision"], REV)
        self.assertTrue(all(command[0] in ("/usr/sbin/sysctl", evidence.INSTALLED,
                                          "/candidate/nmd") for command in calls))
        changed = copy.deepcopy(active)
        changed["session"]["phase"] = "rolled_back"
        with patch.object(evidence, "private_receipts", side_effect=[active, changed]):
            row = evidence.foreground_capture("foreground_active", KEY, "/candidate/nmd", False,
                                              "/operator/export", run, clock=lambda: 30)
        self.assertEqual(row["foreground"], {})

    def test_foreground_cli_offline(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "foreground.jsonl"
            args = [sys.executable, "-B", str(SCRIPT), "verify", str(path), "--revision", REV,
                    "--foreground-trigger", "watchdog_dead", "--no-manual-recovery", "--verified-receipt-export"]
            for expected, rows in ((0, foreground_fixture()), (3, []), (1, foreground_fixture("deadline"))):
                path.write_text("".join(json.dumps(r) + "\n" for r in rows))
                run = subprocess.run(args, capture_output=True, text=True, check=False)
                self.assertEqual(run.returncode, expected, run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
