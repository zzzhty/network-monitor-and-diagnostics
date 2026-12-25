"""Phase C daemon: a persistent Paseo-style supervisor for macOS.

Two cooperating processes. The root supervisor (launchd, KeepAlive) owns the
mihomo takeover: fresh snapshot before every start — including boot — health
cycles with no absolute deadline unless that one start was given
--rollback-after, immediate panic rollback when our process
dies, and an idempotent restore that reuses the Phase B primitives verbatim.
The user daemon owns the dashboard and the monitor collector. The two talk
over one root-owned UNIX socket with a closed command set; takeover.start is
reserved for uid 0 by peer credentials. All mutations still pass the Phase B
allowlist (macos_takeover.mutating_allowlisted); system proxy and bypass are
never touched. Linux's systemd monitor and the Windows scheduled task are
unchanged; this module is macOS-only.
"""

from __future__ import annotations

import contextlib
import errno
import grp
import json
import os
from pathlib import Path
import re
import socket
import stat
import struct
import subprocess
import sys
import threading
import time

import macos_coexist
import macos_prepare
import macos_takeover

DAEMON_SCHEMA_VERSION = 1
LABEL = "io.github.zzzhty.nmd-daemon"
SOCKET_PATH = "/var/run/nmd-daemon.sock"
SOCKET_GROUP = "admin"
SOCKET_MODE = 0o660
DEFAULT_DASHBOARD_PORT = 8765
IPC_MAX_BYTES = 4096
IPC_TIMEOUT = 3.0
RECOVER_BACKOFF_SECONDS = 30
MTIME_POLL_SECONDS = 15
IDLE_POLL_SECONDS = 1.0
SUPPRESS_BOOT_RESULTS = ("stopped", "critical_failures", "mihomo_exited",
                         "takeover_error", "preflight_failed", "rollback_after")

HELP = """\
usage: nmd macos daemon install|uninstall|start|stop|restart|status|takeover-start [--rollback-after DURATION]|takeover-stop
       nmd macos daemon init --inputs INPUTS.json [--mihomo PATH]
       nmd macos daemon on-boot [on|off|status]
       sudo python3 scripts/nmd_daemon.py supervise --config daemon.json --state-dir DIR
       python3 scripts/nmd_daemon.py run-user --config daemon.json

init writes a private daemon.json from a tailnet inputs file. on_boot is
JSON false. It does not install, load, or start launchd, and it does not
change routes, DNS, proxy, or Tailscale. The placeholder 203.0.113.20 is
refused, and an existing daemon.json is left untouched.

on-boot reads or writes takeover.on_boot in the existing daemon.json. on
stores JSON true, off stores JSON false, and a bare on-boot or status
prints the current boolean. It does not start, stop, install, sudo, or
load the LaunchDaemon, and it does not begin a takeover. A later
`nmd macos daemon start` or `nmd apply` can start a takeover only when
the supervisor treats that start as a new boot. install, start, restart,
and apply do not change this field.

Do not run init or on-boot as root. A missing or invalid daemon.json is
an error: on-boot does not create one.

stop and takeover-stop succeed only when rollback finished
(rollback_restored) or no takeover was in progress (not_active, or stopped
before the exit node was cleared). An incomplete rollback, a resolver that
still has 198.18, or a wait that times out is a failed command. That
failure does not bootout a supervisor that is still restoring. A later
stop while the phase is needs_rollback retries the restore once and
succeeds only if that retry is rollback_restored. A missing socket is
not a stop failure: there is no supervisor left to wait for.

takeover-start --rollback-after DURATION rolls that one takeover back after
the duration, on the same restore path as a stop. The recorded reason is
rollback_after, not manual_stop. DURATION is 5m, 90s, 1h, 1h30m, 5m30s, or
a bare number of seconds, from 60 through 28800. Omitting the flag leaves
this start, and every later start, without a deadline. The flag is not
written to daemon.json and does not change on_boot.

A new install writes ProgramArguments that start with the root-owned
/Library/Application Support/nmd/nmd. It does not point at a checkout
target/debug or target/release binary. The Python implementation stays.
If that installed binary cannot restore the network, run:
sudo nmd macos rollback
"""


class DaemonError(Exception):
    """Stable error codes; never carries command output."""


# --- daemon configuration -----------------------------------------------------


def _bounded_int(value, low, high, name):
    if type(value) is not int or isinstance(value, bool) or not low <= value <= high:
        raise DaemonError(name)
    return value


def validate_daemon_config(value):
    """Exact-key config. ``inputs`` and ``profile`` delegate to Phase A."""
    if not isinstance(value, dict) or set(value) != {"schema_version", "dashboard", "takeover"}:
        raise DaemonError("invalid_daemon_config")
    if value["schema_version"] != 1:
        raise DaemonError("unsupported_schema")
    dashboard = value["dashboard"]
    if not isinstance(dashboard, dict) or set(dashboard) != {"port"}:
        raise DaemonError("invalid_dashboard")
    _bounded_int(dashboard["port"], 1, 65535, "invalid_port")
    takeover = value["takeover"]
    if not isinstance(takeover, dict) or set(takeover) != {
            "inputs", "profile", "on_boot", "check_interval_seconds",
            "critical_failures", "mihomo_path", "state_dir"}:
        raise DaemonError("invalid_takeover")
    if type(takeover["on_boot"]) is not bool:
        raise DaemonError("invalid_on_boot")
    _bounded_int(takeover["check_interval_seconds"], 5, 300, "invalid_check_interval")
    _bounded_int(takeover["critical_failures"], 1, 10, "invalid_critical_failures")
    if takeover["mihomo_path"] is not None and (
            not isinstance(takeover["mihomo_path"], str)
            or not Path(takeover["mihomo_path"]).is_absolute()):
        raise DaemonError("invalid_mihomo_path")
    if takeover["state_dir"] is not None and (
            not isinstance(takeover["state_dir"], str)
            or not Path(takeover["state_dir"]).is_absolute()):
        raise DaemonError("invalid_state_dir")
    try:
        inputs = macos_prepare.validate_inputs(takeover["inputs"])
    except ValueError as exc:
        raise DaemonError(f"invalid_inputs:{exc}") from None
    profile = takeover["profile"]
    if profile is not None:
        if macos_coexist.validate_experiment_profile(profile):
            raise DaemonError("invalid_profile")
    return dict(value, takeover=dict(takeover, inputs=inputs))


def default_daemon_config_path(root=None):
    """configDir/daemon.json: the recorded install dir, else the XDG default."""
    if root is not None:
        try:
            import manager
            recorded = manager.setting(Path(root), "configDir")
        except Exception:
            recorded = ""
        if recorded and Path(recorded).is_absolute():
            return Path(recorded) / "daemon.json"
    base = os.environ.get("XDG_CONFIG_HOME")
    base = Path(base) if base and Path(base).is_absolute() else Path.home() / ".config"
    return base / "nmd" / "daemon.json"


def load_daemon_config(path, *, expected_uid=None):
    """Read a regular, non-symlink config and reject a writable parent.

    ``open()`` follows the final symlink, so a check after the read can be
    shown a different inode than the one that was parsed. The fd is fstat'd
    before the bytes are trusted.
    """
    path = Path(path)
    flags = os.O_RDONLY | os.O_CLOEXEC
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        fd = os.open(path, flags)
    except OSError as exc:
        if exc.errno == errno.ELOOP:
            raise DaemonError("config_not_regular") from exc
        raise DaemonError("config_unreadable") from exc
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
            raise DaemonError("config_not_regular")
        if stat.S_IMODE(info.st_mode) & 0o022:
            raise DaemonError("config_group_or_world_writable")
        if expected_uid is not None and info.st_uid != expected_uid:
            raise DaemonError("config_owner_changed")
        _require_trusted_path(path)
        data = os.read(fd, 65537)
    finally:
        os.close(fd)
    if len(data) > 65536:
        raise DaemonError("config_too_large")
    try:
        value = json.loads(data)
    except ValueError as exc:
        raise DaemonError("config_invalid_json") from exc
    return validate_daemon_config(value)


def write_daemon_config(path, value):
    validated = validate_daemon_config(value)
    path = Path(path)
    macos_prepare._create_private_parents(path.parent)
    payload = json.dumps(validated, ensure_ascii=False, indent=2, sort_keys=True).encode() + b"\n"
    macos_prepare._atomic_private_write(path.parent, path.name, payload)
    return path


def _exit_inputs(raw, current):
    """Normalize a panel or caller update. Unknown keys are refused.

    ``proxy_name`` may be omitted; the saved name is kept so a server/port
    edit does not rename the mihomo proxy. There is no default port: the
    caller must send one. Tailscale advertisements do not supply a port.
    """
    if not isinstance(raw, dict):
        raise DaemonError("invalid_body")
    if set(raw) - {"server", "port", "proxy_name"} or not {"server", "port"} <= set(raw):
        raise DaemonError("invalid_body")
    merged = {"server": raw["server"], "port": raw["port"]}
    if "proxy_name" in raw:
        merged["proxy_name"] = raw["proxy_name"]
    elif isinstance(current, dict) and "proxy_name" in current:
        merged["proxy_name"] = current["proxy_name"]
    try:
        inputs = macos_prepare.validate_inputs(merged)
    except ValueError as exc:
        raise DaemonError(str(exc)) from None
    if inputs["server"] == macos_coexist.PLACEHOLDER_SOCKS_HOST:
        raise DaemonError("placeholder_inputs")
    return inputs


def update_takeover_inputs(path, raw):
    """Replace takeover.inputs only. on_boot and every other field stay.

    Does not start a takeover, clear an exit node, or load launchd.
    Existing files that only have server/port/proxy_name stay valid.
    """
    path = Path(path)
    config = load_daemon_config(path, expected_uid=os.geteuid())
    before = config["takeover"]
    inputs = _exit_inputs(raw, before["inputs"])
    _prepare_config_replace(path)
    updated = {
        "schema_version": config["schema_version"],
        "dashboard": dict(config["dashboard"]),
        "takeover": dict(before, inputs=inputs),
    }
    if updated["takeover"]["on_boot"] is not before["on_boot"]:
        raise DaemonError("invalid_on_boot")
    write_daemon_config(path, updated)
    loaded = load_daemon_config(path, expected_uid=os.geteuid())
    if loaded["takeover"]["on_boot"] is not before["on_boot"]:
        raise DaemonError("invalid_on_boot")
    if loaded["takeover"]["inputs"] != inputs:
        raise DaemonError("invalid_inputs")
    return loaded


def _require_trusted_path(path):
    """Reject a symlink or a replaceable ancestor. The leaf may be the file."""
    try:
        macos_takeover.assert_private_ancestors(path)
    except macos_takeover.TakeoverError as exc:
        if str(exc) == "unsafe_path_parent":
            raise DaemonError("config_group_or_world_writable") from exc
        raise DaemonError("config_not_regular") from exc


def check_private_config(path, *, expected_uid=None):
    """The root supervisor re-checks this user-owned file before trusting it."""
    _require_trusted_path(path)
    info = os.lstat(path)
    if stat.S_IMODE(info.st_mode) & 0o022:
        raise DaemonError("config_group_or_world_writable")
    if not stat.S_ISREG(info.st_mode):
        raise DaemonError("config_not_regular")
    if expected_uid is not None and info.st_uid != expected_uid:
        raise DaemonError("config_owner_changed")
    return True


# --- IPC: one JSON line per connection ----------------------------------------


