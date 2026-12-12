"""Private source registry and explicit egress operations; no daemon or service control.

Only this module handles subscription URLs. Public views are allowlists, never
redacted copies of arbitrary provider/controller responses. Runtime files contain
node credentials and are private deployment inputs, not diagnostic exports.
"""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import http.client
import ipaddress
import json
import math
import os
from pathlib import Path
import re
import secrets
import stat
import sys
import tempfile
import time
import unicodedata
from urllib.parse import quote, urlencode, urlsplit

GROUP = "NMD-EXIT"
ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES = 2 * 1024 * 1024
MAX_NODES = 256
TAILNET = (ipaddress.ip_network("100.64.0.0/10"), ipaddress.ip_network("fd7a:115c:a1e0::/48"))
NODE_TYPES = {"socks5", "http", "ss", "ssr", "vmess", "vless", "trojan", "hysteria", "hysteria2", "tuic", "snell", "anytls"}
# Protocol data only. In particular, no filesystem certificates, dialer chains,
# routing marks, interface overrides, health checks or provider URLs are imported.
NODE_FIELDS = set("name type server port username password udp tls sni servername cipher uuid alterId network alpn client-fingerprint fingerprint skip-cert-verify flow packet-encoding obfs obfs-password protocol protocol-param obfs-param plugin plugin-opts ws-opts grpc-opts h2-opts http-opts reality-opts smux tfo fast-open udp-over-tcp udp-over-tcp-version up down auth auth-str recv-window recv-window-conn disable-mtu-discovery reduce-rtt request-timeout heartbeat-interval disable-sni fast-open version congestion-controller udp-relay-mode zero-rtt-handshake".split())
FORBIDDEN = {"interface-name", "routing-mark", "dialer-proxy", "certificate", "private-key", "ca", "ca-str"}
# Manual single-node latency checks only. The test URL is a fixed constant and
# never client-supplied. `bench` is a separate explicit sequential run; neither
# command probes in the background.
DELAY_TEST_URL = "https://www.gstatic.com/generate_204"
DELAY_TEST_TIMEOUT_MS = 5000
DELAY_HTTP_TIMEOUT = 6
# Opt-in automatic failover between explicitly pinned candidates ordered by
# preference (2..8). No batch testing, no background refresh; the monitor
# collector drives one evaluation per cycle and every switch goes through the
# same select() path as the CLI.
AUTO_DEFAULTS = {"fail_after": 3, "recover_after": 2, "cooldown": 2}
AUTO_MAX_CANDIDATES = 8
LEGACY_AUTO_KEYS = {"enabled", "paused", "primary", "tailnet", "subscription",
                    "fail_after", "recover_after", "cooldown"}
V2_AUTO_KEYS = {"version", "enabled", "paused", "primary", "secondary",
                "fail_after", "recover_after", "cooldown"}
AUTO_KEYS = {"version", "enabled", "paused", "candidates",
             "fail_after", "recover_after", "cooldown"}


class SourceError(RuntimeError):
    """Messages are fixed error codes: never interpolate untrusted inputs."""


class ControllerProbeError(SourceError):
    """No trustworthy node result; keep the public delay error opaque."""


def encode(value):
    """Compact canonical JSON. Node ids hash these bytes, so spacing stays fixed."""
    return json.dumps(value, ensure_ascii=True, sort_keys=True, allow_nan=False).encode()


def format_cli(value):
    """Indented JSON for short command results. Digests and files keep encode()."""
    return json.dumps(value, ensure_ascii=False, sort_keys=True, indent=2, allow_nan=False)


def encode_registry(value):
    """Indented registry document for inspection and hand edits. Not a digest."""
    return (json.dumps(value, ensure_ascii=True, sort_keys=True, indent=2, allow_nan=False) + "\n").encode()


def identifier(value):
    if not isinstance(value, str) or not re.fullmatch(r"[a-z][a-z0-9-]{0,31}", value):
        raise SourceError("invalid_source_id")
    return value


def _private_file(path, owner=None, private=True):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        info = os.fstat(fd)
        if (not stat.S_ISREG(info.st_mode) or info.st_nlink != 1
                or (owner is not None and info.st_uid != owner)
                or (private and stat.S_IMODE(info.st_mode) & 0o077)
                or info.st_size > MAX_BYTES):
            raise SourceError("unsafe_private_file")
        with os.fdopen(fd, "rb", closefd=False) as stream:
            data = stream.read(MAX_BYTES + 1)
        if len(data) > MAX_BYTES:
            raise SourceError("input_too_large")
        return data
    finally:
        os.close(fd)


def _owner():
    # Explicit network apply may have crossed sudo; no credentials in argv/env.
    return int(os.environ.get("SUDO_UID", "0")) if os.geteuid() == 0 else os.geteuid()


def _mkdir_private(path, mode):
    """Create only the missing directories, then force ``mode`` on those new ones.

    ``Path.mkdir(parents=True)`` applies ``mode`` only to the leaf and still
    masks every component with the process umask, so umask 002 leaves a new
    parent group-writable. Later checks then reject the directory this call
    just created. Existing directories are left untouched: an untrusted mode
    is a refusal, not something to chmod. Symlinks are not followed.
    """
    path = Path(path)
    missing = []
    current = path
    while True:
        try:
            info = current.lstat()
        except FileNotFoundError:
            missing.append(current)
            parent = current.parent
            if parent == current:
                break
            current = parent
            continue
        if stat.S_ISLNK(info.st_mode):
            raise SourceError("unsafe_source_directory")
        break
    for directory in reversed(missing):
        try:
            os.mkdir(directory, mode)
        except FileExistsError:
            info = directory.lstat()
            if stat.S_ISLNK(info.st_mode) or not stat.S_ISDIR(info.st_mode):
                raise SourceError("unsafe_source_directory")
            continue
        flags = os.O_RDONLY
        if hasattr(os, "O_DIRECTORY"):
            flags |= os.O_DIRECTORY
        if hasattr(os, "O_NOFOLLOW"):
            flags |= os.O_NOFOLLOW
        fd = os.open(directory, flags)
        try:
            os.fchmod(fd, mode)
        finally:
            os.close(fd)


def _directory(path, create=False):
    path = Path(path)
    if not path.is_absolute() or ".." in path.parts:
        raise SourceError("unsafe_source_directory")
    if path == ROOT or ROOT in path.parents:
        raise SourceError("private_sources_must_be_outside_checkout")
    for part in reversed((path, *path.parents)):
        if part.is_symlink():
            raise SourceError("unsafe_source_directory")
        if part.exists():
            info = part.stat()
            if (not stat.S_ISDIR(info.st_mode) or info.st_uid not in {0, _owner()}
                    or (info.st_mode & 0o022 and not (info.st_uid == 0 and info.st_mode & stat.S_ISVTX))):
                raise SourceError("unsafe_source_directory")
    if create:
        _mkdir_private(path, 0o700)
    if path.exists() and (path.stat().st_uid not in {os.geteuid(), _owner()}
                          or path.stat().st_mode & 0o077):
        raise SourceError("source_directory_must_be_private")
    return path


