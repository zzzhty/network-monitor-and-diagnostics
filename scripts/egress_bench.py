"""Explicit sequential latency and throughput through the running mihomo selector.

One cached node finishes before the next starts. Targets and sizes are fixed
in this module. The command never accepts a URL, never calls ``tailscale set``,
and never enables a Tailscale exit node. It selects each cached node on the
loopback controller, fetches through that controller's local HTTP proxy, then
restores the previous selection.
"""
import time
from urllib import request as urlrequest

import egress_sources

SCHEMA_VERSION = 1
SMALL_URL = "https://www.gstatic.com/generate_204"
LARGE_URL = "https://speed.cloudflare.com/__down?bytes=2097152"
SMALL_COUNT = 16
SMALL_TIMEOUT_S = 8
LARGE_TIMEOUT_S = 30
READ_CAP = 3 * 1024 * 1024


class _NoRedirect(urlrequest.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def _median(values):
    ordered = sorted(values)
    if not ordered:
        return None
    middle = len(ordered) // 2
    if len(ordered) % 2:
        return ordered[middle]
    return int(round((ordered[middle - 1] + ordered[middle]) / 2))


def local_http_proxy(value):
    """The running core's loopback HTTP listener. Not a remote address."""
    document = egress_sources.Controller(value).exchange("GET", "/configs")
    if not isinstance(document, dict):
        raise egress_sources.SourceError("bench_proxy_unavailable")
    port = document.get("mixed-port")
    if port in (None, 0):
        port = document.get("port")
    if type(port) is not int or not 1 <= port <= 65535:
        raise egress_sources.SourceError("bench_proxy_unavailable")
    return f"http://127.0.0.1:{port}"


def fetch_through_proxy(proxy, url, kind):
    """One GET. Exception text stays inside this process."""
    timeout = LARGE_TIMEOUT_S if kind == "large" else SMALL_TIMEOUT_S
    opener = urlrequest.build_opener(
        urlrequest.ProxyHandler({"http": proxy, "https": proxy}),
        _NoRedirect(),
    )
    started = time.perf_counter()
    try:
        with opener.open(urlrequest.Request(
                url, method="GET",
                headers={"Cache-Control": "no-store", "Accept": "*/*", "User-Agent": "nmd-bench"}),
                timeout=timeout) as response:
            ttfb_ms = int(round((time.perf_counter() - started) * 1000))
            status = getattr(response, "status", None) or response.getcode()
            if type(status) is not int or not 200 <= status < 400:
                elapsed = int(round((time.perf_counter() - started) * 1000))
                return {"status": "failed", "error": "http_status", "ttfb_ms": ttfb_ms,
                        "total_ms": elapsed, "bytes": 0}
            size = 0
            while size < READ_CAP:
                block = response.read(min(65536, READ_CAP - size))
                if not block:
                    break
                size += len(block)
            total_ms = max(1, int(round((time.perf_counter() - started) * 1000)))
            return {"status": "ok", "ttfb_ms": ttfb_ms, "total_ms": total_ms, "bytes": size}
    except (OSError, ValueError, TimeoutError, urlrequest.URLError):
        elapsed = max(0, int(round((time.perf_counter() - started) * 1000)))
        return {"status": "failed", "error": "fetch_failed", "ttfb_ms": None,
                "total_ms": elapsed, "bytes": 0}


def _phase(samples):
    ok = [item["total_ms"] for item in samples if item.get("status") == "ok" and type(item.get("total_ms")) is int]
    return {"count": len(samples), "ok": len(ok), "median_ms": _median(ok)}


def measure(fetch, *, small_count=SMALL_COUNT):
    """Warmup, then small requests, then one large download. Never concurrent."""
    if type(small_count) is not int or not 1 <= small_count <= 32:
        raise egress_sources.SourceError("invalid_bench_count")
    fetch(SMALL_URL, "warmup")
    small = [fetch(SMALL_URL, "small") for _ in range(small_count)]
    large = fetch(LARGE_URL, "large")
    large_view = {"status": large.get("status"), "ttfb_ms": large.get("ttfb_ms"),
                  "total_ms": large.get("total_ms"), "bytes": large.get("bytes") or 0}
    if large.get("status") == "ok" and large_view["bytes"] and large_view["total_ms"]:
        large_view["bytes_per_second"] = int(round(large_view["bytes"] * 1000 / large_view["total_ms"]))
    else:
        large_view["error"] = large.get("error") or "fetch_failed"
        large_view["bytes_per_second"] = None
    small_view = _phase(small)
    return {"latency_ms": small_view["median_ms"], "small": small_view, "large": large_view}


def bench_nodes(names, *, selected, select, fetch, small_count=SMALL_COUNT):
    """Select each name, measure it, then put the previous selection back."""
    rows = []
    restored = selected is None
    try:
        for name in names:
            try:
                select(name)
            except egress_sources.SourceError as exc:
                rows.append({"node": name, "status": "failed", "error": str(exc)})
                continue
            try:
                rows.append(dict(measure(fetch, small_count=small_count), node=name, status="ok"))
            except egress_sources.SourceError as exc:
                rows.append({"node": name, "status": "failed", "error": str(exc)})
    finally:
        if selected is not None:
            select(selected)
            restored = True
    return {"schema_version": SCHEMA_VERSION, "restored": restored, "nodes": rows}


def run(directory, fetch=None, small_count=SMALL_COUNT):
    value = egress_sources.Store(directory).load()
    names = sorted(egress_sources.inventory(value))
    if not names:
        raise egress_sources.SourceError("node_not_found")
    proxy = local_http_proxy(value)
    selected = value.get("selected") if value.get("selected") in names else None
    store = egress_sources.Store(directory)

    def select(name):
        egress_sources.select(store, name, deferred=False)

    def default_fetch(url, kind):
        return fetch_through_proxy(proxy, url, kind)

    return bench_nodes(names, selected=selected, select=select,
                       fetch=fetch or default_fetch, small_count=small_count)