def _uid_from_cred(platform, data):
    """Parse a uid from one platform's peer-credential buffer.

    Darwin ``struct xucred`` starts with ``u_int cr_version`` then ``uid_t
    cr_uid``. ``cr_ngroups`` is a short, so the buffer is not three ints, and
    a 12-byte ``getsockopt`` is rejected by the kernel. Linux ``struct ucred``
    is pid, uid, gid.
    """
    if not data:
        return -1
    if platform == "darwin":
        if len(data) < 8:
            return -1
        version, uid = struct.unpack_from("@Ii", data)
        if version != 0 or uid < 0:
            return -1
        return uid
    width = struct.calcsize("@iii")
    if len(data) < width:
        return -1
    _pid, uid, _gid = struct.unpack_from("@iii", data)
    return uid if uid >= 0 else -1


def peer_uid(conn):
    """Peer credentials: LOCAL_PEERCRED on Darwin, SO_PEERCRED on Linux."""
    try:
        if sys.platform == "darwin":
            option = getattr(socket, "LOCAL_PEERCRED", 0x001)
            level = getattr(socket, "SOL_LOCAL", 0)
            # sizeof(struct xucred) is 76 on LP64; ask for more and parse the prefix.
            data = conn.getsockopt(level, option, 256)
            platform = "darwin"
        else:
            option = getattr(socket, "SO_PEERCRED", 17)
            level = socket.SOL_SOCKET
            data = conn.getsockopt(level, option, struct.calcsize("@iii"))
            platform = "linux"
    except OSError:
        return -1
    return _uid_from_cred(platform, data)


class DaemonIPCServer:
    """Root-owned socket; strict single-object JSON; closed command set."""

    def __init__(self, socket_path, dispatch, *, peer_uid_fn=peer_uid,
                 group=SOCKET_GROUP, mode=SOCKET_MODE):
        self.socket_path = Path(socket_path)
        self.dispatch = dispatch
        self.peer_uid_fn = peer_uid_fn
        self.group = group
        self.mode = mode
        self._socket = None

    def bind(self):
        try:
            info = self.socket_path.lstat()
        except FileNotFoundError:
            info = None
        if info is not None:
            # unlink() removes a symlink itself. A regular file at this path
            # is not ours to delete.
            if stat.S_ISLNK(info.st_mode) or stat.S_ISSOCK(info.st_mode):
                self.socket_path.unlink()
            else:
                raise DaemonError("socket_path_not_socket")
        server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        server.bind(str(self.socket_path))
        if self.group is not None:
            with contextlib.suppress(KeyError, OSError, PermissionError):
                os.chown(self.socket_path, -1, grp.getgrnam(self.group).gr_gid)
        os.chmod(self.socket_path, self.mode)
        server.listen(4)
        self._socket = server
        return self

    def close(self):
        if self._socket is not None:
            with contextlib.suppress(OSError):
                self._socket.close()
            self._socket = None
            with contextlib.suppress(OSError):
                self.socket_path.unlink()

    def _answer(self, conn):
        conn.settimeout(IPC_TIMEOUT)
        try:
            chunks, total = [], 0
            while total <= IPC_MAX_BYTES:
                block = conn.recv(IPC_MAX_BYTES + 1 - total)
                if not block:
                    break
                chunks.append(block)
                total += len(block)
                if b"\n" in block:
                    break
            payload = b"".join(chunks)
        except OSError:
            return
        if not payload or len(payload) > IPC_MAX_BYTES:
            reply = {"error": "invalid_payload"}
        else:
            try:
                message = json.loads(payload.decode("utf-8"))
            except (UnicodeDecodeError, ValueError):
                message = None
            if not isinstance(message, dict):
                reply = {"error": "invalid_payload"}
            else:
                try:
                    reply = self.dispatch(message, self.peer_uid_fn(conn))
                except DaemonError as exc:
                    reply = {"error": str(exc)}
                except Exception:
                    reply = {"error": "internal_error"}
        with contextlib.suppress(OSError):
            conn.sendall(json.dumps(reply, ensure_ascii=False).encode() + b"\n")

    def serve_forever(self, stop_event=None):
        stop_event = stop_event or threading.Event()
        if self._socket is None:
            self.bind()
        self._socket.settimeout(0.5)
        while not stop_event.is_set():
            try:
                conn, _ = self._socket.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            try:
                self._answer(conn)
            finally:
                with contextlib.suppress(OSError):
                    conn.close()


class DaemonClientBridge:
    """TTL-cached status relay; a dead socket never blocks the dashboard."""

    def __init__(self, socket_path=SOCKET_PATH, ttl=5.0, clock=None):
        self._client = DaemonIPCClient(socket_path, timeout=1.5)
        self._ttl = ttl
        self._clock = clock or time.monotonic
        self._cached = None
        self._at = -1e12

    def status_cached(self):
        if self._cached is None or self._clock() - self._at >= self._ttl:
            try:
                self._cached = self._client.status()
            except DaemonError as exc:
                self._cached = {"error": str(exc)}
            self._at = self._clock()
        return self._cached

    def stop_takeover(self):
        # Status stays on the short client. Stop has to wait out a ready
        # loop plus DNS cleanup, or a timeout looks like a finished stop.
        client = DaemonIPCClient(self._client.socket_path, timeout=_stop_ipc_timeout())
        try:
            return client.stop_takeover()
        except DaemonError as exc:
            return {"error": str(exc)}


class DaemonIPCClient:
    def __init__(self, socket_path, timeout=IPC_TIMEOUT):
        self.socket_path = str(socket_path)
        self.timeout = timeout

    def _call(self, message):
        sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        sock.settimeout(self.timeout)
        try:
            sock.connect(self.socket_path)
            sock.sendall(json.dumps(message).encode() + b"\n")
            # One request per connection: half-close so the server can treat
            # end-of-input as a complete (or truncated) payload.
            with contextlib.suppress(OSError):
                sock.shutdown(socket.SHUT_WR)
            data = sock.recv(IPC_MAX_BYTES + 1)
        except OSError as exc:
            raise DaemonError("daemon_unavailable") from exc
        finally:
            sock.close()
        try:
            reply = json.loads(data.decode("utf-8"))
        except (UnicodeDecodeError, ValueError):
            raise DaemonError("invalid_reply") from None
        return reply if isinstance(reply, dict) else {"error": "invalid_reply"}

    def status(self):
        return self._call({"cmd": "status"})

    def stop_takeover(self):
        try:
            return self._call({"cmd": "takeover.stop"})
        except DaemonError as exc:
            # A connect/read timeout is not "no daemon". The supervisor may
            # still be rolling the network back.
            cause = exc.__cause__
            if isinstance(cause, TimeoutError) or isinstance(cause, socket.timeout):
                raise DaemonError("stop_timeout") from exc
            raise

    def start_takeover(self, rollback_after_seconds=None):
        message = {"cmd": "takeover.start"}
        if rollback_after_seconds is not None:
            message["rollback_after_seconds"] = rollback_after_seconds
        return self._call(message)


# --- root supervisor ----------------------------------------------------------

SESSION_FILE = "daemon-session.json"
PHASE_DIRECT = "direct"
PHASE_STARTING = "starting"
PHASE_ACTIVE = "active"
PHASE_NEEDS_ROLLBACK = "needs_rollback"
PHASE_ROLLED_BACK = "rolled_back"
_PHASES = (PHASE_DIRECT, PHASE_STARTING, PHASE_ACTIVE, PHASE_NEEDS_ROLLBACK, PHASE_ROLLED_BACK)


def _darwin_boot_id():
    try:
        result = subprocess.run(["/usr/sbin/sysctl", "-n", "kern.boottime"],
                                capture_output=True, text=True, timeout=3)
    except (OSError, subprocess.SubprocessError):
        return None
    match = re.search(r"sec\s*=\s*(\d+)", result.stdout)
    return int(match.group(1)) if match else None


def _linux_boot_id():
    try:
        for line in Path("/proc/stat").read_text().splitlines():
            if line.startswith("btime "):
                return int(line.split()[1])
    except (OSError, ValueError, IndexError):
        pass
    return None


def boot_id():
    if sys.platform == "darwin":
        return _darwin_boot_id()
    return _linux_boot_id()


def run_mihomo_validate(mihomo, config_path, work_dir, timeout=30):
    """Delegate to the shared allowlisted ``-d`` validation."""
    return macos_takeover.run_mihomo_validate(mihomo, config_path, work_dir, timeout)