def atomic_write(path, data):
    """Do not repair or follow an existing unsafe destination."""
    path = Path(path)
    if path.exists() or path.is_symlink():
        _private_file(path, owner=path.parent.stat().st_uid)
    fd, name = tempfile.mkstemp(prefix=".nmd-", dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(name, path)
    finally:
        if os.path.exists(name):
            os.unlink(name)


class Store:
    def __init__(self, directory):
        self.directory = Path(directory)

    @property
    def path(self):
        return self.directory / "sources.json"

    def load(self):
        _directory(self.directory)
        if not self.path.exists() and not self.path.is_symlink():
            return {"schema_version": 1, "sources": {}, "cache": {}, "selected": None}
        value = json.loads(_private_file(self.path, owner=self.directory.stat().st_uid))
        if (not isinstance(value, dict) or value.get("schema_version") != 1
                or not isinstance(value.get("sources"), dict) or not isinstance(value.get("cache"), dict)):
            raise SourceError("invalid_source_registry")
        for key, source in value["sources"].items():
            identifier(key)
            validate_source(source)
        if "auto" in value:
            validate_auto(value)
        return value

    @contextmanager
    def edit(self, migrate_auto=True):
        _directory(self.directory, create=True)
        lock = self.directory / ".lock"
        fd = os.open(lock, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
        try:
            info = os.fstat(fd)
            if (not stat.S_ISREG(info.st_mode) or info.st_nlink != 1
                    or info.st_uid != os.geteuid() or info.st_mode & 0o077):
                raise SourceError("unsafe_source_lock")
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                raise SourceError("source_operation_busy") from None
            value = self.load()
            if migrate_auto and "auto" in value:
                value["auto"] = _policy(value["auto"])
            if "controller" not in value:
                value["controller"] = {"url": "http://127.0.0.1:9090", "secret": secrets.token_urlsafe(32)}
            yield value
            if "auto" in value:
                validate_auto(value)
            document = encode_registry(value)
            if len(document) > MAX_BYTES:
                raise SourceError("registry_too_large")
            atomic_write(self.path, document)
        finally:
            os.close(fd)


def channel_name(value):
    if (not isinstance(value, str) or not value.strip() or len(value) > 128
            or any(ord(char) < 32 or ord(char) == 127 for char in value)):
        raise SourceError("invalid_channel_name")
    return value


def _source_identity(source):
    # Preserve the exact legacy digest input, excluding new display-only data.
    return {key: item for key, item in source.items() if key != "display_name"}


def validate_source(value):
    if not isinstance(value, dict):
        raise SourceError("invalid_source")
    kind = value.get("kind")
    allowed = {"kind", "expected_egress_ip", "display_name"}
    if "display_name" in value:
        channel_name(value["display_name"])
    if kind in {"tailnet", "proxy"}:
        allowed |= {"server", "port", "username", "password", "udp"}
        try:
            address = ipaddress.ip_address(value["server"])
        except (ValueError, KeyError, TypeError):
            raise SourceError("tailnet_requires_literal_tailnet_ip" if kind == "tailnet"
                              else "proxy_requires_literal_non_tailnet_ip") from None
        is_tailnet = any(address in network for network in TAILNET)
        if kind == "tailnet" and not is_tailnet:
            raise SourceError("tailnet_requires_literal_tailnet_ip")
        ordinary_address = getattr(address, "ipv4_mapped", None) or address
        if kind == "proxy" and (any(ordinary_address in network for network in TAILNET)
                                or getattr(address, "scope_id", None)
                                or ordinary_address.is_loopback or ordinary_address.is_link_local
                                or ordinary_address.is_multicast or ordinary_address.is_unspecified):
            raise SourceError("proxy_requires_literal_non_tailnet_ip")
        if type(value.get("port")) is not int or not 1 <= value["port"] <= 65535:
            raise SourceError("invalid_proxy_port")
        if "udp" in value and type(value["udp"]) is not bool:
            raise SourceError("invalid_proxy_udp")
        for key in ("username", "password"):
            if key in value and (not isinstance(value[key], str) or len(value[key]) > 4096):
                raise SourceError("invalid_proxy_credential")
    elif kind == "subscription":
        allowed.add("url")
        try:
            if not isinstance(value.get("url"), str):
                raise ValueError()
            parsed = urlsplit(value["url"])
            if (parsed.scheme != "https" or not parsed.hostname or parsed.username is not None
                    or parsed.password is not None or parsed.fragment or parsed.port not in (None, 443)
                    or any(ord(c) <= 32 or ord(c) == 127 for c in value["url"])):
                raise ValueError()
        except (KeyError, ValueError, TypeError):
            raise SourceError("subscription_requires_https_url") from None
    else:
        raise SourceError("unsupported_source_kind")
    if set(value) - allowed:
        raise SourceError("unsupported_source_field")
    if value.get("expected_egress_ip") is not None:
        try:
            ipaddress.ip_address(value["expected_egress_ip"])
        except (ValueError, TypeError):
            raise SourceError("invalid_expected_egress_ip") from None
    return value


def _v1_to_v2(auto):
    first = auto["primary"]
    second = "tailnet" if first == "subscription" else "subscription"
    return {"version": 2, "enabled": auto["enabled"], "paused": auto["paused"],
            "primary": dict(auto[first]), "secondary": dict(auto[second]),
            **{key: auto[key] for key in AUTO_DEFAULTS}}


def _v2_to_v3(auto):
    return {"version": 3, "enabled": auto["enabled"], "paused": auto["paused"],
            "candidates": [dict(auto["primary"]), dict(auto["secondary"])],
            **{key: auto[key] for key in AUTO_DEFAULTS}}


def _policy(auto):
    """An in-memory view; only an explicit Store.edit persists the conversion."""
    if isinstance(auto, dict) and set(auto) == LEGACY_AUTO_KEYS:
        auto = _v1_to_v2(auto)
    if isinstance(auto, dict) and set(auto) == V2_AUTO_KEYS and auto.get("version") == 2:
        auto = _v2_to_v3(auto)
    return auto


def _validate_auto_pin(pin, value, kind=None):
    if not isinstance(pin, dict) or set(pin) != {"source", "node"}:
        raise SourceError("invalid_auto")
    try:
        identifier(pin["source"])
    except SourceError:
        raise SourceError("invalid_auto") from None
    source = value["sources"].get(pin["source"])
    if source is None or (kind is not None and source["kind"] != kind):
        raise SourceError("invalid_auto")
    if (not isinstance(pin["node"], str)
            or not re.fullmatch(r"nmd-" + re.escape(pin["source"]) + r"-[a-f0-9]{20}", pin["node"])):
        raise SourceError("invalid_auto")


def validate_auto(value):
    auto = value["auto"]
    legacy = isinstance(auto, dict) and set(auto) == LEGACY_AUTO_KEYS
    v2 = isinstance(auto, dict) and set(auto) == V2_AUTO_KEYS
    if not isinstance(auto, dict) or (not legacy and not v2 and set(auto) != AUTO_KEYS):
        raise SourceError("invalid_auto")
    if type(auto["enabled"]) is not bool or type(auto["paused"]) is not bool:
        raise SourceError("invalid_auto")
    if legacy:
        if auto["primary"] not in ("tailnet", "subscription"):
            raise SourceError("invalid_auto")
        for role in ("tailnet", "subscription"):
            _validate_auto_pin(auto[role], value, kind=role)
    elif v2:
        if type(auto["version"]) is not int or auto["version"] != 2:
            raise SourceError("invalid_auto")
        for role in ("primary", "secondary"):
            _validate_auto_pin(auto[role], value)
    else:
        if type(auto["version"]) is not int or auto["version"] != 3:
            raise SourceError("invalid_auto")
        candidates = auto["candidates"]
        if (not isinstance(candidates, list)
                or not 2 <= len(candidates) <= AUTO_MAX_CANDIDATES):
            raise SourceError("invalid_auto")
        for pin in candidates:
            _validate_auto_pin(pin, value)
    policy = _policy(auto)
    if len({pin["node"] for pin in policy["candidates"]}) != len(policy["candidates"]):
        raise SourceError("invalid_auto")
    for key in AUTO_DEFAULTS:
        if type(auto[key]) is not int or not 2 <= auto[key] <= 10:
            raise SourceError("invalid_auto")
    return auto


def yaml_load(data):
    try:
        import yaml
    except ImportError:
        raise SourceError("yaml_dependency_missing_PyYAML_6_0_3") from None

    class StrictLoader(yaml.SafeLoader):
        def construct_mapping(self, node, deep=False):
            keys = [self.construct_object(key, deep=deep) for key, _ in node.value]
            if any(not isinstance(key, str) for key in keys) or len(set(keys)) != len(keys):
                raise SourceError("invalid_yaml_keys")
            return super().construct_mapping(node, deep=deep)

    try:
        for index, token in enumerate(yaml.scan(data)):
            if index > 100000 or isinstance(token, (yaml.tokens.AliasToken, yaml.tokens.AnchorToken, yaml.tokens.TagToken)):
                raise SourceError("unsupported_yaml_alias_or_tag")
        return yaml.load(data, Loader=StrictLoader)
    except (yaml.YAMLError, UnicodeError, RecursionError):
        raise SourceError("invalid_provider_yaml") from None


def _protocol_data(value, depth=0):
    if depth > 12:
        raise SourceError("provider_nesting_too_deep")
    if isinstance(value, dict):
        if any(not isinstance(key, str) for key in value):
            raise SourceError("invalid_proxy_data")
        return {key: _protocol_data(item, depth + 1) for key, item in value.items() if key not in FORBIDDEN}
    if isinstance(value, list):
        return [_protocol_data(item, depth + 1) for item in value]
    if value is None or type(value) in {str, int, float, bool}:
        encode(value)
        return value
    raise SourceError("invalid_proxy_data")


def normalize_nodes(source_id, source, raw_nodes):
    if not isinstance(raw_nodes, list) or not 1 <= len(raw_nodes) <= MAX_NODES:
        raise SourceError("provider_requires_1_to_256_nodes")
    nodes, names = [], set()
    for raw in raw_nodes:
        if (not isinstance(raw, dict) or raw.get("type") not in NODE_TYPES
                or not isinstance(raw.get("server"), str) or not raw["server"]
                or type(raw.get("port")) is not int or not 1 <= raw["port"] <= 65535
                or not isinstance(raw.get("name"), str) or not raw["name"]):
            raise SourceError("invalid_or_unsupported_proxy_node")
        if raw["name"] in names:
            raise SourceError("duplicate_proxy_name")
        names.add(raw["name"])
        node = _protocol_data({key: item for key, item in raw.items() if key in NODE_FIELDS})
        # Opaque, source-scoped names prevent both collisions and secret-bearing
        # node labels from reaching stdout, controller URLs or core logs.
        # display is attached strictly after the digest: node ids must stay stable
        # across refreshes, or saved selections and auto pins would break.
        digest = hashlib.sha256(encode([_source_identity(source), node])).hexdigest()[:20]
        node["name"] = f"nmd-{source_id}-{digest}"
        node["display"] = raw["name"][:512]
        if source["kind"] == "tailnet":
            node["interface-name"] = "tailscale0"
        nodes.append(node)
    return nodes


def tailnet_nodes(source_id, source):
    raw = {key: value for key, value in source.items() if key in {"server", "port", "username", "password", "udp"}}
    return normalize_nodes(source_id, source, [dict(raw, name=source_id, type="socks5")])


def fetch_subscription(url):
    """HTTPS only, no redirects, ambient proxies, headers or URL diagnostics."""
    parsed = urlsplit(url)
    conn = http.client.HTTPSConnection(parsed.hostname, timeout=10)
    deadline = time.monotonic() + 20
    try:
        target = parsed.path or "/"
        if parsed.query:
            target += "?" + parsed.query
        conn.request("GET", target, headers={"User-Agent": "NMD-source/1", "Accept": "application/yaml, application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise SourceError("subscription_http_error_no_redirects")
        data = bytearray()
        while len(data) <= MAX_BYTES:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise SourceError("subscription_timeout")
            if conn.sock:
                conn.sock.settimeout(min(10, remaining))
            chunk = response.read1(min(65536, MAX_BYTES + 1 - len(data)))
            if not chunk:
                return bytes(data)
            data.extend(chunk)
        raise SourceError("subscription_too_large")
    except (OSError, http.client.HTTPException, ValueError):
        raise SourceError("subscription_fetch_failed") from None
    finally:
        conn.close()


def _clear_auto_reference(value, source_id):
    """Deleting/changing a pinned source atomically stands automation down."""
    auto = _policy(value.get("auto"))
    if isinstance(auto, dict) and "candidates" in auto and any(
            pin["source"] == source_id for pin in auto["candidates"]):
        value.pop("auto")


def put_source(store, source_id, definition, replace=False):
    identifier(source_id)
    validate_source(definition)
    with store.edit() as value:
        exists = source_id in value["sources"]
        if exists != replace:
            raise SourceError("source_not_found" if replace else "source_already_exists")
        if not exists and len(value["sources"]) >= 32:
            raise SourceError("too_many_sources")
        definition = dict(definition)
        previous = value["sources"].get(source_id)
        if previous and "display_name" not in definition and "display_name" in previous:
            definition["display_name"] = previous["display_name"]
        if previous and previous["kind"] != definition["kind"]:
            _clear_auto_reference(value, source_id)
        value["sources"][source_id] = definition
        if previous is not None and _source_identity(previous) == _source_identity(definition):
            return  # Display-only edits retain cache, selection and policy pins.
        value["cache"].pop(source_id, None)
        if definition["kind"] in {"tailnet", "proxy"}:
            value["cache"][source_id] = {"nodes": tailnet_nodes(source_id, definition), "refreshed_at": time.time()}


def rename_source(store, source_id, display_name):
    identifier(source_id)
    channel_name(display_name)
    with store.edit() as value:
        if source_id not in value["sources"]:
            raise SourceError("source_not_found")
        value["sources"][source_id]["display_name"] = display_name


def refresh(store, source_id, fixture=None):
    identifier(source_id)
    with store.edit() as value:
        source = value["sources"].get(source_id)
        if source is None or source["kind"] != "subscription":
            raise SourceError("subscription_source_not_found")
        data = _private_file(fixture, private=False) if fixture else fetch_subscription(source["url"])
        document = yaml_load(data)
        if not isinstance(document, dict):
            raise SourceError("provider_requires_proxies_mapping")
        # All top-level rules, DNS, TUN, groups, listeners and providers discarded.
        nodes = normalize_nodes(source_id, source, document.get("proxies"))
        previous = value.get("selected")
        if (previous and previous in {node["name"] for node in value["cache"].get(source_id, {}).get("nodes", [])}
                and previous not in {node["name"] for node in nodes}):
            raise SourceError("selected_node_would_disappear_choose_another_first")
        value["cache"][source_id] = {"nodes": nodes, "refreshed_at": time.time()}


def inventory(value):
    result = {}
    for source_id, source in value["sources"].items():
        for node in value["cache"].get(source_id, {}).get("nodes", []):
            # Validate persisted cache again, including source fingerprint and bind.
            name = node.get("name", "")
            if not isinstance(name, str) or not re.fullmatch(r"nmd-" + re.escape(source_id) + r"-[a-f0-9]{20}", name):
                raise SourceError("invalid_cached_node")
            # display is the private readable label; caches written before it
            # existed remain valid and fall back to the anonymous id in views.
            if "display" in node and (not isinstance(node["display"], str) or len(node["display"]) > 512):
                raise SourceError("invalid_cached_node")
            result[name] = (source_id, source, node)
    return result


class Controller:
    def __init__(self, value):
        settings = value.get("controller", {})
        parsed = urlsplit(settings.get("url", ""))
        if (parsed.scheme != "http" or parsed.hostname not in {"127.0.0.1", "::1"}
                or parsed.username is not None or parsed.password is not None
                or parsed.path not in {"", "/"} or parsed.query or parsed.fragment):
            raise SourceError("controller_requires_literal_loopback")
        self.host, self.port = parsed.hostname, parsed.port or 9090
        self.secret = settings.get("secret")
        if not isinstance(self.secret, str) or len(self.secret) < 32 or re.search(r"[\r\n]", self.secret):
            raise SourceError("controller_secret_required")

    def exchange(self, method, path, body=None):
        """One loopback controller call. The path is a module constant, never input."""
        conn = http.client.HTTPConnection(self.host, self.port, timeout=2)
        try:
            conn.request(method, path, body=encode(body) if body else None,
                         headers={"Authorization": "Bearer " + self.secret, "Content-Type": "application/json"})
            response = conn.getresponse()
            data = response.read(MAX_BYTES + 1)
            if response.status != (200 if method == "GET" else 204) or len(data) > MAX_BYTES:
                raise SourceError("controller_request_failed")
            return json.loads(data) if method == "GET" and data else None
        except (OSError, ValueError, http.client.HTTPException):
            raise SourceError("controller_unavailable") from None
        finally:
            conn.close()

    def request(self, method, body=None):
        return self.exchange(method, "/proxies/" + GROUP, body)

    def current(self):
        value = self.request("GET")
        if not isinstance(value, dict) or value.get("type") != "Selector" or not isinstance(value.get("all"), list):
            raise SourceError("manual_selector_required")
        return value

    def delay(self, provider, name, timeout_ms=DELAY_TEST_TIMEOUT_MS):
        """One fixed-URL latency probe of a provider-backed proxy; errors stay opaque."""
        if type(timeout_ms) is not int or not 1 <= timeout_ms <= 30000:
            raise SourceError("invalid_delay_timeout")
        # Provider members are not in the global proxy map on current cores;
        # the per-proxy healthcheck route is the single-node delay test.
        target = ("/providers/proxies/" + quote(str(provider), safe="") + "/"
                  + quote(str(name), safe="") + "/healthcheck?"
                  + urlencode({"url": DELAY_TEST_URL, "timeout": str(timeout_ms)}))
        conn = http.client.HTTPConnection(self.host, self.port, timeout=DELAY_HTTP_TIMEOUT)
        try:
            conn.request("GET", target, headers={"Authorization": "Bearer " + self.secret})
            response = conn.getresponse()
            data = response.read(MAX_BYTES + 1)
            if len(data) > MAX_BYTES:
                raise ControllerProbeError("delay_test_failed")
            # Pinned mihomo v1.19.30 getProxyDelay reports node failure/timeout
            # as 503/504. Authentication, missing routes and malformed replies
            # are controller faults, not evidence against a candidate node.
            if response.status in (503, 504):
                raise SourceError("delay_test_failed")
            if response.status != 200:
                raise ControllerProbeError("delay_test_failed")
            value = json.loads(data)
            if (not isinstance(value, dict) or type(value.get("delay")) not in (int, float)
                    or not math.isfinite(value["delay"]) or value["delay"] < 0):
                raise ControllerProbeError("delay_test_failed")
            return int(round(value["delay"]))
        except (OSError, ValueError, http.client.HTTPException):
            raise ControllerProbeError("delay_test_failed") from None
        finally:
            conn.close()


def current_node(value):
    current = Controller(value).current()
    name = current.get("now")
    if name not in inventory(value) or name not in current["all"]:
        raise SourceError("active_node_unknown_or_pending_apply")
    return name


def delay_test(directory, name):
    """Manual latency check of one cached node; never accepts a test URL."""
    value = Store(directory).load()
    nodes = inventory(value)
    if name not in nodes:
        raise SourceError("node_not_found")
    return {"node": name, "delay_ms": Controller(value).delay("nmd-" + nodes[name][0], name)}


def select(store, name, deferred=False, origin="manual", auto_decision=None):
    uncertain = False
    with store.edit(migrate_auto=origin != "auto") as value:
        if origin == "auto":
            _check_auto_decision(value, auto_decision)
        nodes = inventory(value)
        if name not in nodes:
            raise SourceError("node_not_found")
        if not deferred:
            client = Controller(value)
            if name not in client.current()["all"]:
                raise SourceError("node_not_deployed_apply_first")
            try:
                client.request("PUT", {"name": name})
                if current_node(value) != name:
                    raise SourceError("selection_not_confirmed")
            except (SourceError, OSError, ValueError):
                auto = value.get("auto")
                if origin == "manual" and isinstance(auto, dict) and auto.get("enabled"):
                    # Keep the old desired node, but commit the pause before
                    # reporting an unknown manual outcome to the caller.
                    uncertain = True
                else:
                    raise SourceError("selection_outcome_unknown_read_status_before_retry") from None
        if not uncertain:
            value["selected"] = name
        # A manual choice never enrolls or replaces policy candidates. Pausing
        # also covers deferred intent, before any later explicit apply/resume.
        auto = value.get("auto")
        if origin == "manual" and isinstance(auto, dict) and auto.get("enabled"):
            auto["paused"] = True
    if uncertain:
        raise SourceError("selection_outcome_unknown_read_status_before_retry")


def _auto_decision(value):
    # Compare the existing policy/desired values directly; no new digest or
    # generation system. Store.load() returns a private, independent snapshot.
    return _policy(value.get("auto")), value.get("selected")


def _check_auto_decision(value, expected):
    auto = _policy(value.get("auto"))
    if (not isinstance(auto, dict) or not auto.get("enabled") or auto.get("paused")
            or expected is None or _auto_decision(value) != expected):
        raise SourceError("auto_decision_stale")
    nodes = inventory(value)
    if any(pin["node"] not in nodes or nodes[pin["node"]][0] != pin["source"]
           for pin in auto["candidates"]):
        raise SourceError("auto_decision_stale")


def _auto_pin(name, nodes, kind=None):
    if not isinstance(name, str) or name not in nodes or (kind is not None and nodes[name][1]["kind"] != kind):
        raise SourceError("auto_node_not_in_inventory")
    return {"source": nodes[name][0], "node": name}


def _auto_candidates(names, nodes):
    if not isinstance(names, list) or not 2 <= len(names) <= AUTO_MAX_CANDIDATES:
        raise SourceError("auto_node_not_in_inventory")
    pins = [_auto_pin(name, nodes) for name in names]
    if len({pin["node"] for pin in pins}) != len(pins):
        raise SourceError("auto_candidates_must_differ")
    return pins


def auto_configure(store, payload):
    """CLI and GUI share one policy writer; candidates are never inferred."""
    action = payload.get("action")
    legacy = {"primary_node", "secondary_node", "primary", "tailnet_node", "subscription_node"}
    if set(payload) & legacy or action in {"swap", "set-primary"}:
        raise SourceError("auto_legacy_payload_removed")
    allowed = {"action"}
    if action == "enable":
        allowed |= {"nodes", *AUTO_DEFAULTS}
    elif action == "set-candidates":
        allowed.add("nodes")
    elif action not in {"disable", "resume"}:
        raise SourceError("auto_invalid_action")
    if set(payload) - allowed:
        raise SourceError("auto_invalid_parameters")
    with store.edit() as value:
        nodes = inventory(value)
        if action in {"enable", "set-candidates"}:
            candidates = _auto_candidates(payload.get("nodes"), nodes)
        if action == "enable":
            auto = {"version": 3, "enabled": True, "paused": False,
                    "candidates": candidates}
            for key, default in AUTO_DEFAULTS.items():
                parameter = payload.get(key, default)
                if type(parameter) is not int or not 2 <= parameter <= 10:
                    raise SourceError("auto_invalid_parameters")
                auto[key] = parameter
            value["auto"] = auto
            result = "auto_enabled"
        else:
            auto = value.get("auto")
            if not isinstance(auto, dict):
                raise SourceError("auto_not_configured")
            if action == "disable":
                auto["enabled"] = False
                result = "auto_disabled"
            elif action == "set-candidates":
                auto["candidates"] = candidates
                result = "auto_candidates_updated"
            else:
                auto["paused"] = False
                result = "auto_resumed"
    return {"result": result}


def auto_signature(auto):
    auto = _policy(auto)
    fields = ("candidates", "fail_after", "recover_after", "cooldown")
    return hashlib.sha256(encode({key: auto[key] for key in fields})).hexdigest()[:20]


def _legacy_runtime_signature(auto, sources):
    """Recognize an unchanged pre-v2 episode without losing pending readback."""
    if len(auto["candidates"]) != 2:
        return None
    kinds = [sources[pin["source"]]["kind"] for pin in auto["candidates"]]
    if set(kinds) != {"tailnet", "subscription"}:
        return None
    first, second = auto["candidates"]
    previous = {"primary": kinds[0], kinds[0]: first, kinds[1]: second,
                **{key: auto[key] for key in AUTO_DEFAULTS}}
    return hashlib.sha256(encode(previous)).hexdigest()[:20]


def _v2_runtime_signature(auto):
    """The digest a v2-era binary persisted for the same leading pair."""
    if len(auto["candidates"]) != 2:
        return None
    previous = {"primary": auto["candidates"][0], "secondary": auto["candidates"][1],
                **{key: auto[key] for key in AUTO_DEFAULTS}}
    return hashlib.sha256(encode(previous)).hexdigest()[:20]


def _translate_v2_runtime(runtime, auto):
    """Carry target, counters and pending readback across the v2→v3 upgrade."""
    runtime["target"] = {"primary": 0, "secondary": 1}.get(runtime.get("target"))
    fails = [runtime.pop("primary_fail", 0), runtime.pop("secondary_fail", 0)]
    runtime["fails"] = fails + [0] * (len(auto["candidates"]) - len(fails))
    recover = runtime.pop("primary_recover", 0)
    runtime["recover_rank"] = 0 if recover else None
    runtime["recover_count"] = recover
    runtime["all_unhealthy"] = runtime.pop("both_unhealthy", False)
    runtime.pop("state", None)
    runtime.pop("cooldown_remaining", None)
    runtime["signature"] = auto_signature(auto)
    return runtime


def _fresh_runtime(auto):
    return {"signature": auto_signature(auto), "target": None,
            "fails": [0] * len(auto["candidates"]), "recover_rank": None,
            "recover_count": 0, "cycles_since_switch": 0,
            "pending_verify": None, "suspended": False, "all_unhealthy": False}


def _zero_counters(runtime):
    runtime["fails"] = [0] * len(runtime["fails"])
    runtime["recover_rank"] = None
    runtime["recover_count"] = 0


def _runtime_view(runtime, auto):
    """Derive display-only fields onto the runtime itself; never a parallel export."""
    if not runtime:
        return
    target = runtime.get("target")
    if type(target) is not int or not 0 <= target < len(auto["candidates"]):
        target = None
    fails = runtime.get("fails") if isinstance(runtime.get("fails"), list) else []
    if auto.get("paused"):
        state = "paused"
    elif runtime.get("suspended"):
        state = "suspended"
    elif runtime.get("pending_verify"):
        state = "pending_verify"
    elif runtime.get("all_unhealthy"):
        state = "all_unhealthy"
    elif target is None:
        state = "engaging"
    elif fails[target:target + 1] and fails[target]:
        state = "failing"
    elif runtime.get("recover_count"):
        state = "recovering"
    else:
        state = "active"
    runtime["state"] = state
    runtime["cooldown_remaining"] = max(0, auto["cooldown"] - runtime.get("cycles_since_switch", 0))


def auto_evaluate(directory, runtime, emit):
    """One failover evaluation; operational faults never raise or count as node failures."""
    value = Store(directory).load()
    auto = _policy(value.get("auto"))
    if not isinstance(auto, dict) or not auto.get("enabled"):
        return {}
    runtime = _auto_evaluate(directory, runtime, emit, value, auto)
    _runtime_view(runtime, auto)
    return runtime


def _auto_evaluate(directory, runtime, emit, value, auto):
    value["auto"] = auto
    signature = auto_signature(auto)
    if (isinstance(runtime, dict) and runtime.get("signature") != signature
            and "primary_fail" in runtime and len(auto["candidates"]) == 2):
        previous = runtime.get("signature")
        if previous is not None and (previous == _legacy_runtime_signature(auto, value["sources"])
                                     or previous == _v2_runtime_signature(auto)):
            runtime = _translate_v2_runtime(runtime, auto)
    if not isinstance(runtime, dict) or runtime.get("signature") != signature:
        if isinstance(runtime, dict) and runtime:
            emit("candidate_changed", {})
        runtime = _fresh_runtime(auto)
    if auto.get("paused"):
        return runtime
    decision = _auto_decision(value)
    nodes = inventory(value)
    candidates = auto["candidates"]
    missing = next((rank for rank, pin in enumerate(candidates) if pin["node"] not in nodes), None)
    if missing is not None:
        if not runtime.get("suspended"):
            emit("auto_suspended", {"reason": "node_missing", "rank": missing})
        runtime["suspended"] = True
        runtime["target"] = None
        return runtime
    if runtime.get("suspended"):
        runtime["suspended"] = False
        runtime["target"] = None
        emit("auto_resumed", {})
    if runtime.get("pending_verify"):
        expected = runtime["pending_verify"]
        try:
            # Reconcile under the same writer lock as manual selection/config.
            # An observation must not replace a completed manual operation.
            with Store(directory).edit(migrate_auto=False) as confirmed:
                _check_auto_decision(confirmed, decision)
                actual = current_node(confirmed)
                if actual == expected:
                    confirmed["selected"] = expected
        except SourceError as exc:
            if str(exc) == "auto_decision_stale":
                return {}
            if str(exc) != "source_operation_busy":
                emit("controller_unreachable", {})
            return runtime
        runtime["pending_verify"] = None
        if actual == expected:
            value = confirmed
            auto = _policy(value["auto"])
            decision = _auto_decision(value)
            candidates = auto["candidates"]
            runtime["target"] = next((rank for rank, pin in enumerate(candidates)
                                      if pin["node"] == expected), None)
            runtime["cycles_since_switch"] = 0
            _zero_counters(runtime)
            emit("auto_verify_adopted", {"node": expected})
    # Align the standing target with any desired/live selection on a candidate.
    selected = value.get("selected")
    if selected is not None:
        for rank, pin in enumerate(candidates):
            if selected == pin["node"] and runtime.get("target") != rank:
                if runtime.get("target") is not None:
                    emit("manual_engage", {"rank": rank, "node": selected})
                runtime["target"] = rank
                _zero_counters(runtime)
                break
    client = Controller(value)
    try:
        client.current()
    except SourceError:
        emit("controller_unreachable", {})
        return runtime
    def healthy(pin):
        try:
            client.delay("nmd-" + pin["source"], pin["node"])
            return True
        except ControllerProbeError:
            return None
        except SourceError as exc:
            return False if str(exc) == "delay_test_failed" else None
    results = [healthy(pin) for pin in candidates]
    if any(result is None for result in results):
        emit("controller_unreachable", {})
        return runtime
    if not any(results):
        if not runtime.get("all_unhealthy"):
            emit("all_unhealthy", {})
        runtime["all_unhealthy"] = True
        runtime["cycles_since_switch"] = runtime.get("cycles_since_switch", 0) + 1
        return runtime
    runtime["all_unhealthy"] = False
    target = runtime.get("target")
    if type(target) is not int or not 0 <= target < len(candidates):
        target = None
    cooldown_ok = runtime.get("cycles_since_switch", 0) >= auto["cooldown"]
    switch_to, reason = None, None
    if target is None:
        # Cold start: engage the highest-priority healthy candidate now.
        switch_to, reason = results.index(True), "auto_engaged"
    else:
        runtime["fails"][target] = 0 if results[target] else runtime["fails"][target] + 1
        recover_to = next((rank for rank in range(target) if results[rank]), None)
        if results[target] and recover_to is not None:
            if runtime.get("recover_rank") != recover_to:
                runtime["recover_rank"] = recover_to
                runtime["recover_count"] = 0
            runtime["recover_count"] += 1
            if runtime["recover_count"] >= auto["recover_after"] and cooldown_ok:
                switch_to, reason = recover_to, "candidate_recovered"
        else:
            runtime["recover_rank"] = None
            runtime["recover_count"] = 0
        if not results[target]:
            best_other = next((rank for rank in range(len(candidates))
                               if rank != target and results[rank]), None)
            if (best_other is not None and runtime["fails"][target] >= auto["fail_after"]
                    and cooldown_ok):
                switch_to, reason = best_other, "candidate_unhealthy"
    if switch_to is not None:
        node = candidates[switch_to]["node"]
        try:
            select(Store(directory), node, origin="auto", auto_decision=decision)
        except SourceError as exc:
            code = str(exc)
            if code == "auto_decision_stale":
                return {}
            if code == "source_operation_busy":
                runtime["cycles_since_switch"] = runtime.get("cycles_since_switch", 0) + 1
                return runtime
            if code == "selection_outcome_unknown_read_status_before_retry":
                runtime["pending_verify"] = node
            emit("auto_switch_failed", {"reason": code})
        else:
            emit("auto_switch", {"from": target, "to": switch_to, "node": node, "reason": reason})
            runtime["target"] = switch_to
            _zero_counters(runtime)
            runtime["cycles_since_switch"] = 1
            return runtime
    runtime["cycles_since_switch"] = runtime.get("cycles_since_switch", 0) + 1
    return runtime


def public_status(directory, online=True, include_display=False):
    value = Store(directory).load()
    nodes = inventory(value)
    result = {"schema_version": 1, "mode": "sources" if Store(directory).path.exists() else "legacy",
              "group": GROUP, "selection_mode": "manual", "sources": [], "nodes": [],
              "desired": value.get("selected") if value.get("selected") in nodes else None,
              "active": None, "controller": "not_queried", "ai_business": "not_tested",
              "health_check": "disabled", "observed_at": time.time()}
    for source_id, source in value["sources"].items():
        result["sources"].append({"id": source_id, "kind": source["kind"],
            "url": "[redacted]" if source["kind"] == "subscription" else None,
            "expected_ip_configured": bool(source.get("expected_egress_ip")),
            "refreshed_at": value["cache"].get(source_id, {}).get("refreshed_at"),
            "node_count": sum(item[0] == source_id for item in nodes.values()),
            "fallback": ("manual_tailnet_selection_exit_node_not_assumed" if source["kind"] == "tailnet"
                         else "manual_source_selection_no_tailnet_exit_node_rollback")})
        result["sources"][-1]["connection"] = "tailnet" if source["kind"] == "tailnet" else "ordinary"
        if include_display:
            result["sources"][-1]["display_name"] = source.get("display_name", source_id)
    for name, (source_id, _, node) in nodes.items():
        # Readable labels are owner-local: only loopback GUI and local nodes/status
        # request them; list/export stay shareable without provider names.
        protocol = node.get("type")
        row = {"id": name, "source": source_id, "channel": source_id,
               "protocol": protocol if isinstance(protocol, str) and protocol in NODE_TYPES else None}
        if include_display:
            row["display"] = node.get("display")
        result["nodes"].append(row)
    auto = value.get("auto")
    if isinstance(auto, dict):
        result["auto"] = _policy(auto)
        result["selection_mode"] = ("auto" if auto.get("enabled") and not auto.get("paused")
                                    else "manual")
    if online and value["sources"]:
        try:
            result["active"] = current_node(value)
            result["controller"] = "observed"
        except (SourceError, OSError, ValueError):
            result["controller"] = "unavailable_or_pending_apply"
    return result


def render_runtime(directory, template, destination):
    """Private staging only. The shell deployment owns activation and services."""
    value = Store(directory).load()
    nodes = inventory(value)
    selected = value.get("selected")
    if not nodes or selected not in nodes:
        raise SourceError("choose_cached_node_explicitly_before_apply")
    Controller(value)  # Validate loopback authentication before writing anything.
    config = yaml_load(Path(template).read_bytes())
    providers = {}
    destination = Path(destination)
    _directory(destination.parent)
    provider_dir = destination.parent / "providers"
    _directory(provider_dir, create=True)
    ordered = sorted(value["sources"], key=lambda key: (key != nodes[selected][0], key))
    for source_id in ordered:
        cached = value["cache"].get(source_id, {}).get("nodes", [])
        if not cached:
            raise SourceError("refresh_all_configured_sources_before_apply")
        # The core rejects unknown proxy fields, and readable labels never belong
        # in deployed artifacts; hash the stripped list so filenames stay stable.
        stripped = sorted(({key: item for key, item in node.items() if key != "display"}
                           for node in cached), key=lambda node: node["name"] != selected)
        filename = source_id + "-" + hashlib.sha256(encode(stripped)).hexdigest()[:20] + ".json"
        atomic_write(provider_dir / filename, encode({"proxies": stripped}))
        providers["nmd-" + source_id] = {"type": "file", "path": "./providers/" + filename,
                                        "health-check": {"enable": False}}
    config["proxies"] = []
    config["proxy-providers"] = providers
    config["proxy-groups"] = [{"name": GROUP, "type": "select", "use": list(providers)}]
    config["rules"] = [rule if not rule.startswith("MATCH,") else "MATCH," + GROUP for rule in config["rules"]]
    config["external-controller"] = value["controller"]["url"].removeprefix("http://").rstrip("/")
    config["secret"] = value["controller"]["secret"]
    config["allow-lan"] = False
    config["profile"] = {"store-selected": False}
    atomic_write(destination, encode(config))  # JSON is a YAML subset.


def verify_observed(directory, before, observed, *, probe_exit_code=0):
    value = Store(directory).load()
    if current_node(value) != before:
        raise SourceError("selection_changed_during_verification")
    if probe_exit_code:
        raise SourceError("egress_probe_request_failed")
    observed = observed.strip()
    if not observed:
        raise SourceError("egress_probe_missing_ip")
    try:
        ip = ipaddress.ip_address(observed)
    except ValueError:
        raise SourceError("egress_probe_invalid_ip") from None
    source_id, source, _ = inventory(value)[before]
    expected = source.get("expected_egress_ip")
    if expected and ip != ipaddress.ip_address(expected):
        raise SourceError("selected_source_egress_ip_mismatch")
    return {"source": source_id, "result": "verified_expected_ip" if expected else "https_observed_identity_unpinned",
            "ai_business": "not_tested"}


_CONTROLLER_LABELS = {
    "not_queried": "未查询",
    "observed": "已观测",
    "unavailable_or_pending_apply": "不可用或尚未应用",
}


def _display_width(text):
    return sum(2 if unicodedata.east_asian_width(char) in ("F", "W") else 1 for char in text)


def _scalar(value):
    """One visible cell. Nested objects and control characters stay out of the text view."""
    if value is None or isinstance(value, (dict, list)):
        return "-"
    if isinstance(value, bool):
        return "yes" if value else "no"
    text = str(value)
    # Preserve the old JSON path, but do not emit terminal controls, Unicode
    # line separators or lone surrogates into a human-readable cell.
    if any(unicodedata.category(char) in {"Cc", "Cs", "Zl", "Zp"} for char in text):
        return "-"
    return text


def _stamp(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return "-"
    try:
        return time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime(value))
    except (OverflowError, OSError, ValueError):
        return "-"


def _pad(text, width):
    return text + (" " * max(0, width - _display_width(text)))


def _format_table(headers, rows):
    rendered = [[_scalar(cell) for cell in row] for row in rows]
    widths = [_display_width(header) for header in headers]
    for row in rendered:
        for index, cell in enumerate(row):
            widths[index] = max(widths[index], _display_width(cell))

    def line(cells):
        return "  ".join(_pad(cell, widths[index]) for index, cell in enumerate(cells)).rstrip()

    output = [line(headers), line("-" * width for width in widths)]
    output.extend(line(row) for row in rendered)
    return output


def _node_ref(value):
    if value is None:
        return "未选择"
    return _scalar(value)


def _active_label(view):
    active = view.get("active")
    if isinstance(active, str) and active:
        return _scalar(active)
    if view.get("controller") == "not_queried":
        return "未查询"
    return "未选择"


def _controller_label(value):
    text = _scalar(value)
    gloss = _CONTROLLER_LABELS.get(value)
    if gloss:
        return f"{text}（{gloss}）"
    return text


def _auto_lines(auto):
    lines = ["自动策略"]
    lines.append(f"启用 enabled: {'yes' if auto.get('enabled') else 'no'}")
    lines.append(f"暂停 paused: {'yes' if auto.get('paused') else 'no'}")
    for key, label in (("fail_after", "失败阈值"), ("recover_after", "恢复阈值"), ("cooldown", "冷却周期")):
        parameter = auto.get(key)
        if isinstance(parameter, int) and not isinstance(parameter, bool):
            lines.append(f"{label} {key}: {parameter}")
    lines.append("候选 candidates")
    candidates = auto.get("candidates")
    if isinstance(candidates, list) and candidates:
        for index, pin in enumerate(candidates, 1):
            if isinstance(pin, dict):
                lines.append(f"  {index}  {_scalar(pin.get('source'))}  {_scalar(pin.get('node'))}")
            else:
                lines.append(f"  {index}  -")
    else:
        lines.append("  （无）")
    return lines


def _source_rows(sources):
    show_name = any(isinstance(item, dict) and "display_name" in item for item in sources)
    headers = ["ID", "类型", "连接", "节点", "期望出口", "刷新时间"]
    if show_name:
        headers.insert(1, "显示名")
    rows = []
    hidden = []
    groups = {}
    for item in sources:
        if not isinstance(item, dict):
            continue
        row = [item.get("id"), item.get("kind"), item.get("connection"), item.get("node_count"),
               "已配置" if item.get("expected_ip_configured") else "未配置",
               _stamp(item.get("refreshed_at"))]
        if show_name:
            row.insert(1, item.get("display_name"))
        rows.append(row)
        if item.get("url") == "[redacted]":
            hidden.append(_scalar(item.get("id")))
        reason = item.get("fallback")
        if isinstance(reason, str) and reason and not any(ord(char) < 32 for char in reason):
            groups.setdefault(reason, []).append(_scalar(item.get("id")))
    return headers, rows, hidden, groups


def _node_rows(nodes):
    show_display = any(isinstance(item, dict) and "display" in item for item in nodes)
    headers = ["ID", "通道", "协议"]
    if show_display:
        headers.append("显示名")
    rows = []
    for item in nodes:
        if not isinstance(item, dict):
            continue
        row = [item.get("id"), item.get("channel") or item.get("source"), item.get("protocol")]
        if show_display:
            row.append(item.get("display"))
        rows.append(row)
    return headers, rows


def render_channel_report(view):
    """Readable allowlist of one public channel view. Same fields as the JSON, no extras."""
    if not isinstance(view, dict):
        return format_cli(view) + "\n"
    lines = [
        "通道",
        f"模式 mode: {_scalar(view.get('mode'))}",
        f"分流组 group: {_scalar(view.get('group'))}",
        f"选择 selection_mode: {_scalar(view.get('selection_mode'))}",
        f"期望 desired: {_node_ref(view.get('desired'))}",
        f"当前 active: {_active_label(view)}",
        f"控制器 controller: {_controller_label(view.get('controller'))}",
        f"健康检查 health_check: {_scalar(view.get('health_check'))}",
        f"业务探测 ai_business: {_scalar(view.get('ai_business'))}",
        f"观测 observed_at: {_stamp(view.get('observed_at'))}",
        "",
        "来源",
    ]
    sources = view.get("sources") if isinstance(view.get("sources"), list) else []
    headers, rows, hidden, groups = _source_rows(sources)
    lines.extend(_format_table(headers, rows) if rows else ["（无）"])
    if hidden:
        lines.append("订阅地址: " + ", ".join(hidden) + " 已隐藏")
    if len(groups) == 1:
        reason = next(iter(groups))
        lines.append(f"回退 fallback: {reason}")
    elif groups:
        lines.append("回退 fallback")
        for reason, identifiers in groups.items():
            lines.append(f"  {', '.join(identifiers)}: {reason}")
    lines.extend(["", "节点"])
    nodes = view.get("nodes") if isinstance(view.get("nodes"), list) else []
    headers, rows = _node_rows(nodes)
    lines.extend(_format_table(headers, rows) if rows else ["（无）"])
    if isinstance(view.get("auto"), dict):
        lines.append("")
        lines.extend(_auto_lines(view["auto"]))
    return "\n".join(lines) + "\n"


def render_auto_status(result):
    if not isinstance(result, dict):
        return format_cli(result) + "\n"
    lines = [
        f"选择 selection_mode: {_scalar(result.get('selection_mode'))}",
        f"期望 desired: {_node_ref(result.get('desired'))}",
    ]
    if isinstance(result.get("auto"), dict):
        lines.extend(_auto_lines(result["auto"]))
    else:
        lines.append("自动策略: 未配置")
    return "\n".join(lines) + "\n"


def _write_result(result, args):
    if getattr(args, "json", False):
        print(encode(result).decode())
        return
    if args.command in {"list", "nodes", "status"}:
        sys.stdout.write(render_channel_report(result))
        return
    if args.command == "auto" and getattr(args, "auto_action", None) == "status":
        sys.stdout.write(render_auto_status(result))
        return
    print(format_cli(result))


class Parser(argparse.ArgumentParser):
    def __init__(self, *args, **kwargs):
        kwargs["allow_abbrev"] = False
        super().__init__(*args, **kwargs)

    def error(self, message):
        # argparse normally echoes rejected values, which may be secret URLs.
        raise SourceError("invalid_arguments_use_source_help")


def main(argv=None, directory=None, allow_directory_override=True):
    parser = Parser(prog="nmd source", description="Private sources; explicit refresh/select, no background tasks")
    if allow_directory_override:
        parser.add_argument("--sources-dir", type=Path, default=directory, required=directory is None)
    else:
        if directory is None:
            raise SourceError("installed_sources_require_recorded_directory")
        # Installed mode has no directory option at all. argparse rejects every
        # spelling, including equals syntax, before reads or mutations occur.
        parser.set_defaults(sources_dir=directory)
    commands = parser.add_subparsers(dest="command", required=True, parser_class=Parser)

    def command_parser(name, **kwargs):
        sub = commands.add_parser(name, **kwargs)
        sub.add_argument("--json", action="store_true", help="print one-line redacted JSON")
        return sub

    for action in ("list", "nodes", "status"):
        sub = command_parser(action, help="readable redacted view; --json for one-line JSON")
        if action == "status":
            sub.add_argument("--offline", action="store_true")
    command_parser("export", help="indented redacted JSON; --json for one line")
    for action in ("add", "update"):
        sub = command_parser(action)
        sub.add_argument("id")
        sub.add_argument("--file", type=Path, required=True, help="owner-private JSON definition; never put URLs in argv")
    sub = command_parser("rename", help="change only the Channel display name")
    sub.add_argument("id")
    sub.add_argument("--name", required=True)
    sub = command_parser("remove")
    sub.add_argument("id")
    sub = command_parser("refresh")
    sub.add_argument("id")
    group = sub.add_mutually_exclusive_group(required=True)
    group.add_argument("--fixture", type=Path, help="offline Clash YAML/JSON fixture")
    group.add_argument("--confirm", action="store_true", help="explicitly fetch the one private HTTPS URL")
    sub = command_parser("select")
    sub.add_argument("node")
    group = sub.add_mutually_exclusive_group(required=True)
    group.add_argument("--defer", action="store_true", help="save desired selection only; next explicit apply")
    group.add_argument("--confirm", action="store_true", help="change running loopback selector and read back")
    sub = command_parser("delay")
    sub.add_argument("node", help="manual single-node latency check via loopback controller")
    command_parser("bench", help="sequential latency and throughput of each cached node through the running selector")
    sub = commands.add_parser("auto")
    actions = sub.add_subparsers(dest="auto_action", required=True, parser_class=Parser)

    def auto_parser(name, **kwargs):
        sub = actions.add_parser(name, **kwargs)
        sub.add_argument("--json", action="store_true", help="print one-line redacted JSON")
        return sub

    enable = auto_parser("enable", help="opt in to automatic failover between pinned nodes ordered by preference")
    group = enable.add_mutually_exclusive_group(required=True)
    group.add_argument("--node", action="append", metavar="NODE", help="candidate node, highest priority first; repeatable")
    group.add_argument("--nodes", metavar="A,B,...", help="comma-separated candidate nodes, highest priority first")
    enable.add_argument("--fail-after", type=int)
    enable.add_argument("--recover-after", type=int)
    enable.add_argument("--cooldown", type=int)
    auto_parser("disable")
    replace = auto_parser("set-candidates", help="replace the ordered candidate list of the existing policy")
    group = replace.add_mutually_exclusive_group(required=True)
    group.add_argument("--node", action="append", metavar="NODE")
    group.add_argument("--nodes", metavar="A,B,...")
    auto_parser("resume", help="clear the pause a manual selection caused")
    auto_parser("status", help="readable policy view; --json for one-line JSON")
    args = parser.parse_args(argv)
    store = Store(args.sources_dir)
    if args.command in {"list", "nodes", "status", "export"}:
        result = public_status(args.sources_dir, online=args.command == "status" and not args.offline,
                               include_display=args.command in {"nodes", "status"})
    elif args.command in {"add", "update"}:
        definition = json.loads(_private_file(args.file, owner=os.geteuid()))
        put_source(store, args.id, definition, replace=args.command == "update")
        result = {"result": "saved_pending_apply"}
    elif args.command == "rename":
        rename_source(store, args.id, args.name)
        result = {"result": "channel_renamed"}
    elif args.command == "refresh":
        refresh(store, args.id, args.fixture)
        result = {"result": "refreshed_pending_apply"}
    elif args.command == "select":
        select(store, args.node, deferred=args.defer)
        result = {"result": "saved_pending_apply" if args.defer else "selected_and_observed"}
    elif args.command == "delay":
        result = delay_test(args.sources_dir, args.node)
    elif args.command == "bench":
        import egress_bench
        result = egress_bench.run(args.sources_dir)
    elif args.command == "auto":
        if args.auto_action == "status":
            view = public_status(args.sources_dir, online=False)
            result = {"selection_mode": view["selection_mode"], "auto": view.get("auto"),
                      "desired": view["desired"]}
        else:
            payload = {"action": args.auto_action}
            if args.auto_action in {"enable", "set-candidates"}:
                payload["nodes"] = args.node if args.node is not None else args.nodes.split(",")
                if args.auto_action == "enable":
                    for key in AUTO_DEFAULTS:
                        argument = getattr(args, key)
                        if argument is not None:
                            payload[key] = argument
            result = auto_configure(store, payload)
    else:
        identifier(args.id)
        with store.edit() as value:
            if args.id not in value["sources"]:
                raise SourceError("source_not_found")
            if value.get("selected") in {node["name"] for node in value["cache"].get(args.id, {}).get("nodes", [])}:
                raise SourceError("selected_source_choose_another_first")
            _clear_auto_reference(value, args.id)
            del value["sources"][args.id]
            value["cache"].pop(args.id, None)
        result = {"result": "removed_pending_apply"}
    _write_result(result, args)


# Only these fixed reasons may cross the local-setup verification boundary.
VERIFY_ERROR_CODES = {
    "active_node_unknown_or_pending_apply",
    "controller_request_failed",
    "controller_requires_literal_loopback",
    "controller_secret_required",
    "controller_unavailable",
    "egress_probe_invalid_ip",
    "egress_probe_missing_ip",
    "egress_probe_request_failed",
    "invalid_cached_node",
    "invalid_expected_egress_ip",
    "invalid_source_registry",
    "manual_selector_required",
    "selected_source_egress_ip_mismatch",
    "selection_changed_during_verification",
    "source_directory_must_be_private",
    "unsafe_private_file",
    "unsafe_source_directory",
}


def internal(argv):
    """Only local-setup uses this interface; all outputs/errors remain sanitized."""
    parser = Parser()
    parser.add_argument("action", choices=["render", "current", "verify"])
    parser.add_argument("--sources-dir", type=Path, required=True)
    parser.add_argument("--template", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--before")
    parser.add_argument("--observed", default="")
    parser.add_argument("--probe-exit-code", type=int, default=0)
    phase = None
    try:
        args = parser.parse_args(argv)
        if args.action == "render":
            render_runtime(args.sources_dir, args.template, args.output)
        elif args.action == "current":
            phase = "before_probe"
            print(current_node(Store(args.sources_dir).load()))
        else:
            phase = "after_probe"
            result = verify_observed(args.sources_dir, args.before, args.observed,
                                     probe_exit_code=args.probe_exit_code)
            print(encode(result).decode())
    except (SourceError, OSError, ValueError, TypeError, KeyError, AttributeError, RecursionError) as exc:
        code = str(exc) if phase and isinstance(exc, SourceError) else None
        if code not in VERIFY_ERROR_CODES:
            code = "source_operation_failed_check_private_config_and_controller"
        report = {"error": code}
        if phase:
            report["phase"] = phase
        if phase == "after_probe" and args.probe_exit_code:
            report["probe_exit_code"] = args.probe_exit_code
        print(encode(report).decode(), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(internal(sys.argv[1:]))
