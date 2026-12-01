"""Sequential bench ordering and selector restore. No live network."""
import unittest

import egress_bench


class BenchOrderTests(unittest.TestCase):
    def test_nodes_run_one_at_a_time_and_the_previous_selection_returns(self):
        calls = []

        def select(name):
            calls.append(("select", name))

        def fetch(url, kind):
            calls.append((kind, url))
            size = 1000 if kind == "large" else 0
            return {"status": "ok", "ttfb_ms": 5, "total_ms": 20, "bytes": size}

        result = egress_bench.bench_nodes(
            ["nmd-b", "nmd-a"], selected="nmd-a", select=select, fetch=fetch, small_count=2)
        self.assertEqual(result["restored"], True)
        self.assertEqual([name for kind, name in calls if kind == "select"], ["nmd-b", "nmd-a", "nmd-a"])
        kinds = [kind for kind, _ in calls if kind != "select"]
        self.assertEqual(kinds, ["warmup", "small", "small", "large", "warmup", "small", "small", "large"])
        self.assertEqual([row["node"] for row in result["nodes"]], ["nmd-b", "nmd-a"])
        self.assertEqual(result["nodes"][0]["latency_ms"], 20)
        self.assertEqual(result["nodes"][0]["large"]["bytes_per_second"], 50000)
        self.assertTrue(all(item[1] in {egress_bench.SMALL_URL, egress_bench.LARGE_URL}
                            for item in calls if item[0] != "select"))

    def test_a_failed_node_still_restores_the_selector(self):
        seen = []

        def select(name):
            seen.append(name)
            if name == "nmd-b":
                raise egress_bench.egress_sources.SourceError("node_not_deployed_apply_first")

        def fetch(url, kind):
            return {"status": "ok", "ttfb_ms": 1, "total_ms": 4, "bytes": 10 if kind == "large" else 0}

        result = egress_bench.bench_nodes(
            ["nmd-a", "nmd-b"], selected="nmd-a", select=select, fetch=fetch, small_count=1)
        self.assertEqual(seen, ["nmd-a", "nmd-b", "nmd-a"])
        self.assertEqual(result["nodes"][1]["error"], "node_not_deployed_apply_first")
        self.assertEqual(result["restored"], True)

    def test_count_outside_the_cap_is_rejected(self):
        with self.assertRaises(egress_bench.egress_sources.SourceError):
            egress_bench.measure(lambda url, kind: {"status": "ok", "total_ms": 1, "bytes": 1},
                                 small_count=0)


if __name__ == "__main__":
    unittest.main()