class RootSupervisor:
    """Owns the takeover; every host interaction is injectable for tests."""

    def __init__(self, config, state_dir, *, runner=None, mutator=None,
                 spawner=None, tcp=None, exists=None, sleep=None, now=None,
                 wall=None, boottime=None, socket_path=SOCKET_PATH, validator=None,
                 geodata_dir=None, config_path=None):
        self.config = validate_daemon_config(config)
        # When set, each start re-reads takeover.inputs from this file.
        # on_boot stays the value this process loaded.
        self.config_path = None if config_path is None else Path(config_path)
        takeover = self.config["takeover"]
        state_dir = Path(state_dir)
        if not state_dir.is_absolute():
            state_dir = Path.cwd() / state_dir
        if state_dir.is_symlink():
            raise DaemonError("state_dir_symlink")
        try:
            macos_takeover.assert_private_ancestors(state_dir)
        except macos_takeover.TakeoverError as exc:
            if str(exc) == "unsafe_path_symlink":
                raise DaemonError("state_dir_symlink") from exc
            raise DaemonError("unsafe_state_dir") from exc
        self.state_dir = state_dir
        self.runner = runner or macos_prepare.execute
        self.sleep = sleep or time.sleep
        self.now = now or time.monotonic
        # Wall time is what moves across Darwin sleep. Tests that inject
        # ``now`` pass the same clock as ``wall`` unless they want a wake.
        self.wall = wall or time.time
        self._previous_power = None
        self._wake_pending = False
        self.last_wake = None
        self.boottime = boottime or boot_id
        self.validator = validator or run_mihomo_validate
        self.geodata_dir = geodata_dir
        mihomo = macos_takeover.first_mihomo(exists=exists, override=takeover["mihomo_path"])
        if mutator is None:
            def mutator(argv):  # noqa: E306
                return macos_takeover.execute_mutating(argv, mihomo_path=mihomo)
        self.mutator = mutator
        self.spawner = spawner
        live_tcp = tcp is None
        if tcp is None:
            import macos_readonly
            tcp = macos_readonly.tcp_connect
        self.tcp = tcp
        # Tests inject tcp and a separate overseas callable. Production uses
        # the live probe, which is not the bare SOCKS connect.
        self.overseas = macos_takeover.live_overseas_probe if live_tcp else (lambda: True)
        self._log_cursor = None
        self.rollback_deadline_unix = None
        self.tailnet_interface = None
        self.exists = exists or (lambda path: Path(path).is_file() and os.access(path, os.X_OK))
        self.mihomo = mihomo
        self.tailscale = macos_takeover.first_tailscale(self.exists)
        self.socket_path = socket_path
        self._lock = threading.Lock()
        self._cancel = threading.Event()
        self._settled = threading.Event()
        self._settled.set()
        self.phase = PHASE_DIRECT
        self.result = None
        self.snapshot_name = None
        self.last_rollback = None
        self.boot = None
        self.started_at = None
        self.failures = 0
        self.mutations = []
        self.checks = []
        self.process = None
        self._ipc = None

    # -- persistence ----------------------------------------------------------

    def _session_path(self):
        return self.state_dir / SESSION_FILE

    def _persist_session(self):
        # The deadline belongs to the in-progress test only. A finished phase
        # keeps it out of the file so the next start does not inherit it.
        active = self.phase in (PHASE_STARTING, PHASE_ACTIVE)
        payload = {"schema_version": DAEMON_SCHEMA_VERSION, "label": LABEL,
                   "boot_id": self.boot, "phase": self.phase, "result": self.result,
                   "snapshot_name": self.snapshot_name, "started_at": self.started_at,
                   "rollback_deadline_unix": self.rollback_deadline_unix if active else None,
                   "tailnet_interface": self.tailnet_interface if active else None,
                   "updated_at": time.strftime("%Y-%m-%dT%H:%M:%S+00:00", time.gmtime())}
        macos_prepare._create_private_parents(self.state_dir)
        macos_prepare._atomic_private_write(
            self.state_dir, SESSION_FILE,
            json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True).encode() + b"\n")

    def _load_session(self):
        try:
            data = json.loads(self._session_path().read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        return data if isinstance(data, dict) else None

    def _record_failed_start(self, outcome, extra):
        """Persist a run record even when the start never reached the cutover."""
        self.result = outcome
        self._persist_session()
        stamp = time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
        record = {"schema_version": DAEMON_SCHEMA_VERSION, "kind": "nmd_daemon_run",
                  "result": outcome, "phase": self.phase,
                  "boot_id": self.boot, "started_at": self.started_at,
                  "mutations": [], "rollback": None}
        record.update(extra or {})
        macos_prepare._atomic_private_write(
            self.state_dir, f"takeover-{stamp}.json",
            json.dumps(record, ensure_ascii=False, indent=2, sort_keys=True).encode() + b"\n")

    def _record_run(self, outcome, rollback):
        stamp = time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
        record = {"schema_version": DAEMON_SCHEMA_VERSION, "kind": "nmd_daemon_run",
                  "result": outcome, "phase": self.phase,
                  "boot_id": self.boot, "started_at": self.started_at,
                  "rollback_deadline_unix": self.rollback_deadline_unix,
                  "mutations": list(self.mutations), "rollback": rollback}
        macos_prepare._atomic_private_write(
            self.state_dir, f"takeover-{stamp}.json",
            json.dumps(record, ensure_ascii=False, indent=2, sort_keys=True).encode() + b"\n")

    # -- lifecycle ------------------------------------------------------------

    def _recover_leftovers(self):
        """An 'active' session from a dead supervisor is rolled back first."""
        session = self._load_session()
        if session is None:
            return
        self.boot = session.get("boot_id")
        self.result = session.get("result")
        self.started_at = session.get("started_at")
        name = session.get("snapshot_name")
        self.snapshot_name = name if isinstance(name, str) else None
        raw_deadline = session.get("rollback_deadline_unix")
        self.rollback_deadline_unix = (
            raw_deadline if type(raw_deadline) is int and not isinstance(raw_deadline, bool)
            else None)
        raw_iface = session.get("tailnet_interface")
        self.tailnet_interface = raw_iface if isinstance(raw_iface, str) else None
        self.phase = session.get("phase") if session.get("phase") in _PHASES else PHASE_DIRECT
        if session.get("phase") in (PHASE_ACTIVE, PHASE_STARTING, PHASE_NEEDS_ROLLBACK):
            # starting: we may already have cleared the exit node. active: the
            # takeover is still logically on. needs_rollback: a previous
            # restore did not finish. All three use the pinned snapshot.
            # A pending rollback already has an outcome (critical_failures and
            # the other boot-suppressing results). Replacing that with
            # recovered_leftovers would let on_boot start another takeover
            # the moment the restore succeeds.
            pending = session.get("phase") == PHASE_NEEDS_ROLLBACK
            prior = self.result if pending and self.result in SUPPRESS_BOOT_RESULTS else None
            # A restart still restores immediately. It does not resume the
            # takeover. If the saved test deadline has already passed, the
            # result is the safety timer rather than a generic recovery.
            timer_due = (self.rollback_deadline_unix is not None
                         and session.get("phase") in (PHASE_ACTIVE, PHASE_STARTING)
                         and self.wall() >= self.rollback_deadline_unix)
            try:
                rollback = self._rollback_now()
            except Exception as exc:
                rollback = {"result": f"rollback_error:{type(exc).__name__}"}
            self.last_rollback = rollback
            self.phase = (PHASE_ROLLED_BACK if rollback.get("result") == "rollback_restored"
                          else PHASE_NEEDS_ROLLBACK)
            if prior is not None:
                self.result = prior
            elif timer_due:
                self.result = "rollback_after"
            else:
                self.result = "recovered_leftovers"
            self.process = None
            self._persist_session()
            self._record_run(self.result, rollback)

    def _boot_policy(self):
        """True boot with on_boot and a healthy history resumes takeover.

        KeepAlive restarts within the same boot never auto-resume: that is the
        anti-flap rule, since launchd would otherwise re-takeover every 10s.
        """
        current = self.boottime()
        if current is None:
            return
        same_boot = current == self.boot
        self.boot = current
        if self.phase == PHASE_NEEDS_ROLLBACK:
            # Do not take a fresh snapshot, and do not start, while the
            # previous cutover is only partly undone.
            self._persist_session()
            return
        takeover = self.config["takeover"]
        should = (takeover["on_boot"] and not same_boot
                  and self.result not in SUPPRESS_BOOT_RESULTS
                  and self.phase not in (PHASE_ACTIVE, PHASE_STARTING))
        if should:
            self.start_takeover(reason="boot")
        else:
            self._persist_session()

    # -- takeover -------------------------------------------------------------

    def start_takeover(self, reason="manual", rollback_after_seconds=None):
        """Fresh snapshot before every start — including boot. Then cutover.

        ``rollback_after_seconds`` is an explicit test timer for this start.
        It is not read from daemon.json and it does not change on_boot.
        """
        self._lock.acquire()
        try:
            return self._start_takeover_locked(reason, rollback_after_seconds)
        finally:
            self._lock.release()

    def _refresh_inputs_locked(self):
        """Load takeover.inputs from daemon.json. None means keep memory.

        A missing path is the test and dict-constructed supervisor. A present
        path is the file the panel updates. Failure returns before any
        snapshot or ``tailscale set``. on_boot is not replaced.
        """
        if self.config_path is None:
            return None
        try:
            loaded = load_daemon_config(self.config_path)
        except DaemonError as exc:
            return {"error": "inputs_unreadable", "reason": str(exc)}
        inputs = loaded["takeover"]["inputs"]
        if inputs["server"] == macos_coexist.PLACEHOLDER_SOCKS_HOST:
            return {"error": "placeholder_inputs"}
        current = self.config["takeover"]
        if current["inputs"] != inputs:
            self.config = dict(self.config, takeover=dict(current, inputs=inputs))
        return None

    def _rollback_after_due_locked(self):
        deadline = self.rollback_deadline_unix
        if type(deadline) is not int or isinstance(deadline, bool):
            return False
        try:
            return self.wall() >= deadline
        except Exception:
            return False

    def _timer_stop_locked(self, process, mutations):
        if not self._rollback_after_due_locked():
            return None
        rollback = self._finish_locked("rollback_after", process, mutations)
        return {"result": rollback.get("result", "stopped"), "reason": "rollback_after"}

    def _overseas_ok(self):
        try:
            return bool(self.overseas())
        except Exception:
            return False

    def _read_mihomo_log(self):
        cursor = self._log_cursor
        if cursor is None:
            return ""
        return cursor.read_new()

    def _active_wait_seconds(self):
        interval = self.config["takeover"]["check_interval_seconds"]
        deadline = self.rollback_deadline_unix
        if type(deadline) is not int or isinstance(deadline, bool):
            return interval
        try:
            remaining = deadline - self.wall()
        except Exception:
            return interval
        if remaining >= interval:
            return interval
        if remaining <= 1:
            return 1
        return max(1, int(remaining))

    def _start_takeover_locked(self, reason, rollback_after_seconds=None):
        if self.phase == PHASE_NEEDS_ROLLBACK:
            return {"error": "rollback_pending"}
        if self.phase == PHASE_ACTIVE:
            return {"result": "already_active"}
        if macos_takeover.native_foreground_trial_conflict():
            return {"error": "native_foreground_trial_conflict"}
        seconds = None
        if rollback_after_seconds is not None:
            try:
                seconds = _bounded_int(
                    rollback_after_seconds, 60, 8 * 3600, "invalid_rollback_after")
            except DaemonError as exc:
                return {"error": str(exc)}
        # The panel writes daemon.json without restarting this process.
        # Pick up that SOCKS target here. Do not adopt on_boot from the file.
        refreshed = self._refresh_inputs_locked()
        if refreshed:
            return refreshed
        takeover = self.config["takeover"]
        inputs = takeover["inputs"]
        if inputs["server"] == macos_coexist.PLACEHOLDER_SOCKS_HOST:
            return {"error": "placeholder_inputs"}
        # Shared pre-network prefix. Fail closed before the exit-node clear.
        profile = takeover["profile"] or json.loads(
            (Path(__file__).resolve().parents[1]
             / "examples/macos-mihomo-coexist.experiment.json").read_text(encoding="utf-8"))
        try:
            plan = macos_takeover.prepare_pinned_takeover(
                runner=self.runner, inputs=inputs, profile=profile,
                state_dir=self.state_dir, mihomo=self.mihomo,
                geodata_dir=self.geodata_dir, exists=self.exists,
                validate=self.validator)
        except macos_takeover.TakeoverError as exc:
            # Work-dir failures keep their code. Pin failures stay snapshot_failed.
            code = str(exc)
            if code in {"invalid_snapshot_name", "state_dir_symlink"}:
                return {"error": "snapshot_failed", "detail": code}
            if code in {"work_dir_unusable", "work_dir_symlink", "work_dir_writable",
                        "unsafe_path_component", "path_unusable", "unsafe_path_parent",
                        "unsafe_path_symlink"}:
                return {"error": code}
            raise
        if plan.code == "no_interface":
            return {"error": "tailnet_interface_unavailable"}
        if plan.code == "config_not_confined":
            return {"error": "mihomo_t_failed", "detail": "config_not_confined"}
        if plan.code == "validate_failed":
            self._record_failed_start("mihomo_t_failed", {
                "detail": plan.detail, "geodata_staged": plan.staged,
                "geodata_missing": plan.missing})
            return {"error": "mihomo_t_failed", "detail": plan.detail,
                    "geodata_staged": plan.staged, "geodata_missing": plan.missing}
        if plan.code == "preflight":
            return {"error": "preflight_failed",
                    "has_198_18": plan.summary.get("has_198_18"),
                    "mihomo_running": plan.summary.get("mihomo_running")}
        if plan.code == "prefs_unavailable":
            tail = plan.summary.get("tailscale")
            prefs = tail.get("prefs") if isinstance(tail, dict) else None
            return {"error": "snapshot_prefs_unavailable", "prefs": prefs}
        staged = plan.staged
        config_dir = plan.config_dir
        config_path = plan.config_path
        self.snapshot_name = plan.snapshot_name
        self._settled.clear()
        self._wake_pending = False
        self.tailnet_interface = plan.iface
        self.rollback_deadline_unix = None if seconds is None else int(self.wall()) + seconds
        self.phase = PHASE_STARTING
        self.started_at = time.strftime("%Y-%m-%dT%H:%M:%S+00:00", time.gmtime())
        self._persist_session()
        if self._cancel.is_set():
            self.phase = PHASE_DIRECT
            self._cancel.clear()
            self._persist_session()
            self._settled.set()
            return {"result": "stopped", "reason": "manual_stop"}
        mutations = []
        process = None
        try:
            try:
                self.mutator([self.tailscale, "set", "--exit-node="])
            except macos_takeover.TakeoverError as exc:
                self.phase = PHASE_DIRECT
                self._record_failed_start("exit_node_clear_failed", {"detail": str(exc)})
                return {"error": "exit_node_clear_failed", "detail": str(exc)}
            mutations.append([self.tailscale, "set", "--exit-node="])
            if not macos_takeover.config_is_direct_regular(config_dir, config_path):
                self._finish_locked("config_not_confined", None, mutations)
                return {"error": "config_not_confined"}
            log_path = config_dir / "mihomo.log"
            self._log_cursor = macos_takeover.MihomoLogCursor(log_path)
            process = macos_takeover.MihomoProcess(
                macos_takeover.launch_argv(self.mihomo, config_dir, config_path),
                str(log_path))
            process.start(spawner=self.spawner)
            macos_takeover.write_owner(
                self.state_dir, process.pid, self.mihomo, str(config_dir),
                runner=self.runner)
            ready_by = self.now() + macos_takeover.READY_TIMEOUT_SECONDS
            self._previous_power = (self.wall(), self.now())
            while self.now() < ready_by:
                if self._cancel.is_set():
                    rollback = self._finish_locked("manual_stop", process, mutations)
                    return {"result": rollback.get("result", "stopped"), "reason": "manual_stop"}
                timed = self._timer_stop_locked(process, mutations)
                if timed is not None:
                    return timed
                if macos_takeover.native_dns_is_ready(self.runner):
                    break
                if not process.alive():
                    self._finish_locked("mihomo_exited_early", process, mutations)
                    return {"error": "mihomo_exited_early"}
                # Let stop/status run during the wait. Reacquire before touching state.
                self._lock.release()
                try:
                    self.sleep(macos_takeover.READY_POLL_SECONDS)
                finally:
                    self._lock.acquire()
                # Supervisor shutdown can finish the run while this lock is dropped.
                if self.phase != PHASE_STARTING:
                    rollback = self.last_rollback or {}
                    return {"result": rollback.get("result", "stopped"),
                            "reason": self.result or "stopped"}
                wake_rollback = self._consume_start_wake_locked(process, mutations)
                if wake_rollback is not None:
                    return {"result": wake_rollback.get("result"), "reason": "wake_restore"}
            else:
                if self._cancel.is_set():
                    rollback = self._finish_locked("manual_stop", process, mutations)
                    return {"result": rollback.get("result", "stopped"), "reason": "manual_stop"}
                timed = self._timer_stop_locked(process, mutations)
                if timed is not None:
                    return timed
                self._finish_locked("ready_timeout", process, mutations)
                return {"error": "ready_timeout"}
            if self._cancel.is_set():
                rollback = self._finish_locked("manual_stop", process, mutations)
                return {"result": rollback.get("result", "stopped"), "reason": "manual_stop"}
            timed = self._timer_stop_locked(process, mutations)
            if timed is not None:
                return timed
        except Exception as exc:
            if process is not None or mutations:
                self._finish_locked(f"takeover_error:{type(exc).__name__}", process, mutations)
            else:
                self.phase, self.result = PHASE_DIRECT, f"takeover_error:{type(exc).__name__}"
                self._persist_session()
            if isinstance(exc, macos_takeover.TakeoverError):
                return {"error": str(exc)}
            return {"error": type(exc).__name__}
        finally:
            self._settled.set()
        if self.phase != PHASE_STARTING:
            rollback = self.last_rollback or {}
            return {"result": rollback.get("result", "stopped"),
                    "reason": self.result or "stopped"}
        self.process = process
        self.mutations = mutations
        self.checks = macos_takeover._watch_checks(
            inputs, runner=self.runner, tcp=self.tcp, exists=self.exists,
            log_read=self._read_mihomo_log, overseas=self._overseas_ok)
        self.failures = 0
        self.phase = PHASE_ACTIVE
        self.result = None
        self._wake_pending = False
        self._previous_power = (self.wall(), self.now())
        self._persist_session()
        return {"result": "takeover_active", "reason": reason,
                "geodata_staged": staged,
                "tailnet_interface": self.tailnet_interface,
                "rollback_after_seconds": seconds}

    def _rollback_now(self):
        return macos_takeover.rollback(
            self.state_dir, runner=self.runner, mutator=self.mutator,
            sleep=self.sleep, now=self.now, tailscale_path=self.tailscale,
            snapshot_name=self.snapshot_name)

    def _finish_locked(self, outcome, process, mutations):
        """Shared teardown+rollback for every exit path; caller holds the lock.

        A restore that did not actually put the snapshot values back stays
        ``needs_rollback``. Calling that ``rolled_back`` would make the next
        launchd restart skip it.
        """
        if process is not None:
            process.terminate_group()
        self.mutations = list(mutations)
        try:
            rollback = self._rollback_now()
        except Exception as exc:  # keep the supervisor alive on rollback crashes
            rollback = {"result": f"rollback_error:{type(exc).__name__}"}
        self.last_rollback = rollback
        self.phase = (PHASE_ROLLED_BACK if rollback.get("result") == "rollback_restored"
                      else PHASE_NEEDS_ROLLBACK)
        self.result = outcome
        self.failures = 0
        self.process = None
        self.checks = []
        self._cancel.clear()
        self._persist_session()
        self._record_run(outcome, rollback)
        return rollback

    def _retry_rollback(self):
        """One more attempt at an unfinished restore. Does not start a takeover."""
        with self._lock:
            return self._retry_rollback_locked()

    def _retry_rollback_locked(self):
        if self.phase != PHASE_NEEDS_ROLLBACK:
            return True
        try:
            rollback = self._rollback_now()
        except Exception as exc:
            rollback = {"result": f"rollback_error:{type(exc).__name__}"}
        self.last_rollback = rollback
        if rollback.get("result") != "rollback_restored":
            return False
        self.phase = PHASE_ROLLED_BACK
        self._persist_session()
        self._record_run(self.result or "rollback_retried", rollback)
        return True

    def _note_power_locked(self):
        sample = (self.wall(), self.now())
        previous = self._previous_power
        self._previous_power = sample
        if previous is None:
            return None
        return macos_takeover.classify_power_gap(
            previous[0], sample[0], previous[1], sample[1])

    def _wake_decision_locked(self, *, require_native_dns, mihomo_alive):
        try:
            snapshot = macos_takeover._load_snapshot(
                macos_takeover._select_snapshot(self.state_dir, self.snapshot_name))
        except macos_takeover.TakeoverError:
            snapshot = None
        observed = macos_takeover.observe_takeover_state(
            self.runner, tailscale_path=self.tailscale)
        if snapshot is None:
            return {"action": "rollback", "reasons": ["snapshot_unreadable"]}
        expected_status, expected_reason = macos_takeover._snapshot_proxy_meta(snapshot)
        return macos_takeover.wake_decision(
            woke=True, deadline_due=False, mihomo_alive=mihomo_alive,
            observed=observed,
            expected_proxy=macos_takeover.expected_proxy_from_snapshot(snapshot),
            require_native_dns=require_native_dns,
            expected_proxy_status=expected_status,
            expected_proxy_reason=expected_reason)

    def _on_wake_locked(self):
        """Re-validate or restore. Never starts a takeover and never changes on_boot."""
        if self.phase == PHASE_STARTING:
            self._wake_pending = True
            self.last_wake = {"action": "pending", "reasons": ["starting"]}
            return self.last_wake
        if self.phase == PHASE_NEEDS_ROLLBACK:
            self._retry_rollback_locked()
            self.last_wake = {"action": "retry_rollback", "reasons": ["needs_rollback"],
                              "result": (self.last_rollback or {}).get("result")}
            return self.last_wake
        if self.phase != PHASE_ACTIVE:
            self.last_wake = {"action": "none", "reasons": [self.phase]}
            return self.last_wake
        alive = self.process.alive() if self.process is not None else False
        decision = self._wake_decision_locked(require_native_dns=True, mihomo_alive=alive)
        self.last_wake = decision
        if decision["action"] == "rollback":
            self._finish_locked("wake_restore", self.process, self.mutations)
        return decision

    def observe_power(self):
        """One power sample. A wake restores a broken residency and does not cut over."""
        with self._lock:
            kind = self._note_power_locked()
            if kind != "wake":
                return self.last_wake
            return self._on_wake_locked()

    def _consume_start_wake_locked(self, process, mutations):
        """Ready-loop hook. Caller holds the lock and still owns ``process``."""
        kind = self._note_power_locked()
        pending = self._wake_pending or kind == "wake"
        self._wake_pending = False
        if not pending:
            return None
        alive = process.alive() if process is not None else False
        decision = self._wake_decision_locked(require_native_dns=False, mihomo_alive=alive)
        self.last_wake = decision
        if decision["action"] != "rollback":
            return None
        return self._finish_locked("wake_restore", process, mutations)

    def stop_takeover(self, reason="manual_stop"):
        self._cancel.set()
        with self._lock:
            if self.phase == PHASE_ACTIVE:
                rollback = self._finish_locked(reason, self.process, self.mutations)
                return {"result": rollback.get("result", "rollback_restored"),
                        "reason": reason}
            if self.phase == PHASE_NEEDS_ROLLBACK:
                # Recovery is still unfinished. One more attempt; do not
                # report not_active, or the caller would bootout the
                # supervisor that is still restoring.
                self._cancel.clear()
                self._retry_rollback_locked()
                rollback = self.last_rollback or {}
                return {"result": rollback.get("result") or "rollback_incomplete",
                        "reason": reason}
            if self.phase != PHASE_STARTING:
                self._cancel.clear()
                return {"result": "not_active"}
        # The starter owns the teardown and clears the cancel when it finishes.
        if not self._settled.wait(macos_takeover.READY_TIMEOUT_SECONDS
                                  + macos_takeover.CLEANUP_TIMEOUT_SECONDS):
            return {"result": "stop_pending", "reason": reason}
        with self._lock:
            rollback = self.last_rollback or {}
            return {"result": rollback.get("result", self.result or "stopped"),
                    "reason": reason}

    # -- health ---------------------------------------------------------------

    def _watchdog_once(self):
        """One health cycle under the lock. False means the run ended."""
        with self._lock:
            if self.phase != PHASE_ACTIVE:
                return True
            if self._timer_stop_locked(self.process, self.mutations) is not None:
                return False
            if self.process is not None and not self.process.alive():
                self._finish_locked("mihomo_exited", self.process, self.mutations)
                return False
            cycle_failed = False
            for name, critical, check in self.checks:
                try:
                    ok = check()
                except macos_takeover.TakeoverError:
                    ok = False
                if ok or not critical:
                    continue
                cycle_failed = True
            if not cycle_failed:
                self.failures = 0
                return True
            self.failures += 1
            if self.failures >= self.config["takeover"]["critical_failures"]:
                self._finish_locked("critical_failures", self.process, self.mutations)
                return False
            return True

    # -- interface ------------------------------------------------------------

    def dispatch(self, message, uid):
        if not isinstance(message, dict) or not isinstance(message.get("cmd"), str):
            return {"error": "invalid_command"}
        cmd = message["cmd"]
        extra = set(message) - {"cmd"}
        if extra and not (cmd == "takeover.start" and extra == {"rollback_after_seconds"}):
            return {"error": "invalid_command"}
        if cmd == "status":
            return self.status()
        if cmd == "takeover.stop":
            outcome = self.stop_takeover()
            return {"result": outcome.get("result"), "reason": outcome.get("reason")}
        if cmd == "takeover.start":
            if uid != 0:
                return {"error": "not_authorized"}
            return self.start_takeover(
                reason="ipc",
                rollback_after_seconds=message.get("rollback_after_seconds"))
        return {"error": "invalid_command"}

    def status(self):
        with self._lock:
            remaining = None
            if self.phase in (PHASE_ACTIVE, PHASE_STARTING):
                deadline = self.rollback_deadline_unix
                if type(deadline) is int and not isinstance(deadline, bool):
                    try:
                        remaining = max(0, int(deadline - self.wall()))
                    except Exception:
                        remaining = None
            return {"schema_version": DAEMON_SCHEMA_VERSION, "label": LABEL,
                    "takeover_active": self.phase == PHASE_ACTIVE,
                    "phase": self.phase, "result": self.result,
                    "boot_id": self.boot, "on_boot": self.config["takeover"]["on_boot"],
                    "started_at": self.started_at,
                    "failures": self.failures,
                    "mihomo_pid": self.process.pid if self.process else None,
                    "tailnet_interface": (self.tailnet_interface
                                          if self.phase in (PHASE_ACTIVE, PHASE_STARTING)
                                          else None),
                    "rollback_after_remaining_seconds": remaining}

    def run(self, stop_event=None):
        stop_event = stop_event or threading.Event()
        self._recover_leftovers()
        self._boot_policy()
        self._ipc = DaemonIPCServer(self.socket_path, self.dispatch)
        ipc_stop = threading.Event()
        thread = threading.Thread(target=self._ipc.serve_forever, args=(ipc_stop,), daemon=True)
        thread.start()
        try:
            while not stop_event.is_set():
                self.observe_power()
                if self.phase == PHASE_ACTIVE:
                    self._watchdog_once()
                    interval = self._active_wait_seconds()
                elif self.phase == PHASE_NEEDS_ROLLBACK:
                    self._retry_rollback()
                    interval = self.config["takeover"]["check_interval_seconds"]
                else:
                    interval = IDLE_POLL_SECONDS
                stop_event.wait(interval)
        finally:
            ipc_stop.set()
            self._ipc.close()
            thread.join(timeout=2)
            with self._lock:
                if self.phase in (PHASE_ACTIVE, PHASE_STARTING, PHASE_NEEDS_ROLLBACK):
                    self._finish_locked("supervisor_stopping", self.process, self.mutations)


# --- user daemon (collector supervision; dashboard arrives in Stage 3) --------


class UserDaemon:
    """Owns the monitor collector; config changes restart the thread."""

    def __init__(self, *, monitor_config_path, state_dir, stop_event=None,
                 collect=None, load_config=None, interval=MTIME_POLL_SECONDS):
        self.monitor_config_path = Path(monitor_config_path)
        self.state_dir = Path(state_dir)
        self.stop_event = stop_event or threading.Event()
        if collect is None or load_config is None:
            import nmd_monitor
            collect = collect or nmd_monitor.collect
            load_config = load_config or nmd_monitor.load_config
        self.collect = collect
        self.load_config = load_config
        self.interval = interval
        self.collector_status = "stopped"
        self._thread = None
        self._collect_stop = None
        self._mtime = None

    def _config_mtime(self):
        try:
            return self.monitor_config_path.stat().st_mtime
        except OSError:
            return None

    def start_collector(self):
        if self._thread is not None and self._thread.is_alive():
            return
        self._collect_stop = threading.Event()
        self._thread = threading.Thread(target=self._run_collector,
                                        args=(self._collect_stop,), daemon=True)
        self._thread.start()

    def _run_collector(self, stop):
        while not stop.is_set():
            try:
                config = self.load_config(self.monitor_config_path)
                self.collector_status = "running"
                self.collect(config, self.state_dir, stop_event=stop)
                self.collector_status = "stopped"
                return
            except RuntimeError as exc:
                if "collector_already_running" not in str(exc):
                    self.collector_status = f"error:{type(exc).__name__}"
                    return
                # Someone else holds the collector lock: report and back off.
                self.collector_status = "externally_running"
                if stop.wait(RECOVER_BACKOFF_SECONDS):
                    return

    def stop_collector(self):
        if self._collect_stop is not None:
            self._collect_stop.set()
        if self._thread is not None:
            self._thread.join(timeout=10)
            self._thread = None
        self.collector_status = "stopped"

    def restart_collector(self):
        self.stop_collector()
        self.start_collector()

    def run(self):
        self._mtime = self._config_mtime()
        self.start_collector()
        try:
            while not self.stop_event.wait(self.interval):
                if self._config_mtime() != self._mtime:
                    self._mtime = self._config_mtime()
                    self.restart_collector()
        finally:
            self.stop_collector()


# --- install: launchd plists, receipts, lifecycle (user runs it, sudo helpers) --

DAEMON_PATH_KEYS = frozenset({"root_plist", "user_plist"})
ROOT_PLIST_DIR = Path("/Library/LaunchDaemons")
USER_PLIST_DIR = Path.home() / "Library" / "LaunchAgents"


def _xml(value):
    return (str(value).replace("&", "&amp;").replace("<", "&lt;")
            .replace(">", "&gt;").replace('"', "&quot;"))


def _plist(label, program_arguments):
    items = "".join(f"\t\t<string>{_xml(item)}</string>\n" for item in program_arguments)
    return ('<?xml version="1.0" encoding="UTF-8"?>\n'
            '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" '
            '"http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n'
            '<plist version="1.0">\n<dict>\n'
            f'\t<key>Label</key><string>{_xml(label)}</string>\n'
            '\t<key>ProgramArguments</key>\n\t<array>\n' + items + '\t</array>\n'
            '\t<key>RunAtLoad</key><true/>\n'
            '\t<key>KeepAlive</key><true/>\n'
            '\t<key>ThrottleInterval</key><integer>10</integer>\n'
            '</dict>\n</plist>\n')


INSTALLED_DAEMON_BINARY = Path("/Library/Application Support/nmd/nmd")
_STAGED_FRONT_DOORS = (
    Path("apps/nmd/target/release/nmd"),
    Path("apps/nmd/target/release/nmd.exe"),
    Path("apps/nmd/target/debug/nmd"),
    Path("apps/nmd/target/debug/nmd.exe"),
)


def is_checkout_build(path):
    """True when a path walks through target/debug or target/release."""
    parts = Path(path).parts
    return any(parts[index] == "target" and parts[index + 1] in ("debug", "release")
               for index in range(len(parts) - 1))


def _require_launch_target(binary):
    if is_checkout_build(binary):
        raise DaemonError("checkout_binary_refused")
    if Path(binary) != INSTALLED_DAEMON_BINARY:
        raise DaemonError("installed_binary_untrusted")


def _require_absolute(path):
    if is_checkout_build(path):
        raise DaemonError("checkout_binary_refused")
    if not Path(path).is_absolute():
        raise DaemonError("installed_binary_untrusted")


def _require_home(home):
    _require_absolute(home)


def root_plist_text(binary, config_path, state_dir, home):
    """Root supervisor argv. The program is the installed binary, not a
    checkout build, and not an XDG path under /var/root."""
    _require_launch_target(binary)
    _require_absolute(config_path)
    _require_absolute(state_dir)
    _require_home(home)
    return _plist(LABEL, [str(binary), "macos", "daemon", "supervise",
                          "--config", str(config_path),
                          "--state-dir", str(state_dir),
                          "--home", str(home)])


def user_plist_text(binary, config_path, home):
    _require_launch_target(binary)
    _require_absolute(config_path)
    _require_home(home)
    return _plist(LABEL, [str(binary), "macos", "daemon", "run-user",
                          "--config", str(config_path),
                          "--home", str(home)])


def _installed_directory_trusted(info):
    """A real root-owned directory that neither group nor other can write."""
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISDIR(info.st_mode):
        return False
    if info.st_uid != 0 or stat.S_IMODE(info.st_mode) & 0o022:
        return False
    return True


def _require_installed_ancestors(binary):
    """Parent through `/` must each be a real root-owned private directory.

    A group-writable ancestor, including ``/Library/Application Support``
    on a stock Mac, can replace the next component. A symlink is refused.
    This walk uses ``lstat`` and does not follow links.
    """
    current = Path(binary).parent
    while True:
        try:
            info = os.lstat(current)
        except OSError as exc:
            raise DaemonError("installed_binary_untrusted") from exc
        if not _installed_directory_trusted(info):
            raise DaemonError("installed_binary_untrusted")
        if current.parent == current:
            return
        current = current.parent


def _lock_new_directory(directory):
    """A directory this install just created. Existing directories are not restamped."""
    try:
        os.chmod(directory, 0o755)
        os.chown(directory, 0, 0)
        info = os.lstat(directory)
    except OSError as exc:
        raise DaemonError("installed_binary_untrusted") from exc
    if not _installed_directory_trusted(info):
        raise DaemonError("installed_binary_untrusted")


def _prepare_installed_parent(parent):
    """Create only the missing tail, after the existing ancestor chain is trusted."""
    parent = Path(parent)
    missing = []
    current = parent
    while True:
        try:
            os.lstat(current)
        except FileNotFoundError:
            if current.parent == current:
                raise DaemonError("installed_binary_untrusted")
            missing.append(current)
            current = current.parent
            continue
        except OSError as exc:
            raise DaemonError("installed_binary_untrusted") from exc
        break
    _require_installed_ancestors(current / "nmd")
    for directory in reversed(missing):
        try:
            directory.mkdir(mode=0o755)
        except OSError as exc:
            raise DaemonError("installed_binary_untrusted") from exc
        _lock_new_directory(directory)


def installed_binary_ready():
    """True when the installed file and every ancestor are root-owned and private."""
    try:
        info = INSTALLED_DAEMON_BINARY.lstat()
    except OSError:
        return False
    if (stat.S_ISLNK(info.st_mode) or not stat.S_ISREG(info.st_mode)
            or info.st_nlink != 1 or info.st_uid != 0
            or stat.S_IMODE(info.st_mode) & 0o022):
        return False
    try:
        _require_installed_ancestors(INSTALLED_DAEMON_BINARY)
    except DaemonError:
        return False
    return True


def _checkout_binary_for_install(home):
    """Select a current artifact without executing it as root."""
    tree = subprocess.run(["/usr/bin/git", "-c", f"safe.directory={home}", "-C", str(home),
                           "rev-parse", "--verify", "HEAD"],
                          capture_output=True, text=True)
    revision = tree.stdout.strip()
    if tree.returncode or not re.fullmatch(r"[0-9a-f]{40}|[0-9a-f]{64}", revision):
        raise DaemonError("installed_binary_checkout_revision_unavailable")
    marker = f"NMD_BUILD_REVISION={revision};".encode("ascii")
    skipped = False
    for relative in _STAGED_FRONT_DOORS:
        candidate = home / relative
        try:
            info = candidate.lstat()
            if not stat.S_ISREG(info.st_mode) or stat.S_IMODE(info.st_mode) & 0o022:
                continue
            if marker in candidate.read_bytes():
                return candidate
            skipped = True
        except OSError:
            continue
    if skipped:
        raise DaemonError("installed_binary_stale")
    return None


def _copy_binary_atomically(source, dest):
    import shutil
    import tempfile
    fd, temporary = tempfile.mkstemp(dir=str(dest.parent), prefix=".nmd.")
    os.close(fd)
    try:
        shutil.copyfile(source, temporary, follow_symlinks=False)
        os.chmod(temporary, 0o755)
        os.chown(temporary, 0, 0)
        os.replace(temporary, dest)
    finally:
        with contextlib.suppress(FileNotFoundError):
            os.unlink(temporary)


def stage_installed_binary(home, source=None):
    """Copy a verified artifact to the trusted installed path. Never exec it."""
    home = Path(home)
    _require_home(home)
    dest = INSTALLED_DAEMON_BINARY
    _prepare_installed_parent(dest.parent)
    if (dest.exists() or dest.is_symlink()) and not installed_binary_ready():
        raise DaemonError("installed_binary_untrusted")
    source = source or _checkout_binary_for_install(home)
    if source is None:
        raise DaemonError("installed_binary_missing")
    try:
        _copy_binary_atomically(source, dest)
    except OSError as exc:
        raise DaemonError("installed_binary_copy_failed") from exc
    if not installed_binary_ready():
        raise DaemonError("installed_binary_untrusted")


def _fingerprint(path):
    import hashlib
    data = Path(path).read_bytes()
    return {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def daemon_receipt(root):
    import manager
    raw = manager.setting(Path(root), "daemonReceipt")
    if not raw:
        return None
    try:
        receipt = json.loads(raw)
    except ValueError:
        raise DaemonError("daemon_invalid_receipt") from None
    if (receipt.get("version") != 1 or set(receipt.get("paths", {})) != DAEMON_PATH_KEYS
            or not isinstance(receipt.get("files"), dict)
            or set(receipt["files"]) != DAEMON_PATH_KEYS):
        raise DaemonError("daemon_invalid_receipt")
    return receipt


def save_daemon_receipt(root, receipt):
    import manager
    manager.setting(Path(root), "daemonReceipt", json.dumps(receipt, sort_keys=True))


def check_daemon_file(path, fingerprint, expected_uid):
    """Refuse foreign or modified artifacts, exactly like the desktop receipt."""
    path = Path(path)
    if not path.exists() and not path.is_symlink():
        return False  # absent is fine (idempotent off)
    import stat as stat_module
    info = path.lstat()
    if path.is_symlink() or not stat_module.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise DaemonError(f"daemon_file_not_owned:{path}")
    if info.st_uid != expected_uid or stat_module.S_IMODE(info.st_mode) & 0o022:
        raise DaemonError(f"daemon_file_not_owned:{path}")
    if fingerprint is not None and _fingerprint(path) != fingerprint:
        raise DaemonError(f"daemon_file_not_owned:{path}")
    return True


@contextlib.contextmanager
def _staged_public_file(path, text):
    import tempfile
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(dir=str(path.parent), prefix="." + path.name + ".")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            handle.write(text)
            handle.flush()
            os.fsync(handle.fileno())
        os.chmod(temporary, 0o644)
        yield temporary
    finally:
        with contextlib.suppress(FileNotFoundError):
            os.unlink(temporary)


def _atomic_public_write(path, text):
    with _staged_public_file(path, text) as temporary:
        os.replace(temporary, path)


def _run_helper(argv):
    """Run one sudo helper and parse its JSON-only stdout."""
    result = subprocess.run(argv, capture_output=True, text=True, timeout=60)
    try:
        reply = json.loads(result.stdout or "{}")
    except ValueError:
        reply = {"error": f"helper_failed:{result.returncode}"}
    if result.returncode != 0 and "error" not in reply:
        reply["error"] = f"helper_failed:{result.returncode}"
    return reply


_RUST_ON_BOOT_UNSUPPORTED = "rust_daemon_on_boot_unsupported"


def install_root_plist(config_path, state_dir, home=None):
    """euid-0 helper: write + bootstrap the root plist, print its fingerprint.

    The plist names the installed binary. A checkout build is copied into
    that path and is not executed. The symlink check happens before the
    copy, so a foreign plist is left alone and nothing is staged.
    """
    if os.geteuid() != 0:
        raise DaemonError("root_required")
    config_path, state_dir = Path(config_path).resolve(), Path(state_dir).resolve()
    if not config_path.is_file():
        raise DaemonError("config_missing")
    if load_daemon_config(config_path)["takeover"]["on_boot"]:
        raise DaemonError(_RUST_ON_BOOT_UNSUPPORTED)
    if home is None:
        home = Path(__file__).resolve().parents[1]
    else:
        home = Path(home).resolve()
    ROOT_PLIST_DIR.mkdir(parents=True, exist_ok=True)
    path = ROOT_PLIST_DIR / f"{LABEL}.plist"
    if path.is_symlink():
        raise DaemonError("daemon_file_not_owned")
    text = root_plist_text(INSTALLED_DAEMON_BINARY, config_path, state_dir, home)
    existed = path.exists()
    if existed:
        check_daemon_file(path, _fingerprint_of_text(text), 0)

    ready = installed_binary_ready()
    source = _checkout_binary_for_install(home)
    replacement = ready and source is not None and (
        _fingerprint(source) != _fingerprint(INSTALLED_DAEMON_BINARY))
    if replacement:
        # Do not replace the executable under a loaded root job. Stop first
        # through the normal rollback-aware operator path.
        job = subprocess.run(["/bin/launchctl", "print", f"system/{LABEL}"],
                             capture_output=True, text=True)
        if job.returncode == 0 or not any(token in (job.stderr or "") for token in
                                          ("Could not find service", "No such process", "not loaded")):
            raise DaemonError("installed_binary_update_requires_stop")
    elif ready and source is None:
        # A managed install that claims a new source HEAD needs a matching
        # build; an existing root-owned file is not evidence of that.
        raise DaemonError("installed_binary_missing")

    if replacement:
        import tempfile
        with tempfile.NamedTemporaryFile(dir=str(INSTALLED_DAEMON_BINARY.parent)) as backup:
            backup.write(INSTALLED_DAEMON_BINARY.read_bytes())
            backup.flush()
            try:
                stage_installed_binary(home, source)
                return _bootstrap_root_plist(path, text, existed)
            except BaseException:
                _copy_binary_atomically(Path(backup.name), INSTALLED_DAEMON_BINARY)
                raise
    if not ready:
        stage_installed_binary(home, source)
    return _bootstrap_root_plist(path, text, existed)


def _bootstrap_root_plist(path, text, existed):
    if not existed:
        _atomic_public_write(path, text)
        with contextlib.suppress(PermissionError, OSError):
            os.chown(path, 0, 0)
    try:
        bootstrap = subprocess.run(["/bin/launchctl", "bootstrap", "system", str(path)],
                                   capture_output=True, text=True)
        if bootstrap.returncode != 0 and "already" not in (bootstrap.stderr or ""):
            raise DaemonError("launchctl_bootstrap_failed")
    except BaseException:
        if not existed:
            with contextlib.suppress(OSError):
                path.unlink()
        raise
    return {"root_plist": str(path), "fingerprint": _fingerprint(path)}


def _fingerprint_of_text(text):
    import hashlib
    return {"size": len(text.encode()), "sha256": hashlib.sha256(text.encode()).hexdigest()}


def uninstall_root_plist():
    if os.geteuid() != 0:
        raise DaemonError("root_required")
    path = ROOT_PLIST_DIR / f"{LABEL}.plist"
    existed = check_daemon_file(path, None, 0)
    stopped = subprocess.run(["/bin/launchctl", "bootout", f"system/{LABEL}"],
                             capture_output=True, text=True)
    if not _launchctl_ok(stopped):
        raise DaemonError("launchctl_stop_failed")
    if existed:
        path.unlink()
    return {"uninstalled": str(path)}


_STOP_FINISHED = frozenset({"rollback_restored", "not_active", "stopped"})
_STOP_ABSENT = frozenset({"daemon_unavailable", "socket_missing"})


def _stop_ipc_timeout():
    """Long enough for the ready loop and the DNS cleanup poll."""
    return (macos_takeover.READY_TIMEOUT_SECONDS
            + macos_takeover.CLEANUP_TIMEOUT_SECONDS + 5)


def stop_result_finished(reply):
    """True when the supervisor has finished and it is safe to bootout."""
    return (isinstance(reply, dict) and "error" not in reply
            and reply.get("result") in _STOP_FINISHED)


def _daemon_stop():
    """Ask the supervisor to finish rollback, then bootout.

    A missing socket means there is no supervisor to wait for, so bootout
    still runs. A timeout or an unfinished rollback must not bootout: the
    supervisor may still be restoring, and killing it would leave the
    network half-changed. Those cases are a failed stop.
    """
    try:
        reply = DaemonIPCClient(SOCKET_PATH, timeout=_stop_ipc_timeout()).stop_takeover()
    except DaemonError as exc:
        if str(exc) not in _STOP_ABSENT:
            return {"error": str(exc)}
    else:
        if not stop_result_finished(reply):
            return {"error": "rollback_incomplete", "rollback": reply}
    return _run_helper(["sudo", "--", sys.executable, str(Path(__file__).resolve()),
                        "stop-root"])


def _daemon_start():
    return _run_helper(["sudo", "--", sys.executable, str(Path(__file__).resolve()),
                        "start-root"])


def _prepare_geodata(action):
    """Download missing geodata before the read-only gate. Never stops or sudos.

    The returned document is ``None`` when this platform does not prepare.
    A failure stays in that document so the caller can refuse the action
    after preflight. Presence-only preflight accepts a nonempty invalid
    file, and that must not become a stop.
    """
    import macos_geodata
    import macos_preflight
    if not macos_preflight.host_is_darwin():
        return None
    if action not in ("start", "restart", "takeover-start"):
        return None
    try:
        return macos_geodata.prepare_for_daemon(action)
    except (OSError, ValueError, TypeError, KeyError, macos_geodata.GeodataError):
        return {"ok": False, "skipped": False, "reason": "geodata_failed"}


def _geodata_block(action, prepared):
    """Exit code when ensure failed, else None. Prints one JSON report."""
    import macos_geodata
    import macos_preflight
    if prepared is None or not macos_geodata.blocks_action(prepared):
        return None
    tier = "takeover" if action == "takeover-start" else "daemon"
    report = macos_geodata.action_refusal(action, prepared, tier=tier)
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return macos_preflight.exit_code(report)


def _mutation_gate(action):
    """Ensure, then read-only preflight, then the ensure result.

    Preflight runs even after a failed download so a missing file still gets
    the existing report. If that report passes and the download did not, the
    ensure failure blocks stop, sudo, and start.
    """
    prepared = _prepare_geodata(action)
    blocked = _preflight_block(action)
    if blocked is not None:
        return blocked
    return _geodata_block(action, prepared)


def _preflight_block(action):
    """Return an exit code when read-only checks block, else None.

    The report is printed before any sudo, stop, or start. Non-macOS callers
    skip the checks so Linux tests keep the existing restart sequence.
    """
    import macos_preflight
    if not macos_preflight.host_is_darwin():
        return None
    if action == "takeover-start":
        report = macos_preflight.for_installed_takeover()
    else:
        report = macos_preflight.for_daemon_lifecycle()
    if not report.get("blocking"):
        return None
    print(json.dumps(dict(report, refused_action=action), ensure_ascii=False, indent=2))
    return macos_preflight.exit_code(report)


_DAEMON_ACTIONS = ("install", "uninstall", "start", "stop", "restart",
                     "status", "takeover-start", "takeover-stop")
_ON_BOOT_COMMAND = "nmd macos daemon on-boot"
_INIT_COMMAND = "nmd macos daemon init"
_INIT_INTERVAL = 20
_INIT_CRITICAL = 3
_ERROR_TOKEN = re.compile(r"[A-Za-z0-9_]{1,64}\Z")
_ROLLBACK_AFTER_MIN = 60
_ROLLBACK_AFTER_MAX = 8 * 3600


def parse_rollback_after(text):
    """Seconds for one explicit test timer. Not a daemon.json field."""
    if not isinstance(text, str) or not text:
        raise DaemonError("invalid_rollback_after")
    if re.fullmatch(r"\d{1,6}", text):
        seconds = int(text)
    else:
        match = re.fullmatch(r"(?:(\d{1,5})h)?(?:(\d{1,5})m)?(?:(\d{1,5})s)?", text)
        if match is None or not any(match.groups()):
            raise DaemonError("invalid_rollback_after")
        seconds = (int(match.group(1) or 0) * 3600
                   + int(match.group(2) or 0) * 60
                   + int(match.group(3) or 0))
    if seconds < _ROLLBACK_AFTER_MIN or seconds > _ROLLBACK_AFTER_MAX:
        raise DaemonError("invalid_rollback_after")
    return seconds


def _parse_takeover_start_argv(argv):
    """None when the duration flag is absent.

    A wrong flag shape is ``invalid_arguments`` (usage, exit 2). A
    well-formed flag with a bad value is ``invalid_rollback_after``.
    """
    if len(argv) == 1:
        return None
    if (len(argv) != 3 or argv[1] != "--rollback-after"
            or not isinstance(argv[2], str) or argv[2].startswith("-")):
        raise DaemonError("invalid_arguments")
    return parse_rollback_after(argv[2])


def _print_json(payload, *, error=False):
    print(json.dumps(payload, ensure_ascii=False, indent=2),
          file=sys.stderr if error else sys.stdout)


def _error_token(exc, fallback):
    text = str(exc).split(":", 1)[0].strip()
    if _ERROR_TOKEN.fullmatch(text):
        return text
    return fallback


def _refuse_root_config(command):
    """Config writes stay out of /var/root. Help is handled by the caller."""
    if os.geteuid() != 0:
        return None
    _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": command,
                 "error": "root_refused"}, error=True)
    return 1


