"""Phase 1 shell front door. The Rust binary's own tests live in apps/nmd."""
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
NMD = ROOT / "nmd"


def _run(args, **kwargs):
    return subprocess.run(args, capture_output=True, text=True, timeout=10, **kwargs)


def _bash(script, *args):
    return _run(["bash", "-c", script, "bash", *args])


class ShimPolicyTests(unittest.TestCase):
    def setUp(self):
        if os.name == "nt" or (not Path("/bin/bash").is_file() and _which("bash") is None):
            self.skipTest("phase 1 shim tests run under bash")

    def assert_non_root(self):
        if hasattr(os, "geteuid") and os.geteuid() == 0:
            self.skipTest("checkout binaries are unprivileged")

    def choose(self, root, uid):
        result = _bash(
            'source "$1"; nmd_choose_front_door "$2" "$3"',
            str(NMD), str(root), str(uid))
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def test_sourcing_does_not_dispatch(self):
        with tempfile.TemporaryDirectory() as tmp:
            fake = Path(tmp) / "python3"
            _write(fake, "#!/bin/sh\necho dispatched > \"$NMD_TEST_CAPTURE\"\nexit 9\n")
            capture = Path(tmp) / "capture"
            env = os.environ.copy()
            env["PATH"] = tmp + os.pathsep + env.get("PATH", "")
            env["NMD_TEST_CAPTURE"] = str(capture)
            result = _run(
                ["bash", "-c", 'source "$1"; printf "%s" ok', "bash", str(NMD)],
                env=env)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout, "ok")
            self.assertFalse(capture.exists())

    def may_exec(self, root, uid, choice):
        result = _bash(
            'source "$1"; if nmd_may_exec_checkout_binary "$2" "$3" "$4"; then printf yes; else printf no; fi',
            str(NMD), str(root), str(uid), str(choice))
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_root_never_execs_a_checkout_or_unsafe_binary(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = _executable(root / "apps/nmd/target/release/nmd")
            self.assertEqual(self.may_exec(root, "0", binary), "no")
            self.assertEqual(self.may_exec(root, "", binary), "no")
            self.assertEqual(self.may_exec(root, "1000", binary), "yes")
            outside = _executable(root / "nmd-bin" / "nmd")
            self.assertEqual(self.may_exec(root, "1000", outside), "no")
            link = root / "apps/nmd/target/debug/nmd"
            link.parent.mkdir(parents=True, exist_ok=True)
            link.symlink_to(binary)
            self.assertEqual(self.may_exec(root, "1000", link), "no")
            binary.chmod(0o775)
            self.assertEqual(self.may_exec(root, "1000", binary), "no")
            binary.chmod(0o707)
            self.assertEqual(self.may_exec(root, "1000", binary), "no")
            binary.chmod(0o755)
            self.assertEqual(self.may_exec(root, "1000", binary), "yes")

    def test_root_and_unknown_uid_cannot_choose_a_binary(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = _executable(root / "apps/nmd/target/release/nmd")
            self.assertEqual(self.choose(root, "0"), "")
            self.assertEqual(self.choose(root, ""), "")
            self.assertEqual(self.choose(root, "1000"), str(binary))

    def test_release_beats_debug_and_unsafe_files_are_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            release = root / "apps/nmd/target/release/nmd"
            debug = root / "apps/nmd/target/debug/nmd"
            _executable(debug)
            _executable(release)
            self.assertEqual(self.choose(root, "1000"), str(release))

            release.chmod(0o775)
            self.assertEqual(self.choose(root, "1000"), str(debug))

            debug.chmod(0o707)
            self.assertEqual(self.choose(root, "1000"), "")

            debug.chmod(0o755)
            release.unlink()
            link = release
            link.symlink_to(debug)
            self.assertEqual(self.choose(root, "1000"), str(debug))

            link.unlink()
            _executable(release, mode=0o644)
            self.assertEqual(self.choose(root, "1000"), str(debug))

    def test_windows_binary_name_is_after_the_unsuffixed_release(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            exe = _executable(root / "apps/nmd/target/release/nmd.exe")
            self.assertEqual(self.choose(root, "1000"), str(exe))
            unsuffixed = _executable(root / "apps/nmd/target/release/nmd")
            self.assertEqual(self.choose(root, "1000"), str(unsuffixed))

    def test_symlink_cycle_stops(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a").symlink_to("b")
            (root / "b").symlink_to("a")
            result = _bash('source "$1"; nmd_resolve_dir "$2"', str(NMD), str(root / "a"))
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stdout, "")

    def test_invoked_symlink_uses_the_real_checkout(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            real = base / "real"
            linkdir = base / "link"
            real.mkdir()
            linkdir.mkdir()
            script = NMD.read_text(encoding="utf-8")
            real_entry = real / "nmd"
            real_entry.write_text(script, encoding="utf-8")
            real_entry.chmod(0o755)
            capture = base / "which"
            pwd_path = base / "pwd"
            binary = real / "apps/nmd/target/debug/nmd"
            marker = _init_revision(real)
            _write(binary, f"#!/bin/sh\n# {marker}\necho real > \"$NMD_TEST_CAPTURE\"\npwd > \"$NMD_TEST_PWD\"\nexit 3\n")
            decoy = linkdir / "apps/nmd/target/debug/nmd"
            _write(decoy, "#!/bin/sh\necho decoy > \"$NMD_TEST_CAPTURE\"\nexit 4\n")
            invoked = linkdir / "nmd"
            invoked.symlink_to("../real/nmd")
            env = os.environ.copy()
            env["NMD_TEST_CAPTURE"] = str(capture)
            env["NMD_TEST_PWD"] = str(pwd_path)
            result = _run([str(invoked), "monitor", "status"], env=env, cwd=base)
            self.assertEqual(result.returncode, 3, result.stderr)
            self.assertEqual(capture.read_text(encoding="utf-8").strip(), "real")
            # macOS getcwd resolves /var to /private/var. Compare the same way.
            observed = Path(pwd_path.read_text(encoding="utf-8").strip()).resolve()
            self.assertEqual(observed, base.resolve())

    def test_unsafe_binary_never_launches_normal_commands_and_recovery_keeps_argv(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            script = base / "nmd"
            script.write_text(NMD.read_text(encoding="utf-8"), encoding="utf-8")
            script.chmod(0o755)
            binary = _executable(base / "apps/nmd/target/release/nmd", mode=0o777)
            capture = base / "argv"
            python = base / "bin/python3"
            _write(python, "#!/bin/sh\nprintf '%s\\036' \"$@\" > \"$NMD_TEST_CAPTURE\"\nexit 9\n")
            env = os.environ.copy()
            env["PATH"] = str(python.parent) + os.pathsep + "/usr/bin" + os.pathsep + "/bin"
            env["NMD_TEST_CAPTURE"] = str(capture)
            result = _run([str(script), "status"], env=env, cwd=base)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertFalse(capture.exists())
            self.assertIn("scripts/build-nmd.sh", result.stderr)
            self.assertEqual(stat.S_IMODE(binary.stat().st_mode), 0o777)
            args = ["macos", "rollback-watch", "--state-dir", "space and $literal"]
            result = _run([str(script), *args], env=env, cwd=base)
            if sys.platform == "darwin":
                self.assertEqual(result.returncode, 9, result.stderr)
                parts = _fields(capture)
                self.assertEqual(parts[0], "-c")
                self.assertIn("os.execv(sys.executable", parts[1])
                self.assertIn('scripts", "manager.py"', parts[1])
                self.assertEqual(Path(parts[2]).resolve(), script.resolve())
                self.assertEqual(parts[3:], args)
            else:
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertFalse(capture.exists())

    def test_python_only_checkout_is_rejected_without_interpreter(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            entry = _write(root / "nmd", NMD.read_text(encoding="utf-8"))
            installer = _write(root / "install.sh", (ROOT / "install.sh").read_text(encoding="utf-8"))
            _write(root / "scripts/manager.py", "# legacy fixture\n")
            capture = root / "called"
            _write(root / "bin/python3", '#!/bin/sh\ntouch "$NMD_TEST_CAPTURE"\nexit 99\n')
            env = dict(os.environ, PATH=f"{root}/bin:/usr/bin:/bin",
                       NMD_TEST_CAPTURE=str(capture))
            for command in ([str(entry), "version"], [str(installer), "--manager-only"]):
                result = _run(command, env=env, cwd=root)
                self.assertNotEqual(result.returncode, 0, result.stderr)
                self.assertIn("Rust", result.stderr)
                self.assertFalse(capture.exists())

    @unittest.skipUnless(sys.platform == "darwin", "macOS recovery entry")
    def test_independent_rollback_ignores_checkout_and_forwards_only_to_installed_binary(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            entry = _write(base / "nmd", NMD.read_text(encoding="utf-8"))
            trap = base / "unexpected"
            for name in ("python", "python3", "git", "sudo"):
                _write(base / "bin" / name, '#!/bin/sh\necho "$0" >> "$TRAP"\nexit 99\n')
            env = dict(os.environ, PATH=f"{base}/bin:/usr/bin:/bin", TRAP=str(trap),
                       XDG_STATE_HOME=str(base / "状态 folder"))
            binary = base / "apps/nmd/target/release/nmd"
            state = base / "状态 $literal"
            script = """
source "$1"; shift
nmd_trusted_macos_recovery() { return 0; }
exec() { printf '%s\\036' "$@"; return 19; }
nmd_main macos rollback "$@"
"""
            for mode in ("missing", "stale", "linked"):
                if mode == "stale":
                    _write(binary, '#!/bin/sh\necho checkout >> "$TRAP"\nexit 99\n')
                elif mode == "linked":
                    binary.unlink()
                    binary.symlink_to(base / "bin/git")
                result = _run(["/bin/bash", "-c", script, "bash", str(entry),
                               "--state-dir", str(state)], env=env)
                self.assertEqual(result.returncode, 19, (mode, result.stderr))
                self.assertEqual(result.stdout.split("\x1e")[:-1],
                                 ["/usr/bin/sudo", "--", "/Library/Application Support/nmd/nmd",
                                  "macos", "rollback", "--state-dir", str(state)])
            result = _run(["/bin/bash", "-c", script, "bash", str(entry)], env=env)
            self.assertEqual(result.returncode, 19, result.stderr)
            self.assertTrue(result.stdout.endswith(env["XDG_STATE_HOME"] + "/nmd-monitor\x1e"))
            rejected = script.replace("return 0", "return 1")
            result = _run(["/bin/bash", "-c", rejected, "bash", str(entry)], env=env)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn("installed_binary_untrusted", result.stderr)
            self.assertEqual(result.stdout, "")
            result = _run([str(entry), "macos", "rollback", "--state-dir", "relative"], env=env)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn("--state-dir", result.stderr)
            self.assertFalse(trap.exists())

    def test_path_id_cannot_hide_a_non_root_caller(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            script = base / "nmd"
            script.write_text(NMD.read_text(encoding="utf-8"), encoding="utf-8")
            script.chmod(0o755)
            capture = base / "which"
            marker = _init_revision(base)
            _write(
                base / "apps/nmd/target/debug/nmd",
                f"#!/bin/sh\n# {marker}\necho front-door > \"$NMD_TEST_CAPTURE\"\nexit 3\n")
            fake_id = base / "bin/id"
            _write(fake_id, "#!/bin/sh\necho 0\n")
            env = os.environ.copy()
            env["PATH"] = str(fake_id.parent) + os.pathsep + "/usr/bin" + os.pathsep + "/bin"
            env["NMD_TEST_CAPTURE"] = str(capture)
            result = _run([str(script), "status"], env=env)
            self.assertEqual(result.returncode, 3, result.stderr)
            self.assertEqual(capture.read_text(encoding="utf-8").strip(), "front-door")

    def test_stale_release_cannot_mask_current_debug(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            entry = _write(root / "nmd", NMD.read_text(encoding="utf-8"))
            marker = _init_revision(root)
            release = root / "apps/nmd/target/release/nmd"
            debug = root / "apps/nmd/target/debug/nmd"
            _write(release, "#!/bin/sh\nprintf stale\nexit 42\n")
            _write(debug, f"#!/bin/sh\n# {marker}\nprintf current\n")
            result = _run([str(entry), "machine", "capabilities"])
            self.assertEqual((result.returncode, result.stdout), (0, "current"))
            debug.unlink()
            shim = _write(root / "bin/python3", "#!/bin/sh\nexit 47\n")
            env = dict(os.environ, PATH=str(shim.parent) + os.pathsep + os.environ["PATH"])
            result = _run([str(entry), "machine", "capabilities"], env=env)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("重新构建 Rust", result.stderr)

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux checkout build")
    def test_rebuild_replaces_shared_binary_and_keeps_stricter_umask(self):
        self.assert_non_root()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            entry = _write(root / "nmd", NMD.read_text())
            build = _write(root / "scripts/build-nmd.sh", (ROOT / "scripts/build-nmd.sh").read_text())
            marker = _init_revision(root)
            binary = _write(root / "apps/nmd/target/release/nmd", "old", 0o775)
            original = root / "old-inode"
            os.link(binary, original)
            # Simulate the linker's creation mode, including the inherited umask.
            cargo = _write(root / "bin/cargo", """#!/bin/bash
set -eu
while [[ $1 != --target-dir ]]; do shift; done
mkdir -p "$2/release"
cp "$CANDIDATE" "$2/release/nmd"
""")
            candidate = _write(root / "candidate", f"#!/bin/sh\n# {marker}\necho rebuilt\n", 0o777)
            env = dict(os.environ, PATH=str(cargo.parent) + os.pathsep + os.environ["PATH"],
                       CANDIDATE=str(candidate))
            for mask, expected in [(0o002, 0o755), (0o077, 0o700)]:
                result = _run([str(build)], cwd=root, env=env, umask=mask)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(stat.S_IMODE(binary.stat().st_mode), expected)
                self.assertEqual(_run([str(entry), "version", "--build"]).stdout, "rebuilt\n")
            self.assertEqual(original.read_text(), "old")
            self.assertEqual(stat.S_IMODE(original.stat().st_mode), 0o775)
            candidate.write_text("#!/bin/sh\necho stale\n")
            result = _run([str(build)], cwd=root, env=env)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(_run([str(entry), "version", "--build"]).stdout, "rebuilt\n")

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux system install")
    def test_system_revision_is_scoped_to_the_trusted_install(self):
        # Substitute only the root-owned directories. Git still checks ownership,
        # parses the scoped exception and resolves the actual repository HEAD.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            marker = _init_revision(root)
            script = r'''
                source "$1"
                fixture=$2 unsafe=$3
                export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
                stat() {
                    case "${!#}" in
                        "$unsafe") echo '0 775 directory' ;;
                        *) echo '0 755 directory' ;;
                    esac
                }
                git() {
                    local args=() arg
                    for arg in "$@"; do args+=("${arg//\/opt\/nmd/$fixture}"); done
                    GIT_TEST_ASSUME_DIFFERENT_OWNER=1 command git "${args[@]}"
                }
                nmd_checkout_revision "$4"
            '''
            result = _bash(script, str(NMD), str(root), "", "/opt/nmd")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(f"NMD_BUILD_REVISION={result.stdout.strip()};", marker)
            for unsafe, path in [("/opt/nmd/.git", "/opt/nmd"), ("", str(root))]:
                with self.subTest(unsafe=unsafe, path=path):
                    result = _bash(script, str(NMD), str(root), unsafe, path)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertFalse(result.stdout)

    def test_built_front_door_answers_capabilities_without_python(self):
        if hasattr(os, "geteuid") and os.geteuid() == 0:
            self.skipTest("checkout binaries are unprivileged")
        binary = ROOT / "apps/nmd/target/debug/nmd"
        release = ROOT / "apps/nmd/target/release/nmd"
        if not binary.is_file() or binary.is_symlink():
            self.skipTest("debug front door is not built")
        if binary.stat().st_mode & 0o022:
            self.fail("built front door is writable by group or others")
        if release.exists() and (release.is_symlink() or release.stat().st_mode & 0o022):
            self.fail("release front door is present but not an acceptable binary")
        with tempfile.TemporaryDirectory() as tmp:
            capture = Path(tmp) / "called"
            python = Path(tmp) / "python3"
            _write(python, "#!/bin/sh\necho called > \"$NMD_TEST_CAPTURE\"\nexit 42\n")
            env = os.environ.copy()
            env["PATH"] = tmp + os.pathsep + "/usr/bin" + os.pathsep + "/bin"
            env["NMD_TEST_CAPTURE"] = str(capture)
            result = _run([str(NMD), "machine", "capabilities"], env=env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, "")
        self.assertFalse(capture.exists())
        code = (
            "import json,sys; sys.path.insert(0, sys.argv[1]); import nmd_platform; "
            "print(json.dumps(nmd_platform.capabilities(), ensure_ascii=False, indent=2, allow_nan=False))"
        )
        expected = _run([sys.executable, "-c", code, str(ROOT / "scripts")])
        self.assertEqual(expected.returncode, 0, expected.stderr)
        self.assertEqual(result.stdout, expected.stdout)

    def test_built_front_door_answers_readonly_commands_without_python(self):
        if hasattr(os, "geteuid") and os.geteuid() == 0:
            self.skipTest("checkout binaries are unprivileged")
        binary = ROOT / "apps/nmd/target/debug/nmd"
        release = ROOT / "apps/nmd/target/release/nmd"
        if not binary.is_file() or binary.is_symlink():
            self.skipTest("debug front door is not built")
        if binary.stat().st_mode & 0o022:
            self.fail("built front door is writable by group or others")
        if release.exists() and (release.is_symlink() or release.stat().st_mode & 0o022):
            self.fail("release front door is present but not an acceptable binary")
        with tempfile.TemporaryDirectory() as tmp:
            capture = Path(tmp) / "called"
            python = Path(tmp) / "python3"
            _write(python, "#!/bin/sh\necho called > \"$NMD_TEST_CAPTURE\"\nexit 42\n")
            env = os.environ.copy()
            env["PATH"] = tmp + os.pathsep + "/usr/bin" + os.pathsep + "/bin"
            env["NMD_TEST_CAPTURE"] = str(capture)
            env["XDG_STATE_HOME"] = tmp
            native = [
                (["version"], 1 if sys.platform.startswith("linux") else 0),
                (["monitor", "status", "--dry-run"], 0),
                (["monitor", "config-check", "--config", str(ROOT / "examples/monitor-local.json")], 0),
                (["machine", "status"], 0),
            ]
            for args, code in native:
                capture.unlink(missing_ok=True)
                result = _run([str(NMD), *args], env=env)
                self.assertEqual(result.returncode, code, result.stderr)
                self.assertFalse(capture.exists(), args)
            result = _run([str(NMD), "version", "nope"], env=env)
            if sys.platform in ("linux","darwin"):
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertFalse(capture.exists())
            else:
                self.assertEqual(result.returncode, 42, result.stderr)
                self.assertEqual(capture.read_text(encoding="utf-8").strip(), "called")
            real = _run([sys.executable, str(ROOT / "scripts/manager.py"), "version", "nope"])
            delegated = _run([str(NMD), "version", "nope"])
            self.assertEqual(delegated.returncode, real.returncode)
            self.assertEqual(delegated.stdout, real.stdout)
            self.assertEqual(delegated.stderr, real.stderr)

    def test_linux_lifecycle_front_door_matches_python_without_calling_it(self):
        if not sys.platform.startswith("linux"):
            self.skipTest("phase 4 lifecycle is native on Linux only")
        self.assert_non_root()
        binary = ROOT / "apps/nmd/target/debug/nmd"
        release = ROOT / "apps/nmd/target/release/nmd"
        if not binary.is_file() or binary.is_symlink():
            self.skipTest("debug front door is not built")
        if binary.stat().st_mode & 0o022:
            self.fail("built front door is writable by group or others")
        if release.exists() and (release.is_symlink() or release.stat().st_mode & 0o022):
            self.fail("release front door is present but not an acceptable binary")
        home = _run(["git", "-C", str(ROOT), "config", "--get", "nmd.home"])
        if home.returncode == 0 and Path(home.stdout.strip()).resolve() == ROOT.resolve():
            self.skipTest("checkout is a managed install")
        commands = [
            ["apply"],
            ["refresh"],
            ["update"],
            ["update", "--check"],
            ["install"],
            ["monitor", "install"],
            ["bootstrap", "--system"],
        ]
        with tempfile.TemporaryDirectory() as tmp:
            capture = Path(tmp) / "called"
            python = Path(tmp) / "python3"
            _write(python, "#!/bin/sh\necho called > \"$NMD_TEST_CAPTURE\"\nexit 42\n")
            env = os.environ.copy()
            env["PATH"] = tmp + os.pathsep + "/usr/bin" + os.pathsep + "/bin"
            env["NMD_TEST_CAPTURE"] = str(capture)
            for args in commands:
                capture.unlink(missing_ok=True)
                native = _run([str(NMD), *args], env=env)
                self.assertFalse(capture.exists(), args)
                real = _run([sys.executable, str(ROOT / "scripts/manager.py"), *args])
                self.assertEqual(native.returncode, real.returncode, (args, native.stderr, real.stderr))
                self.assertEqual(native.stdout, real.stdout, args)
                self.assertEqual(native.stderr, real.stderr, args)


def _init_revision(root):
    for argv in (["init", "-q"], ["-c", "user.email=fixture@example.invalid",
                                  "-c", "user.name=fixture", "-c", "commit.gpgsign=false",
                                  "commit", "--allow-empty", "-qm", "fixture"]):
        result = _run(["git", "-C", str(root), *argv])
        if result.returncode:
            raise AssertionError(result.stderr)
    head = _run(["git", "-C", str(root), "rev-parse", "HEAD"]).stdout.strip()
    return f"NMD_BUILD_REVISION={head};"


def _which(name):
    for directory in os.environ.get("PATH", "").split(os.pathsep):
        candidate = Path(directory) / name
        if candidate.is_file() and os.access(candidate, os.X_OK):
            return candidate
    return None


def _write(path, text, mode=0o755):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    path.chmod(mode)
    return path


def _executable(path, mode=0o755):
    return _write(path, "#!/bin/sh\nexit 0\n", mode)


def _fields(path):
    text = path.read_text(encoding="utf-8")
    parts = text.split("\x1e")
    if parts and parts[-1] == "":
        parts.pop()
    return parts


class ShimSyntaxTests(unittest.TestCase):
    def test_wrapper_still_parses_as_bash(self):
        result = _run(["bash", "-n", str(NMD)])
        self.assertEqual(result.returncode, 0, result.stderr)
        text = NMD.read_text(encoding="utf-8")
        self.assertIn("/usr/bin/id -u", text)
        self.assertGreaterEqual(text.count("/usr/bin/id -u"), 2)
        self.assertIn("nmd_may_exec_checkout_binary", text)
        self.assertLess(text.index("nmd_may_exec_checkout_binary \"$root\""), text.index('exec "$choice"'))
        self.assertLess(text.index('exec "$choice"'), text.index("exec python3"))
        self.assertIn("os.execv(sys.executable", text)
        for relative in (
            "apps/nmd/target/release/nmd",
            "apps/nmd/target/release/nmd.exe",
            "apps/nmd/target/debug/nmd",
            "apps/nmd/target/debug/nmd.exe",
        ):
            self.assertIn(relative, text)
            self.assertIn(relative, (ROOT / "scripts/install_scope.py").read_text(encoding="utf-8"))
            self.assertIn(relative, (ROOT / "apps/nmd/src/scope_install.rs").read_text(encoding="utf-8"))
        mode = NMD.stat().st_mode
        self.assertTrue(mode & stat.S_IXUSR)


if __name__ == "__main__":
    unittest.main()
