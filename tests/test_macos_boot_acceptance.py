"""Offline observations for the isolated macOS boot trial."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import macos_boot_acceptance as boot
import macos_resident_evidence as evidence

OLD = "11111111-1111-1111-1111-111111111111"
NEW = "22222222-2222-2222-2222-222222222222"


def sample(session, index):
    return dict(boot_session=session, paths={"default": "utun0", "peer": "utun0"},
                tables={"inet": [["default", f"link#{index}", "utun0", False],
                                 ["100.64/10", f"link#{index}", "utun0", False],
                                 ["default", "192.0.2.1", "en0", True]],
                        "inet6": [["default", "fe80::1%en0", "en0", False]]},
                ordinary_family=[4, 6], https="200", peer_tcp=True)


class BootAcceptance(unittest.TestCase):
    def test_proxy_switch_requires_the_original_scope_and_unchanged_disabled_services(self):
        key = bytes(range(32))
        vpn = "<dictionary> {\n  FTPPassive : 1\n}"
        wifi = ("<dictionary> {\n  ExceptionsList : <array> {\n    0 : private.test\n  }\n"
                "  FTPPassive : 1\n  HTTPEnable : 0\n  HTTPSEnable : 0\n"
                "  ProxyAutoConfigEnable : 0\n  SOCKSEnable : 0\n}")

        def observed(raw):
            return evidence.tag(key, "proxy", evidence.scutil(lambda _: (0, raw), "--proxy"))

        def scopes(raw=wifi, interface="en0"):
            def run(argv):
                self.assertEqual(argv[:3], ["/usr/sbin/scutil", "--proxy", "interface"])
                if argv[-1] == "utun0":
                    return 0, f"interface = utun0\n\nproxy #1\n{vpn}\n"
                self.assertEqual(argv[-1], "en0")
                return (0, f"interface = {interface}\n\nproxy #1\n{raw}\n") if raw else None
            return boot.proxy_scopes(before, key, run)

        before = dict(sample(NEW, 15), proxy=observed(vpn), service_count=3,
                      service_settings="original", service_proxies_off=True)
        live = copy.deepcopy(before)
        live["paths"]["default"] = "en0"
        live["tables"]["inet"][0][3] = True
        live["tables"]["inet"][2][3] = False
        live["proxy"] = observed(wifi)
        original = scopes()
        check = boot.active_proxy_check(before, live, original)
        self.assertTrue(check["same_proxy"])
        self.assertFalse(check["same_dictionary"])
        self.assertTrue(boot.active_proxy_check(before, before, {})["same_proxy"])
        self.assertNotIn("private.test", json.dumps([check, original]))
        # Keep comparing the whole dictionary for recovery and the same default.
        self.assertIn("proxy", boot.differences(before, live))
        for change in ({"paths": before["paths"], "tables": before["tables"]},
                       {"tables": before["tables"]}, {"service_proxies_off": False},
                       {"service_count": 2}, {"service_settings": "changed"},
                       {"service_settings": None}, {"proxy": None},
                       {"proxy": observed(wifi.replace("private.test", "changed.test"))}):
            with self.subTest(change=list(change)):
                self.assertFalse(boot.active_proxy_check(before, dict(live, **change), original)["same_proxy"])
        for raw in (None, wifi.replace("HTTPEnable : 0", "HTTPEnable : 1"),
                    wifi.replace("HTTPEnable : 0", "HTTPEnable : ?"),
                    wifi.replace("HTTPEnable : 0", "HTTPEnable : 0\nHTTPEnable : 0"),
                    "<dictionary> {\n}", wifi + "\nproxy #2\n" + vpn):
            self.assertFalse(boot.active_proxy_check(before, dict(live, proxy=observed(raw or wifi)),
                                                     scopes(raw))["same_proxy"])
        self.assertFalse(boot.active_proxy_check(before, live, scopes(interface="utun3"))["same_proxy"])
        self.assertFalse(boot.active_proxy_check(before, live, {})["same_proxy"])

    def test_all_services_need_explicit_negative_proxy_flags_without_logging_settings(self):
        def service(override=None):
            def run(argv):
                if argv[1] == "-listallnetworkservices":
                    return 0, "Header\nWi-Fi\nVPN\n"
                if override and argv[1] == override[0] and argv[2] == "VPN":
                    return override[1]
                if argv[1] == "-getproxyautodiscovery":
                    return 0, "Auto Proxy Discovery: Off\n"
                return 0, "Enabled: No\nServer: private.test\n"
            return boot.proxy_services(bytes(range(32)), run)
        ok = service()
        self.assertEqual(ok["service_count"], 2)
        self.assertTrue(ok["service_proxies_off"])
        self.assertNotIn("private.test", json.dumps(ok))
        for verb in ("webproxy", "securewebproxy", "socksfirewallproxy", "autoproxyurl",
                     "proxyautodiscovery"):
            self.assertFalse(service(("-get" + verb, (0, "Enabled: Yes")))["service_proxies_off"])
        for bad in ("Enabled: No\nEnabled: Yes", "Unknown"):
            self.assertFalse(service(("-getwebproxy", (0, bad)))["service_proxies_off"])
        self.assertNotEqual(ok["service_settings"],
                            service(("-getproxybypassdomains", (0, "*.example.test")))["service_settings"])
        with self.assertRaises(ValueError):
            service(("-getsocksfirewallproxy", None))

    def test_reboot_only_excuses_link_numbers_not_the_apple_family_loss(self):
        pre, post = sample(OLD, 21), sample(NEW, 15)
        post["ordinary_family"] = [4]
        self.assertEqual(boot.differences(pre, post, cross_boot=True), ["ordinary_family"])
        self.assertEqual(post["tables"]["inet"][0][1], "link#15")
        with self.assertRaises(ValueError):
            boot.differences(pre, post)
        post["boot_session"] = OLD
        self.assertEqual(boot.differences(pre, post), ["ordinary_family", "tables"])
        with self.assertRaises(ValueError):
            boot.differences(pre, post, cross_boot=True)
        post["boot_session"] = ""
        with self.assertRaises(ValueError):
            boot.differences(pre, post, cross_boot=True)

    def test_reboot_preserves_route_ownership_and_connectivity(self):
        pre = sample(OLD, 21)
        for row, col, value in [(0, 2, "utun8"), (1, 3, True), (1, 1, "link#7"),
                                (2, 1, "192.0.2.9"), (0, 0, "other")]:
            post = sample(NEW, 15)
            post["tables"]["inet"][row][col] = value
            self.assertIn("tables", boot.differences(pre, post, cross_boot=True))
        for key, value in [("paths", {}), ("https", "503"), ("peer_tcp", False)]:
            post = sample(NEW, 15)
            post[key] = value
            self.assertIn(key, boot.differences(pre, post, cross_boot=True))
        post = sample(NEW, 15)
        post["tables"]["inet6"][0][1] = "fe80::2%en0"
        self.assertIn("tables", boot.differences(pre, post, cross_boot=True))

    def test_verified_ipv6_gain_is_allowed_only_across_boot(self):
        before, after = sample(OLD, 21), sample(NEW, 15)
        before["dual_stack"] = dict(system_families=[4, 6], a_present=True,
                                    aaaa_present=True, https6="unreachable",
                                    real_ipv6_path_verified=False, complete=True)
        after["dual_stack"] = dict(before["dual_stack"], https6="ipv6",
                                   real_ipv6_path_verified=True)
        self.assertEqual(boot.differences(before, after, cross_boot=True), [])
        same = dict(after, boot_session=OLD, tables=before["tables"])
        self.assertEqual(boot.differences(before, same), ["dual_stack"])
        self.assertEqual(boot.differences(after, before, cross_boot=True), ["dual_stack"])
        for key, value in [("complete", False), ("real_ipv6_path_verified", False),
                           ("https6", "mapped_or_ipv4"), ("aaaa_present", False),
                           ("a_present", False), ("system_families", [6])]:
            bad = copy.deepcopy(after)
            bad["dual_stack"][key] = value
            self.assertIn("dual_stack", boot.differences(before, bad, cross_boot=True))
        before["ordinary_family"] = [4]
        before["dual_stack"].update(system_families=[4], aaaa_present=False,
                                    https6="mapped_or_ipv4")
        self.assertEqual(boot.differences(before, after, cross_boot=True), [])
        self.assertEqual(boot.differences(after, before, cross_boot=True),
                         ["dual_stack", "ordinary_family"])
        after["prefs"] = "changed"
        self.assertEqual(boot.differences(before, after, cross_boot=True), ["prefs"])
        before["dual_stack"]["complete"] = False
        self.assertIn("dual_stack", boot.differences(before, after, cross_boot=True))

    def test_dns_and_ipv6_are_independent_and_redacted(self):
        def probe(answer, remote, code=0):
            def run(argv, **kw):
                self.assertLessEqual(kw["timeout"], 5)
                if argv[0] == "/usr/bin/python3":
                    return subprocess.CompletedProcess(argv, 0, "4 6")
                if argv[0] == "/usr/bin/dig":
                    text = ";; ->>HEADER<<- opcode: QUERY, status: NOERROR, id: 1\n"
                    text += "www.apple.com. 300 IN A 192.0.2.5" if "A" in argv else answer
                    return subprocess.CompletedProcess(argv, 0, text)
                self.assertIn("-6", argv)
                self.assertIn("--noproxy", argv)
                return subprocess.CompletedProcess(argv, code, remote+" 200")
            return boot.dual_stack(run)
        peer = "2606:4700:4700::1111"
        aaaa = "www.apple.com. 30 IN AAAA " + peer
        ok = probe(aaaa, peer)
        self.assertTrue(ok["real_ipv6_path_verified"])
        self.assertTrue(ok["a_present"])
        self.assertEqual(ok["system_families"], [4, 6])
        self.assertNotIn(peer, json.dumps(ok))
        self.assertFalse(probe(aaaa, "::ffff:192.0.2.8")["real_ipv6_path_verified"])
        self.assertFalse(probe(aaaa, peer, 7)["real_ipv6_path_verified"])
        absent = probe("", "", 6)
        self.assertFalse(absent["aaaa_present"])
        self.assertFalse(absent["real_ipv6_path_verified"])
        self.assertFalse(boot.dual_stack(lambda *a, **k: self._timeout())["complete"])

    @staticmethod
    def _timeout():
        raise subprocess.TimeoutExpired("private data", 2)

    def test_timeout_diagnostics_do_not_turn_partial_transfers_into_success(self):
        peer = "2606:4700:4700::1111"
        def probe(code, status, timings):
            def run(argv, **kw):
                if argv[0] == "/usr/bin/python3":
                    return subprocess.CompletedProcess(argv, 0, "4 6")
                if argv[0] == "/usr/bin/dig":
                    kind = argv[-1]
                    ip = peer if kind == "AAAA" else "192.0.2.1"
                    return subprocess.CompletedProcess(argv, 0,
                        ";; ->>HEADER<<- opcode: QUERY, status: NOERROR, id: 1\n"
                        f"www.apple.com. 30 IN {kind} {ip}")
                addr = peer if status else ""
                return subprocess.CompletedProcess(argv, code,
                    f"{addr} {status or '000'} {timings}", "private diagnostic")
            return boot.dual_stack(run)

        for code, timings, stage in [(6, "0 0 0 0 0.1", "dns"),
                                     (7, "0.1 0 0 0 0.2", "connect"),
                                     (28, "0.1 0.2 0 0 3", "tls"),
                                     (28, "0.1 0.2 0.3 0 3", "first_byte"),
                                     (28, "0.1 0.2 0.3 0.4 3", "transfer")]:
            failed = probe(code, "200" if stage == "transfer" else None, timings)
            self.assertFalse(failed["real_ipv6_path_verified"])
            self.assertEqual(failed["https6"], "unreachable")
            detail = failed["https6_failure"]
            self.assertEqual((detail["curl_rc"], detail["stage"]), (code, stage))
            self.assertNotIn(peer, json.dumps(failed))
            self.assertNotIn("private", json.dumps(failed))
        self.assertEqual(detail["http_status"], 200)
        self.assertEqual(detail["seconds"]["total"], 3)
        slower = probe(28, "200", "0.2 0.3 0.4 0.5 3")
        self.assertEqual(boot.outcome(failed, [dict(offset=n, elapsed=n, probe=slower)
                                               for n in boot.OFFSETS]), "matched")
        success = probe(0, "200", "0.1 0.2 0.3 0.4 1")
        self.assertTrue(success["real_ipv6_path_verified"])
        before = dict(sample(OLD, 21), dual_stack=failed)
        after = dict(sample(NEW, 15), dual_stack=success)
        self.assertEqual(boot.differences(before, after, cross_boot=True), [])
        self.assertEqual(boot.differences(before, dict(before, dual_stack=success)), ["dual_stack"])
        rows = [dict(offset=n, elapsed=n, probe=success) for n in boot.OFFSETS]
        rows[1]["probe"] = failed
        self.assertEqual(boot.outcome(success, rows), "transient")

    def test_timed_rechecks_preserve_first_failure_and_use_absolute_offsets(self):
        now = [100]
        calls = []
        def read():
            calls.append(now[0] - 100)
            now[0] += 2
            return {"aaaa_present": len(calls) > 2, "complete": True}
        samples = list(boot.rechecks(100, read, clock=lambda: now[0],
                                     sleep=lambda n: now.__setitem__(0, now[0]+n)))
        self.assertEqual(calls, [5, 15, 30, 60])
        baseline = {"aaaa_present": True, "complete": True}
        self.assertEqual(boot.outcome(baseline, samples), "transient")
        self.assertEqual(boot.outcome(baseline, samples[:-1]), "incomplete")
        self.assertEqual(boot.outcome(baseline, samples[::-1]), "incomplete")
        failed = copy.deepcopy(samples)
        failed[-1]["probe"]["aaaa_present"] = False
        self.assertEqual(boot.outcome(baseline, failed), "unstable")
        failed[-2]["probe"]["aaaa_present"] = False
        self.assertEqual(boot.outcome(baseline, failed), "persistent")
        for item in failed:
            item["probe"]["aaaa_present"] = True
        self.assertEqual(boot.outcome(baseline, failed), "matched")
        failed[0]["elapsed"] += 4
        self.assertEqual(boot.outcome(baseline, failed), "incomplete")
        with self.assertRaises(ValueError):
            boot.differences(sample(NEW, 15), {})

    def test_release_requires_a_complete_sample_while_still_waiting(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            state = Path(tmp)
            hold = state / "boot-baseline.pending"
            hold.touch()
            waiting = dict(phase="direct", boot_waiting=True, takeover_active=False,
                           boot_reason="waiting_for_boot_baseline")
            def complete():
                self.assertTrue(hold.exists())
                return {"dual_stack": {"complete": True}}
            with self.assertRaises(ValueError):
                boot.capture_before_handoff(state, lambda: waiting,
                                            lambda: {"dual_stack": {"complete": False}})
            cancelled = iter([waiting, dict(waiting, boot_waiting=False)])
            with self.assertRaises(ValueError):
                boot.capture_before_handoff(state, lambda: next(cancelled), complete)
            self.assertTrue(hold.exists())
            boot.capture_before_handoff(state, lambda: waiting, complete)
            self.assertFalse(hold.exists())