def _daemon_config_path():
    import manager
    return Path(default_daemon_config_path(manager.ROOT))


def cli_on_boot(argv):
    """Read or set takeover.on_boot. The file is the only side effect."""
    refused = _refuse_root_config(_ON_BOOT_COMMAND)
    if refused is not None:
        return refused
    if len(argv) > 1 or (argv and argv[0] not in ("on", "off", "status")):
        sys.stderr.write(HELP)
        return 2
    mode = argv[0] if argv else "status"
    path = _daemon_config_path()
    try:
        info = os.lstat(path)
    except FileNotFoundError:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _ON_BOOT_COMMAND,
                     "error": "daemon_config_missing", "path": str(path)}, error=True)
        return 1
    except OSError:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _ON_BOOT_COMMAND,
                     "error": "config_unreadable", "path": str(path)}, error=True)
        return 1
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISREG(info.st_mode):
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _ON_BOOT_COMMAND,
                     "error": "config_not_regular", "path": str(path)}, error=True)
        return 1
    try:
        config = load_daemon_config(path, expected_uid=os.geteuid())
    except DaemonError as exc:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _ON_BOOT_COMMAND,
                     "error": _error_token(exc, "invalid_config"),
                     "path": str(path)}, error=True)
        return 1
    current = config["takeover"]["on_boot"]
    changed = False
    if mode != "status":
        desired = mode == "on"
        if current is not desired:
            try:
                _prepare_config_replace(path)
                updated = {
                    "schema_version": config["schema_version"],
                    "dashboard": dict(config["dashboard"]),
                    "takeover": dict(config["takeover"], on_boot=desired),
                }
                write_daemon_config(path, updated)
            except DaemonError as exc:
                _print_json({"schema_version": DAEMON_SCHEMA_VERSION,
                             "command": _ON_BOOT_COMMAND,
                             "error": _error_token(exc, "invalid_config"),
                             "path": str(path)}, error=True)
                return 1
            changed = True
            current = desired
    _print_json(_on_boot_report(path, current, changed))
    return 0


def _on_boot_report(path, current, changed):
    return {
        "schema_version": DAEMON_SCHEMA_VERSION,
        "command": _ON_BOOT_COMMAND,
        "on_boot": current,
        "changed": changed,
        "path": str(path),
        "loaded_daemon": False,
        "takeover_started": False,
        "note": ("只读取或写入了 daemon.json 的 takeover.on_boot。"
                 "没有加载 LaunchDaemon，也没有开始接管。"
                 "之后的 nmd macos daemon start 或 nmd apply，"
                 "只有在管理器把这次启动当成新的一次开机时才可能马上接管。"),
    }


def _prepare_config_replace(path):
    """Re-check the leaf immediately before the atomic replace.

    ``os.replace`` swaps the directory entry, but a symlink parent would
    still be followed while the path is resolved. The load above already
    rejected that shape; this repeats the check against a swap.
    """
    path = Path(path)
    _require_trusted_path(path)
    info = os.lstat(path)
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise DaemonError("config_not_regular")
    if stat.S_IMODE(info.st_mode) & 0o022:
        raise DaemonError("config_group_or_world_writable")
    if info.st_uid != os.geteuid():
        raise DaemonError("config_owner_changed")


def _parse_init(argv):
    inputs_path = mihomo = None
    seen = set()
    index = 0
    while index < len(argv):
        flag = argv[index]
        if flag not in ("--inputs", "--mihomo") or flag in seen or index + 1 >= len(argv):
            raise DaemonError("invalid_arguments")
        value = argv[index + 1]
        if not value or value.startswith("-"):
            raise DaemonError("invalid_arguments")
        seen.add(flag)
        index += 2
        if flag == "--inputs":
            inputs_path = value
        else:
            mihomo = value
    if inputs_path is None:
        raise DaemonError("invalid_arguments")
    if mihomo is not None and not Path(mihomo).is_absolute():
        raise DaemonError("invalid_mihomo_path")
    try:
        raw = macos_takeover._load_trusted_json(inputs_path)
        inputs = macos_prepare.validate_inputs(raw)
    except (macos_takeover.TakeoverError, ValueError, OSError) as exc:
        raise DaemonError(_error_token(exc, "invalid_inputs")) from None
    if inputs["server"] == macos_coexist.PLACEHOLDER_SOCKS_HOST:
        raise DaemonError("placeholder_inputs")
    return inputs, mihomo


def cli_daemon_init(argv):
    """Create daemon.json from real inputs. Never installs or starts."""
    refused = _refuse_root_config(_INIT_COMMAND)
    if refused is not None:
        return refused
    try:
        inputs, mihomo = _parse_init(argv)
    except DaemonError as exc:
        if str(exc) == "invalid_arguments":
            sys.stderr.write(HELP)
            return 2
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _INIT_COMMAND,
                     "error": _error_token(exc, "invalid_inputs")}, error=True)
        return 1
    path = _daemon_config_path()
    try:
        os.lstat(path)
    except FileNotFoundError:
        pass
    except OSError as exc:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _INIT_COMMAND,
                     "error": "config_unreadable", "path": str(path)}, error=True)
        return 1
    else:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _INIT_COMMAND,
                     "error": "daemon_config_exists", "path": str(path)}, error=True)
        return 1
    config = {
        "schema_version": DAEMON_SCHEMA_VERSION,
        "dashboard": {"port": DEFAULT_DASHBOARD_PORT},
        "takeover": {
            "inputs": inputs,
            "profile": None,
            "on_boot": False,
            "check_interval_seconds": _INIT_INTERVAL,
            "critical_failures": _INIT_CRITICAL,
            "mihomo_path": mihomo,
            "state_dir": None,
        },
    }
    try:
        _require_trusted_path(path)
        try:
            os.lstat(path)
        except FileNotFoundError:
            pass
        else:
            raise DaemonError("daemon_config_exists")
        write_daemon_config(path, config)
        loaded = load_daemon_config(path, expected_uid=os.geteuid())
    except DaemonError as exc:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _INIT_COMMAND,
                     "error": _error_token(exc, "invalid_config"),
                     "path": str(path)}, error=True)
        return 1
    if loaded["takeover"]["on_boot"] is not False:
        _print_json({"schema_version": DAEMON_SCHEMA_VERSION, "command": _INIT_COMMAND,
                     "error": "invalid_on_boot", "path": str(path)}, error=True)
        return 1
    _print_json({
        "schema_version": DAEMON_SCHEMA_VERSION,
        "command": _INIT_COMMAND,
        "result": "daemon_config_written",
        "path": str(path),
        "on_boot": False,
        "installed": False,
        "loaded_daemon": False,
        "takeover_started": False,
        "note": ("已写入 daemon.json，takeover.on_boot 为 JSON false。"
                 "没有安装或加载 LaunchDaemon，没有开始接管，也没有改网络。"
                 "安装用 nmd macos daemon install；改开机策略用 nmd macos daemon on-boot。"),
    })
    return 0


def cli_daemon(argv):
    """`nmd macos daemon` lifecycle, plus init and on-boot config edits."""
    import manager
    if any(arg in ("-h", "--help") for arg in argv):
        sys.stdout.write(HELP)
        return 0
    if not argv or argv[0] not in (*_DAEMON_ACTIONS, "on-boot", "init"):
        sys.stderr.write(HELP)
        return 2
    if argv[0] == "on-boot":
        return cli_on_boot(argv[1:])
    if argv[0] == "init":
        return cli_daemon_init(argv[1:])
    rollback_after = None
    escalate_argv = None
    if argv[0] == "takeover-start":
        # Parse before preflight, sudo, or reexec. A bad duration must not
        # touch the network or the daemon config.
        try:
            rollback_after = _parse_takeover_start_argv(argv)
        except DaemonError as exc:
            if str(exc) == "invalid_arguments":
                sys.stderr.write(HELP)
                return 2
            _print_json({"error": str(exc)}, error=True)
            return 1
        # sudo replaces this process. The parsed seconds do not survive
        # execv, so the elevated argv has to carry the same validated flag.
        escalate_argv = list(argv)
        argv = ["takeover-start"]
    if len(argv) != 1:
        sys.stderr.write(HELP)
        return 2
    action = argv[0]
    root = manager.ROOT
    if action == "takeover-stop":
        # Same trust as the panel button: any admin-group peer may stop.
        try:
            reply = DaemonIPCClient(SOCKET_PATH, timeout=_stop_ipc_timeout()).stop_takeover()
        except DaemonError as exc:
            reply = {"error": str(exc)}
        print(json.dumps(reply, ensure_ascii=False, indent=2))
        return 0 if stop_result_finished(reply) else 1
    if action == "takeover-start":
        blocked = _mutation_gate("takeover-start")
        if blocked is not None:
            return blocked
        if os.geteuid() != 0:
            try:
                macos_takeover.reexec_root(
                    Path(__file__).resolve(), ["daemon", *escalate_argv])
            except macos_takeover.TakeoverError as exc:
                print(json.dumps({"error": str(exc)}), file=sys.stderr)
                return 2
        reply = DaemonIPCClient(SOCKET_PATH).start_takeover(rollback_after)
        print(json.dumps(reply, ensure_ascii=False, indent=2))
        return 0 if "error" not in reply else 1
    receipt = daemon_receipt(root)
    if action == "status":
        report = {"installed": receipt is not None,
                  "root_plist": (receipt or {}).get("paths", {}).get("root_plist"),
                  "user_plist": (receipt or {}).get("paths", {}).get("user_plist")}
        try:
            report["daemon"] = DaemonIPCClient(SOCKET_PATH, timeout=1.5).status()
        except DaemonError as exc:
            report["daemon"] = {"error": str(exc)}
        print(json.dumps(report, ensure_ascii=False, indent=2))
        return 0
    if action == "install":
        manager.managed(root)
        config_path = default_daemon_config_path(root)
        if not Path(config_path).is_file():
            print(json.dumps({"error": "daemon_config_missing",
                              "hint": str(config_path)}), file=sys.stderr)
            return 1
        config = load_daemon_config(config_path)
        if config["takeover"]["inputs"]["server"] == macos_coexist.PLACEHOLDER_SOCKS_HOST:
            print(json.dumps({"error": "placeholder_inputs"}), file=sys.stderr)
            return 1
        if config["takeover"]["on_boot"]:
            _print_json({"error": _RUST_ON_BOOT_UNSUPPORTED,
                         "hint": "安装时须关闭开机接管。请保留原守护，先按 macOS 常驻接管说明准备迁移和恢复。"},
                        error=True)
            return 1
        state_dir = Path(config["takeover"]["state_dir"]
                         if config["takeover"]["state_dir"] is not None
                         else manager.setting(root, "stateDir"))
        user_plist = USER_PLIST_DIR / f"{LABEL}.plist"
        home = Path(root).resolve()
        user_text = user_plist_text(INSTALLED_DAEMON_BINARY,
                                    Path(config_path).resolve(), home)
        expected = {"size": len(user_text.encode()),
                    "sha256": _fingerprint_of_text(user_text)["sha256"]}
        uid = os.geteuid()
        if receipt is not None:
            check_daemon_file(user_plist, receipt["files"]["user_plist"], uid)
        elif user_plist.exists() or user_plist.is_symlink():
            raise DaemonError("daemon_file_not_owned")
        # Prepare the new LaunchAgent but do not publish it before the
        # privileged install succeeds. Refusals leave the prior agent intact.
        with _staged_public_file(user_plist, user_text) as temporary:
            helper = _run_helper(["sudo", "--", sys.executable, str(Path(__file__).resolve()),
                                  "install-root", "--config", str(Path(config_path).resolve()),
                                  "--state-dir", str(state_dir),
                                  "--home", str(home)])
            if "error" in helper:
                print(json.dumps(helper), file=sys.stderr)
                return 1
            os.replace(temporary, user_plist)
        receipt = {"version": 1, "root": str(root),
                   "paths": {"root_plist": helper["root_plist"], "user_plist": str(user_plist)},
                   "files": {"root_plist": helper["fingerprint"],
                             "user_plist": expected}}
        save_daemon_receipt(root, receipt)
        manager.setting(root, "daemonInstalled", "true")
        print(json.dumps({"result": "daemon_installed",
                          "root_plist": helper["root_plist"],
                          "user_plist": str(user_plist),
                          "note": "root 已 bootstrap；user agent 下次登录生效"}, ensure_ascii=False))
        return 0
    if action == "uninstall":
        if receipt is None:
            print(json.dumps({"result": "not_installed"}))
            return 0
        uid = os.geteuid()
        for key, path in receipt["paths"].items():
            expected_uid = 0 if key == "root_plist" else uid
            check_daemon_file(path, receipt["files"][key], expected_uid)
        try:
            stopped = DaemonIPCClient(SOCKET_PATH, timeout=_stop_ipc_timeout()).stop_takeover()
        except DaemonError as exc:
            if str(exc) not in _STOP_ABSENT:
                print(json.dumps({"error": str(exc)}), file=sys.stderr)
                return 1
        else:
            if not stop_result_finished(stopped):
                print(json.dumps({"error": "rollback_incomplete", "rollback": stopped}),
                      file=sys.stderr)
                return 1
        helper = _run_helper(["sudo", "--", sys.executable, str(Path(__file__).resolve()),
                              "uninstall-root"])
        if "error" in helper:
            print(json.dumps(helper), file=sys.stderr)
            return 1
        _bootout_user_agent()
        user_plist = Path(receipt["paths"]["user_plist"])
        if user_plist.exists() or user_plist.is_symlink():
            user_plist.unlink()
        manager.setting(root, "daemonReceipt", "")
        manager.setting(root, "daemonInstalled", "false")
        print(json.dumps({"result": "daemon_uninstalled"}))
        return 0
    if action == "start":
        blocked = _mutation_gate("start")
        if blocked is not None:
            return blocked
        helper = _daemon_start()
        print(json.dumps(helper, ensure_ascii=False))
        return 0 if "error" not in helper else 1
    if action == "stop":
        helper = _daemon_stop()
        print(json.dumps(helper, ensure_ascii=False))
        return 0 if "error" not in helper else 1
    if action == "restart":
        # Geodata ensure, then the read-only checks, both before stop. A
        # failed download blocks even when a leftover file is nonempty,
        # because that file can still be the wrong format. stop then start
        # only runs after both gates pass.
        blocked = _mutation_gate("restart")
        if blocked is not None:
            return blocked
        stop = _daemon_stop()
        if "error" in stop:
            print(json.dumps({"result": "restart", "stop": stop}, ensure_ascii=False))
            return 1
        start = _daemon_start()
        print(json.dumps({"result": "restart", "stop": stop, "start": start},
                         ensure_ascii=False))
        return 0 if "error" not in start else 1
    return 2


def _launchctl_ok(result):
    if result.returncode == 0:
        return True
    text = result.stderr or ""
    return any(token in text for token in ("already", "not loaded", "No such", "not found"))


def _root_control(action):
    """euid-0 helpers for start/stop without rewriting the plist.

    ``stop`` bootouts the job, so ``start`` cannot assume kickstart still has
    a loaded service. ``nmd macos daemon restart`` is stop then start: start
    bootstraps the installed plist when kickstart says it is not loaded.
    """
    if os.geteuid() != 0:
        raise DaemonError("root_required")
    if action == "stop":
        result = subprocess.run(["/bin/launchctl", "bootout", f"system/{LABEL}"],
                                capture_output=True, text=True)
        if not _launchctl_ok(result):
            raise DaemonError("launchctl_stop_failed")
        return {"result": "stop"}
    if action != "start":
        raise DaemonError("invalid_command")
    kick = subprocess.run(["/bin/launchctl", "kickstart", "-k", f"system/{LABEL}"],
                          capture_output=True, text=True)
    if kick.returncode == 0:
        return {"result": "start"}
    plist = ROOT_PLIST_DIR / f"{LABEL}.plist"
    if not plist.is_file() or plist.is_symlink():
        raise DaemonError("launchctl_start_failed")
    boot = subprocess.run(["/bin/launchctl", "bootstrap", "system", str(plist)],
                          capture_output=True, text=True)
    if not _launchctl_ok(boot):
        raise DaemonError("launchctl_start_failed")
    again = subprocess.run(["/bin/launchctl", "kickstart", "-k", f"system/{LABEL}"],
                           capture_output=True, text=True)
    if again.returncode != 0:
        raise DaemonError("launchctl_start_failed")
    return {"result": "start"}


def _bootout_user_agent():
    """Best-effort unload of the user LaunchAgent. Missing launchctl is fine."""
    try:
        subprocess.run(["/bin/launchctl", "bootout", f"gui/{os.getuid()}/{LABEL}"],
                       capture_output=True, text=True, timeout=15)
    except (OSError, subprocess.SubprocessError):
        return


def cli_root_helper(argv):
    """Dispatch install-root/uninstall-root/start-root/stop-root (euid 0)."""
    if not argv or argv[0] not in ("install-root", "uninstall-root", "start-root", "stop-root"):
        print(json.dumps({"error": "invalid_command"}))
        return 1
    try:
        if argv[0] == "install-root":
            config_path = state_dir = home = None
            rest = argv[1:]
            index = 0
            while index < len(rest):
                if rest[index] == "--config" and index + 1 < len(rest):
                    config_path = rest[index + 1]
                elif rest[index] == "--state-dir" and index + 1 < len(rest):
                    state_dir = rest[index + 1]
                elif rest[index] == "--home" and index + 1 < len(rest):
                    home = rest[index + 1]
                index += 2
            if config_path is None or state_dir is None:
                raise DaemonError("invalid_arguments")
            reply = install_root_plist(config_path, state_dir, home)
        elif argv[0] == "uninstall-root":
            reply = uninstall_root_plist()
        else:
            reply = _root_control(argv[0].replace("-root", ""))
    except DaemonError as exc:
        print(json.dumps({"error": str(exc)}))
        return 1
    print(json.dumps(reply, ensure_ascii=False))
    return 0


# --- CLI ----------------------------------------------------------------------


def _collector_can_lock(path):
    """True when this uid may create or lock a private collector directory."""
    if not path.exists():
        return True
    try:
        info = path.lstat()
    except OSError:
        return False
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISDIR(info.st_mode):
        return False
    if info.st_uid != os.getuid() or stat.S_IMODE(info.st_mode) & 0o077:
        return False
    return True


def collector_state_dir(preferred):
    """Directory the user collector can write without moving takeover state.

    The default takeover directory may already be root 0700. The collector
    refuses that leaf. Samples then go to the sibling ``<name>-user``. The
    root supervisor keeps the original directory and its session files.
    """
    preferred = Path(preferred)
    if _collector_can_lock(preferred):
        return preferred
    sibling = preferred.parent / (preferred.name + "-user")
    if (preferred.exists() and sibling.exists()
            and not _collector_can_lock(sibling)):
        raise DaemonError("collector_state_unusable")
    return sibling


def run_user_daemon(config, *, monitor_config_path=None, daemon_config_path=None):
    """Serve the dashboard in the main thread; supervise the collector beside it."""
    import nmd_monitor
    import observability
    takeover = config["takeover"]
    state_dir = collector_state_dir(
        Path(takeover["state_dir"] if takeover["state_dir"] is not None
             else macos_prepare.default_state_dir()))
    monitor_config = monitor_config_path or nmd_monitor.default_config_path()
    bridge = DaemonClientBridge(SOCKET_PATH)
    stopped = threading.Event()
    collector = UserDaemon(monitor_config_path=monitor_config, state_dir=state_dir,
                           stop_event=stopped)
    worker = threading.Thread(target=collector.run, daemon=True)
    worker.start()
    try:
        return observability.serve_dashboard(
            config["dashboard"]["port"], state_dir,
            config_path=monitor_config, daemon_client=bridge,
            daemon_config_path=daemon_config_path,
            collector_note="collector supervised by daemon")
    finally:
        stopped.set()
        worker.join(timeout=12)


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if any(arg in ("-h", "--help") for arg in argv) or argv == ["help"]:
        sys.stdout.write(HELP)
        return 0
    if not argv:
        sys.stderr.write(HELP)
        return 2
    if argv[0] in ("install-root", "uninstall-root", "start-root", "stop-root"):
        return cli_root_helper(argv)
    if argv[0] == "daemon":
        return cli_daemon(argv[1:])
    if argv[0] == "supervise":
        config_path, state_dir = _supervise_args(argv[1:])
        if config_path is None or state_dir is None:
            sys.stderr.write(HELP)
            return 2
        if os.geteuid() != 0:
            try:
                macos_takeover.reexec_root(Path(__file__).resolve(), argv)
            except macos_takeover.TakeoverError as exc:
                print(json.dumps({"error": str(exc)}), file=sys.stderr)
                return 2
        config = load_daemon_config(config_path)
        check_private_config(config_path)
        state_dir = Path(state_dir if config["takeover"]["state_dir"] is None
                         else config["takeover"]["state_dir"])
        # launchd does not set SUDO_USER, and sudo's HOME is /var/root.
        # The account that owns the config is the one whose geodata we copy.
        try:
            owner_uid = os.lstat(config_path).st_uid
        except OSError as exc:
            raise DaemonError("config_unreadable") from exc
        stopped = threading.Event()
        _install_signal_stop(stopped)
        RootSupervisor(config, state_dir,
                       geodata_dir=macos_takeover.geodata_dir_for_uid(owner_uid),
                       config_path=config_path).run(stopped)
        return 0
    if argv[0] == "run-user":
        config_path = None
        rest = argv[1:]
        if len(rest) == 2 and rest[0] == "--config":
            config_path = rest[1]
        elif rest:
            sys.stderr.write(HELP)
            return 2
        path = Path(config_path if config_path is not None else default_daemon_config_path())
        config = load_daemon_config(path)
        run_user_daemon(config, daemon_config_path=path)
        return 0
    sys.stderr.write(HELP)
    return 2


def _install_signal_stop(stopped):
    import signal
    for sig in (signal.SIGINT, signal.SIGTERM):
        with contextlib.suppress(ValueError):
            signal.signal(sig, lambda *_: stopped.set())


def _supervise_args(rest):
    config_path = state_dir = None
    index = 0
    while index < len(rest):
        if rest[index] == "--config" and index + 1 < len(rest):
            config_path = rest[index + 1]
            index += 2
        elif rest[index] == "--state-dir" and index + 1 < len(rest):
            state_dir = rest[index + 1]
            index += 2
        else:
            return None, None
    return config_path, state_dir


if __name__ == "__main__":
    raise SystemExit(main())
