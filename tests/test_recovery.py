"""Isolated shell fault injection: temporary paths, mocked system/network tools only."""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def _bash(text, timeout=15, *, terminal=False):
    """Run bash -c without host startup files. Invalid UTF-8 becomes visible escapes."""
    env = os.environ.copy()
    for key in ('BASH_ENV', 'ENV', 'SHELLOPTS', 'BASHOPTS', 'POSIXLY_CORRECT', 'MIHOMO'):
        env.pop(key, None)
    env['PYTHONIOENCODING'] = 'utf-8'
    env['PYTHONUTF8'] = '1'
    if terminal:
        master, slave = os.openpty()
    try:
        completed = subprocess.run(['bash', '-c', text], stdout=subprocess.PIPE,
                                   stderr=slave if terminal else subprocess.PIPE,
                                   env=env, timeout=timeout)
        stderr = completed.stderr
        if terminal:
            # The mocked commands emit only a few lines. Keep the slave open
            # while reading so Linux reports an empty buffer instead of EIO.
            os.set_blocking(master, False)
            with os.fdopen(master, 'rb', closefd=False) as stream:
                stderr = stream.read() or b''
    finally:
        if terminal:
            os.close(slave)
            os.close(master)
    return subprocess.CompletedProcess(
        completed.args, completed.returncode,
        completed.stdout.decode('utf-8', errors='backslashreplace'),
        stderr.decode('utf-8', errors='backslashreplace'))


class RecoveryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.events = self.base / 'events'

    def shell(self, text, *, terminal=False):
        return _bash(text, terminal=terminal)

    def event_log(self):
        if not self.events.exists():
            return ''
        return self.events.read_bytes().decode('utf-8', errors='backslashreplace')

    def local(self, command='deploy', failure='', active=False, package_failure=False):
        # Exit 48 comes only from this dpkg stub, and the stub runs only when
        # `[[ ! -x "$MIHOMO" ]]`. The success path therefore needs a file whose
        # mode we set. Pointing MIHOMO at /bin/true still returned 48 on the
        # Darwin recheck, so that path is not the fixture.
        if package_failure:
            mihomo = self.base / 'missing-mihomo'
        else:
            mihomo = self.base / 'mihomo'
            mihomo.write_text('#!/bin/sh\nexit 0\n', encoding='utf-8')
            mihomo.chmod(0o755)
        absent = self.base / 'absent-nmd-local.env'
        return self.shell(f'''
unset MIHOMO || true
NMD_LOCAL_ENV={shlex.quote(str(absent))}
source {shlex.quote(str(ROOT / 'local-setup.sh'))}
VPS_TS_IP=100.64.0.2 # TEST_ONLY; all network/service operations below are mocked.
CONFIG_DIR={shlex.quote(str(self.base / 'config'))}
MIHOMO={shlex.quote(str(mihomo))}
dpkg() {{
 mkdir -p "$CONFIG_DIR"
 echo package-config > "$CONFIG_DIR/config.yaml"
 return 48
}}
record() {{ echo "$*" >> {shlex.quote(str(self.events))}; }}
require_root() {{ :; }}
ensure_no_exit_node() {{ :; }}
check_source() {{ record validate; }}
check_installed() {{ :; }}
deploy_files() {{ record deploy; echo config > "$CONFIG_DIR/config.yaml"; }}
activate_dns() {{ record dns; {'return 42' if failure == 'dns' else ':'}; }}
wait_running() {{ record ready; {'return 43' if failure == 'ready' else ':'}; }}
verify() {{ record "verify $*"; {'return 45' if failure == 'verify' else ':'}; }}
systemctl() {{
 record "systemctl $*"
 if [[ $1 == is-active ]]; then return {0 if active else 3}; fi
 if [[ $1 == enable && {shlex.quote(failure or 'none')} == enable ]]; then return 44; fi
}}
main {command}
''')

    def test_initial_failure_retries_start_enable_and_full_verify(self):
        for point in ('dns', 'ready', 'enable', 'verify'):
            with self.subTest(point=point):
                result = self.local(failure=point)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertTrue((self.base / 'config/.initial-deploy-pending').exists())
                self.events.write_text('')
                result = self.local('apply')
                self.assertEqual(result.returncode, 0, result.stderr)
                events = self.event_log()
                self.assertIn('systemctl start mihomo', events)
                self.assertIn('systemctl enable mihomo', events)
                self.assertIn('verify running', events)
                self.assertFalse((self.base / 'config/.initial-deploy-pending').exists())
                (self.base / 'config/config.yaml').unlink()

    def test_package_failure_before_validation_keeps_initial_intent(self):
        result = self.local(package_failure=True)
        self.assertEqual(result.returncode, 48)
        self.assertTrue((self.base / 'config/config.yaml').exists())
        self.assertTrue((self.base / 'config/.initial-deploy-pending').exists())
        result = self.local('deploy')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('systemctl start mihomo', self.event_log())
        self.assertIn('systemctl enable mihomo', self.event_log())
        self.assertIn('verify running', self.event_log())

    def test_existing_stopped_deploy_stays_stopped(self):
        (self.base / 'config').mkdir()
        (self.base / 'config/config.yaml').write_text('previous')
        result = self.local()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn('unbound variable', result.stderr)
        self.assertEqual(result.stdout, '配置已部署；原运行状态=0（1=运行，0=停止）。\n')
        self.assertNotIn('systemctl start', self.event_log())
        self.assertNotIn('systemctl enable', self.event_log())

    def test_verify_running_cannot_skip_inactive_service(self):
        result = self.shell(f'''source {ROOT / 'local-setup.sh'}
systemctl() {{ return 3; }}
tailscale_checks() {{ echo SHOULD-NOT-PROBE; }}
verify running''')
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn('SHOULD-NOT-PROBE', result.stdout)

    def test_service_stopping_during_verify_fails(self):
        result = self.shell(f'''source {ROOT / 'local-setup.sh'}
count=0
systemctl() {{ count=$((count + 1)); (( count == 1 )); }}
tailscale_checks() {{ :; }}
curl() {{ echo 200; }}
verify running''')
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn('SKIP', result.stdout)

    def test_optional_diagnostics_are_explicit(self):
        result = self.shell(f'''source {ROOT / 'local-setup.sh'}
ping() {{ echo mocked-ping; return 1; }}
timeout() {{ echo mocked-dns; return 1; }}
diagnostics''')
        self.assertEqual(result.returncode, 0)
        self.assertNotIn('mocked-', result.stdout)
        result = self.shell(f'''source {ROOT / 'local-setup.sh'}
ping() {{ echo mocked-ping; return 1; }}
timeout() {{ echo mocked-dns; return 1; }}
NMD_LAN_HOST=192.0.2.1 diagnostics''')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('mocked-ping', result.stdout)

    def vps(self, failure='', existing=False, active=True, enabled=None, restore_failure=False,
            bad_hash=False):
        # vps-setup.sh is the Linux VPS installer. It exits on any uname other
        # than x86_64 or aarch64, which includes Darwin arm64, before the mocks
        # run. That refusal is the product boundary; these cases stay Linux-only.
        if sys.platform != 'linux':
            self.skipTest('vps-setup.sh is a Linux VPS installer and rejects this uname')
        binary = self.base / 'bin/mihomo'
        config = self.base / 'config/config.yaml'
        unit = self.base / 'systemd/mihomo.service'
        if existing:
            for path in (binary, config, unit):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('old-' + path.name)
        if enabled is None:
            enabled = existing and active
        script = f'''
source {ROOT / 'vps-setup.sh'}
BINARY={binary}
CONFIG_DIR={config.parent}
UNIT={unit}
WATCHDOG_SCRIPT={self.base / 'bin/nmd-vps-watchdog'}
WATCHDOG_SERVICE={self.base / 'systemd/nmd-vps-watchdog.service'}
WATCHDOG_TIMER={self.base / 'systemd/nmd-vps-watchdog.timer'}
WATCHDOG_STATE={self.base / 'watchdog-state'}
SETUP_BIN={self.base / 'bin/vps-setup'}
NMD_BIN={self.base / 'bin/nmd'}
record() {{ echo "$*" >> {self.events}; }}
mktemp() {{ command mktemp -d {self.base}/stage.XXXXXX; }}
cp() {{
 if [[ {int(restore_failure)} == 1 && $* == *old-binary* && $* == *.restore* ]]; then return 49; fi
 command cp "$@"
}}
curl() {{
 record "curl $*"
 if [[ $* == *releases/latest* || $* == *releases/tags/* ]]; then
   tmp=$(command mktemp)
   printf '#!/bin/sh\\nexit {46 if failure == 'validate' else 0}\\n' | gzip -n > "$tmp"
   sum=$(sha256sum "$tmp" | awk '{{print $1}}')
   rm -f "$tmp"
   if [[ {int(bad_hash)} == 1 ]]; then sum=0000000000000000000000000000000000000000000000000000000000000000; fi
   printf '%s\\n' "{{\\"tag_name\\":\\"v9.9.9\\",\\"assets\\":[{{\\"name\\":\\"mihomo-linux-amd64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}},{{\\"name\\":\\"mihomo-linux-amd64-v3-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}},{{\\"name\\":\\"mihomo-linux-arm64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}}]}}"
   return 0
 fi
 if [[ $* == *mihomo.gz* ]]; then
   while (( $# )); do
     if [[ $1 == -o ]]; then
       printf '#!/bin/sh\\nexit {46 if failure == 'validate' else 0}\\n' | gzip -n > "$2"
       return
     fi
     shift
   done
 fi
 {'return 47' if failure == 'probe' else "echo ip=203.0.113.1"}
}}
tailscale() {{ echo 100.100.1.2; }}
sleep() {{ :; }}
service_active={1 if existing and active else 0}
service_enabled={int(enabled)}
watchdog_enabled=0
systemctl() {{
 record "systemctl $*"
 case "$*" in
   *nmd-vps-watchdog.timer*)
     case $1 in
       is-enabled) (( watchdog_enabled )); return $?;;
       enable) watchdog_enabled=1;;
       disable) watchdog_enabled=0;;
     esac
     return 0;;
 esac
 case $1 in
   is-active) (( service_active )); return $?;;
   is-enabled) (( service_enabled )); return $?;;
   restart|start) service_active=1;;
   stop) service_active=0;;
   enable) service_enabled=1;;
   disable) service_enabled=0;;
 esac
 return 0
}}
main
'''
        return self.shell(script), (binary, config, unit)

    def test_vps_rejects_symlink_artifacts_before_activation(self):
        target = self.base / 'operator-owned'
        target.write_text('keep operator configuration')
        unit = self.base / 'systemd/mihomo.service'
        unit.parent.mkdir()
        unit.symlink_to(target)
        result, _ = self.vps()
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(unit.is_symlink())
        self.assertEqual(target.read_text(), 'keep operator configuration')
        self.assertFalse(self.events.exists())

    def test_vps_validation_failure_does_not_activate(self):
        result, paths = self.vps('validate', existing=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn('systemctl', self.event_log())
        self.assertTrue(all(p.read_text().startswith('old-') for p in paths))

    def test_vps_probe_failure_rolls_back_and_fails(self):
        result, paths = self.vps('probe', existing=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn('完成 ✓', result.stdout)
        self.assertTrue(all(p.read_text().startswith('old-') for p in paths))
        events = self.event_log()
        self.assertEqual(events.count('systemctl restart mihomo'), 2)
        self.assertEqual(events.count('--max-time 5'), 10)

    def test_vps_failure_restores_fresh_and_stopped_states(self):
        for existing in (False, True):
            with self.subTest(existing=existing):
                self.events.write_text('')
                result, paths = self.vps('probe', existing=existing, active=False)
                self.assertNotEqual(result.returncode, 0)
                events = self.event_log()
                self.assertIn('systemctl stop mihomo', events)
                self.assertIn('systemctl disable mihomo', events)
                if existing:
                    self.assertTrue(all(p.read_text().startswith('old-') for p in paths))
                else:
                    self.assertTrue(all(not p.exists() for p in paths))
                    self.assertFalse((self.base / 'bin/nmd').exists())

    def test_vps_rollback_failure_preserves_private_backups(self):
        result, paths = self.vps('probe', existing=True, restore_failure=True)
        self.assertNotEqual(result.returncode, 0)
        stages = list(self.base.glob('stage.*'))
        self.assertEqual(len(stages), 1)
        self.assertEqual((stages[0] / 'old-binary').read_text(), 'old-mihomo')
        self.assertEqual(stages[0].stat().st_mode & 0o777, 0o700)
        self.assertIn(str(stages[0]), result.stderr)
        self.assertIn('systemctl restart mihomo', self.event_log())

    def test_vps_failure_restores_independent_enabled_state(self):
        for active, enabled in ((True, False), (False, True)):
            with self.subTest(active=active, enabled=enabled):
                self.events.write_text('')
                result, paths = self.vps('probe', existing=True, active=active, enabled=enabled)
                self.assertNotEqual(result.returncode, 0)
                events = self.event_log().splitlines()
                # mihomo keeps its own prior state; the fresh watchdog timer
                # (not previously installed) is stood down after it.
                self.assertEqual(events[-3:-1], [
                    'systemctl ' + ('enable' if enabled else 'disable') + ' mihomo',
                    'systemctl ' + ('restart' if active else 'stop') + ' mihomo'])
                self.assertEqual(events[-1], 'systemctl disable --now nmd-vps-watchdog.timer')
                self.assertFalse(list(self.base.glob('stage.*')))

    def test_vps_repeat_deploy_restarts_running_service(self):
        result, paths = self.vps(existing=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        events = self.event_log()
        self.assertIn('systemctl restart mihomo', events)
        self.assertNotIn('enable --now', events)
        self.assertIn('--max-time 120', events)
        self.assertIn('--max-time 5', events)
        self.assertIn('releases/download/v9.9.9/mihomo-linux-', events)
        self.assertLess(events.find('systemctl stop mihomo'), events.find('systemctl restart mihomo'))
        self.assertIn('完成 ✓ (v9.9.9, GitHub latest)', result.stdout)
        setup = self.base / 'bin/vps-setup'
        nmd = self.base / 'bin/nmd'
        self.assertTrue(setup.is_file())
        self.assertTrue(nmd.is_file())
        self.assertIn('releases/latest', setup.read_text(encoding='utf-8'))
        self.assertIn('nmd geo-update', nmd.read_text(encoding='utf-8'))
        self.assertEqual(setup.stat().st_mode & 0o111, 0o111)
        self.assertEqual(nmd.stat().st_mode & 0o111, 0o111)

    def test_vps_hash_mismatch_stops_before_the_service(self):
        result, paths = self.vps(existing=True, bad_hash=True)
        self.assertNotEqual(result.returncode, 0, result.stderr)
        self.assertNotIn('systemctl', self.event_log())
        self.assertTrue(all(p.read_text().startswith('old-') for p in paths))

    def test_vps_geo_update_leaves_the_binary(self):
        binary = self.base / 'bin/mihomo'
        binary.parent.mkdir(parents=True)
        binary.write_text('old-mihomo')
        config = self.base / 'config'
        config.mkdir()
        script = f'''
source {ROOT / 'vps-setup.sh'}
BINARY={binary}
CONFIG_DIR={config}
record() {{ echo "$*" >> {self.events}; }}
curl() {{
  record "curl $*"
  dest=
  while (( $# )); do
    if [[ $1 == -o ]]; then dest=$2; shift 2; continue; fi
    shift
  done
  name=$(basename "$dest" .sha256sum)
  if [[ $dest == *.sha256sum ]]; then
    printf '#!/bin/sh\\necho geo-%s\\n' "$name" > "$dest.body"
    sum=$(sha256sum "$dest.body" | awk '{{print $1}}')
    printf '%s  %s\\n' "$sum" "$name" > "$dest"
    rm -f "$dest.body"
    return 0
  fi
  printf '#!/bin/sh\\necho geo-%s\\n' "$(basename "$dest")" > "$dest"
}}
systemctl() {{
  record "systemctl $*"
  [[ $1 == is-active ]] && return 0
  return 0
}}
nmd_command geo-update
'''
        result = self.shell(script)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(binary.read_text(), 'old-mihomo')
        self.assertTrue((config / 'geoip.metadb').is_file())
        self.assertTrue((config / 'GeoSite.dat').is_file())
        events = self.event_log()
        self.assertNotIn('mihomo/releases', events)
        self.assertNotIn('--progress-bar', events)
        self.assertLess(events.find('systemctl stop mihomo'), events.find('systemctl restart mihomo'))
        self.assertIn('下载 geoip.metadb', result.stderr)
        self.assertIn('下载 geosite.dat', result.stderr)
        self.assertIn('PASS geoip.metadb GeoSite.dat', result.stdout)

    def test_local_updates_check_hash_before_stopping(self):
        binary = self.base / 'bin/mihomo'
        binary.parent.mkdir()
        binary.write_text('old-mihomo')
        config = self.base / 'etc-mihomo'
        config.mkdir()
        (config / 'geoip.metadb').write_text('old-geo')
        (config / 'GeoSite.dat').write_text('old-site')
        script = f'''
NMD_LOCAL_ENV={self.base / 'absent-nmd-local.env'}
NMD_SOURCES_DIR={self.base / 'absent-sources'}
source {ROOT / 'local-setup.sh'}
MIHOMO={binary}
CONFIG_DIR={config}
record() {{ echo "$*" >> {self.events}; }}
# The mocked assets below are for Linux. Darwin spells aarch64 arm64.
uname() {{
  if [[ $1 == -m && $(command uname -m) == arm64 ]]; then echo aarch64
  else command uname "$@"; fi
}}
wait_running() {{ return 0; }}
active=1
systemctl() {{
  record "systemctl $*"
  if [[ $1 == is-active ]]; then (( active )); return $?; fi
  if [[ $1 == stop ]]; then active=0; fi
  if [[ $1 == restart ]]; then active=1; fi
  return 0
}}
curl() {{
  record "curl $*"
  if [[ $* == *mihomo/releases/latest* || $* == *mihomo/releases/tags/* ]]; then
    tmp=$(mktemp)
    printf '#!/bin/sh\\nexit 0\\n' | gzip -n > "$tmp"
    sum=$(sha256sum "$tmp" | awk '{{print $1}}')
    rm -f "$tmp"
    printf '%s\\n' "{{\\"tag_name\\":\\"v9.9.9\\",\\"assets\\":[{{\\"name\\":\\"mihomo-linux-amd64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}},{{\\"name\\":\\"mihomo-linux-arm64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}}]}}"
    return 0
  fi
  dest=
  while (( $# )); do
    if [[ $1 == -o ]]; then dest=$2; shift 2; continue; fi
    shift
  done
  if [[ $dest == *.gz ]]; then
    printf '#!/bin/sh\\nexit 0\\n' | gzip -n > "$dest"
    return 0
  fi
  if [[ $dest == *.sha256sum ]]; then
    name=$(basename "$dest" .sha256sum)
    printf 'geo-%s\\n' "$name" > "$dest.body"
    sum=$(sha256sum "$dest.body" | awk '{{print $1}}')
    printf '%s  %s\\n' "$sum" "$name" > "$dest"
    rm -f "$dest.body"
    return 0
  fi
  printf 'geo-%s\\n' "$(basename "$dest")" > "$dest"
}}
self.events.write_text('')
update_mihomo_binary
'''
        # The last lines are bash, not Python. Build the script without the python statement.
        script = script.replace("self.events.write_text('')\n", f': > {self.events}\n')
        bad = script.replace(
            'sha256:${sum}',
            'sha256:0000000000000000000000000000000000000000000000000000000000000000')
        result = self.shell(bad)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertNotIn('systemctl', self.event_log())
        self.assertEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'geoip.metadb').read_text(), 'old-geo')
        result = self.shell(script)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'geoip.metadb').read_text(), 'old-geo')
        events = self.event_log()
        self.assertLess(events.find('systemctl stop mihomo'), events.find('systemctl restart mihomo'))
        self.assertIn('PASS mihomo v9.9.9', result.stdout)
        self.events.write_text('')
        geo = script.replace('update_mihomo_binary', 'update_geo_data')
        result = self.shell(geo)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((config / 'geoip.metadb').read_text(), 'geo-geoip.metadb\n')
        self.assertEqual((config / 'GeoSite.dat').read_text(), 'geo-geosite.dat\n')
        events = self.event_log()
        self.assertNotIn('mihomo/releases', events)
        self.assertLess(events.find('systemctl stop mihomo'), events.find('systemctl restart mihomo'))
        self.assertIn('PASS geoip.metadb GeoSite.dat', result.stdout)
        (config / 'geoip.metadb').write_text('old-geo')
        (config / 'GeoSite.dat').write_text('old-site')
        binary.write_text('old-mihomo')
        failed = script.replace('wait_running() { return 0; }', 'wait_running() { return 43; }')
        result = self.shell(failed)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn('FAIL mihomo 更新后未就绪', result.stderr)
        self.assertEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'geoip.metadb').read_text(), 'old-geo')
        failed_geo = failed.replace('update_mihomo_binary', 'update_geo_data')
        result = self.shell(failed_geo)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn('FAIL 地理数据更新后未就绪', result.stderr)
        self.assertEqual((config / 'geoip.metadb').read_text(), 'old-geo')
        self.assertEqual((config / 'GeoSite.dat').read_text(), 'old-site')
        self.assertEqual(binary.read_text(), 'old-mihomo')
        self.events.write_text('')
        chained = script.replace(
            'update_mihomo_binary\n',
            'require_root() { :; }\nmain mihomo-update\n')
        result = self.shell(chained, terminal=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('PASS mihomo v9.9.9', result.stdout)
        self.assertIn('PASS geoip.metadb GeoSite.dat', result.stdout)
        self.assertNotEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'geoip.metadb').read_text(), 'geo-geoip.metadb\n')
        self.assertEqual((config / 'GeoSite.dat').read_text(), 'geo-geosite.dat\n')
        events = self.event_log()
        self.assertEqual(events.count('--progress-bar'), 3)
        self.assertEqual(events.count('systemctl stop mihomo'), 2)
        self.assertLess(events.find('systemctl stop mihomo'), events.find('systemctl restart mihomo'))

    def test_vps_nmd_mihomo_update_refreshes_geo_and_skips_it_on_bad_hash(self):
        if sys.platform != 'linux':
            self.skipTest('vps-setup.sh is a Linux VPS installer and rejects this uname')
        binary = self.base / 'bin/mihomo'
        binary.parent.mkdir()
        binary.write_text('old-mihomo')
        config = self.base / 'config'
        config.mkdir()
        (config / 'config.yaml').write_text('keep-config')
        script = f'''
source {ROOT / 'vps-setup.sh'}
BINARY={binary}
CONFIG_DIR={config}
NMD_BIN={self.base / 'bin/nmd'}
record() {{ echo "$*" >> {self.events}; }}
curl() {{
  record "curl $*"
  if [[ $* == *releases/latest* || $* == *releases/tags/* ]]; then
    tmp=$(command mktemp)
    printf '#!/bin/sh\\nexit 0\\n' | gzip -n > "$tmp"
    sum=$(sha256sum "$tmp" | awk '{{print $1}}')
    rm -f "$tmp"
    printf '%s\\n' "{{\\"tag_name\\":\\"v9.9.9\\",\\"assets\\":[{{\\"name\\":\\"mihomo-linux-amd64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}},{{\\"name\\":\\"mihomo-linux-amd64-v3-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}},{{\\"name\\":\\"mihomo-linux-arm64-v9.9.9.gz\\",\\"digest\\":\\"sha256:${{sum}}\\"}}]}}"
    return 0
  fi
  dest=
  while (( $# )); do
    if [[ $1 == -o ]]; then dest=$2; shift 2; continue; fi
    shift
  done
  if [[ $dest == *.gz ]]; then
    printf '#!/bin/sh\\nexit 0\\n' | gzip -n > "$dest"
    return 0
  fi
  name=$(basename "$dest" .sha256sum)
  if [[ $dest == *.sha256sum ]]; then
    printf 'geo-%s\\n' "$name" > "$dest.body"
    sum=$(sha256sum "$dest.body" | awk '{{print $1}}')
    printf '%s  %s\\n' "$sum" "$name" > "$dest"
    rm -f "$dest.body"
    return 0
  fi
  printf 'geo-%s\\n' "$(basename "$dest")" > "$dest"
}}
systemctl() {{
  record "systemctl $*"
  [[ $1 == is-active ]] && return 0
  return 0
}}
nmd_command mihomo-update
'''
        bad = script.replace(
            'sha256:${sum}',
            'sha256:0000000000000000000000000000000000000000000000000000000000000000')
        result = self.shell(bad)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertNotIn('systemctl', self.event_log())
        self.assertNotIn('meta-rules-dat', self.event_log())
        self.assertEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'config.yaml').read_text(), 'keep-config')
        self.assertFalse((config / 'geoip.metadb').exists())
        self.events.write_text('')
        result = self.shell(script, terminal=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('PASS mihomo v9.9.9', result.stdout)
        self.assertIn('PASS geoip.metadb GeoSite.dat', result.stdout)
        self.assertNotEqual(binary.read_text(), 'old-mihomo')
        self.assertEqual((config / 'config.yaml').read_text(), 'keep-config')
        self.assertEqual((config / 'geoip.metadb').read_text(), 'geo-geoip.metadb\n')
        self.assertEqual((config / 'GeoSite.dat').read_text(), 'geo-geosite.dat\n')
        events = self.event_log()
        self.assertEqual(events.count('--progress-bar'), 3)
        self.assertEqual(events.count('systemctl stop mihomo'), 2)
        self.assertIn('mihomo/releases', events)
        self.assertIn('meta-rules-dat', events)
        self.assertLess(events.find('mihomo/releases'), events.find('meta-rules-dat'))


class LocalOverrideTests(unittest.TestCase):
    """NMD_VPS_PUB 本地覆盖：占位端点注入与 verify 期望值来源。"""

    PLACEHOLDER = '203.0.113.10'
    FAKE_PUB = '198.51.100.77'

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)

    def shell(self, text):
        return subprocess.run(['bash', '-c', text], capture_output=True, text=True,
                              encoding='utf-8', timeout=15)

    def env_file(self, body=None):
        path = self.base / 'nmd-local.env'
        path.write_text(body if body is not None
                        else f'NMD_VPS_PUB={self.FAKE_PUB}\n')
        return path

    def render_with(self, env_path, dest, setup_dir=None):
        setup = f'SETUP_DIR={shlex.quote(str(setup_dir))}\n' if setup_dir else ''
        return self.shell(f'''
NMD_LOCAL_ENV={shlex.quote(str(env_path))}
source {shlex.quote(str(ROOT / 'local-setup.sh'))}
{setup}render_config {shlex.quote(str(dest))}
printf 'VPS_PUB=%s\\n' "$VPS_PUB"''')

    def test_override_replaces_placeholder_and_sets_expectation(self):
        dest = self.base / 'rendered.yaml'
        result = self.render_with(self.env_file(), dest)
        self.assertEqual(result.returncode, 0, result.stderr)
        expected = (ROOT / 'config.yaml').read_text(encoding='utf-8').replace(
            self.PLACEHOLDER, self.FAKE_PUB)
        self.assertEqual(dest.read_text(encoding='utf-8'), expected)
        self.assertNotIn(self.PLACEHOLDER, dest.read_text(encoding='utf-8'))
        self.assertIn(f'VPS_PUB={self.FAKE_PUB}', result.stdout)

    def test_default_without_override_keeps_placeholder(self):
        dest = self.base / 'rendered.yaml'
        result = self.render_with(self.base / 'absent.env', dest)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(dest.read_text(encoding='utf-8'),
                         (ROOT / 'config.yaml').read_text(encoding='utf-8'))
        self.assertIn(f'VPS_PUB={self.PLACEHOLDER}', result.stdout)

    def test_invalid_override_refuses_to_load(self):
        result = self.render_with(self.env_file('NMD_VPS_PUB=not-an-ip\n'),
                                  self.base / 'unused.yaml')
        self.assertEqual(result.returncode, 2)
        self.assertIn('字面赋值', result.stderr)

    def test_missing_placeholder_token_blocks_render(self):
        stage = self.base / 'stage'
        stage.mkdir()
        (stage / 'config.yaml').write_text('rules:\n  - MATCH,DIRECT\n')
        result = self.render_with(self.env_file(), self.base / 'rendered.yaml',
                                  setup_dir=stage)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('缺少公网出口占位字段', result.stderr)

    def verify_with(self, env_path, egress):
        return self.shell(f'''
NMD_LOCAL_ENV={shlex.quote(str(env_path))}
source {shlex.quote(str(ROOT / 'local-setup.sh'))}
VPS_TS_IP=100.64.0.2 # TEST_ONLY; all probes below are shell functions.
systemctl() {{ if [[ $1 == is-active ]]; then return 0; fi; return 3; }}
tailscale_checks() {{ :; }}
curl() {{
  case "$*" in
    *baidu*) echo 200;;
    *cloudflare*) printf 'ip=%s\\n' {shlex.quote(egress)};;
  esac
}}
timeout() {{ shift; "$@"; }}
getent() {{ echo '198.18.0.5'; }}
verify''')

    def test_verify_passes_with_matching_override(self):
        result = self.verify_with(self.env_file(), self.FAKE_PUB)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f'PASS VPS 出口 {self.FAKE_PUB}', result.stdout)
        self.assertNotIn('提示', result.stderr)

    def test_verify_failure_hints_when_expectation_is_placeholder(self):
        result = self.verify_with(self.base / 'absent.env', self.FAKE_PUB)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f'FAIL VPS 出口: {self.FAKE_PUB}，期望 {self.PLACEHOLDER}',
                      result.stderr)
        self.assertIn('NMD_VPS_PUB', result.stderr)


class VerifyRetryTests(unittest.TestCase):
    """verify 的 VPS 出口探测容忍重启预热瞬态：有界重试，不改接受标准。"""

    FAKE_PUB = '198.51.100.77'

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.env = self.base / 'nmd-local.env'
        self.env.write_text(f'NMD_VPS_PUB={self.FAKE_PUB}\n')

    def shell(self, text):
        return subprocess.run(['bash', '-c', text], capture_output=True, text=True,
                              encoding='utf-8', timeout=15)

    def verify(self, cloudflare_body):
        calls = self.base / 'calls'
        return self.shell(f'''
NMD_LOCAL_ENV={shlex.quote(str(self.env))}
source {shlex.quote(str(ROOT / 'local-setup.sh'))}
VPS_TS_IP=100.64.0.2 # TEST_ONLY; all probes below are shell functions.
systemctl() {{ if [[ $1 == is-active ]]; then return 0; fi; return 3; }}
tailscale_checks() {{ :; }}
sleep() {{ echo sleep >> {shlex.quote(str(calls))}; }}
timeout() {{ shift; "$@"; }}
getent() {{ echo '198.18.0.5'; }}
# curl 在命令替换的子 shell 中执行：跨调用状态必须走文件，不能用 shell 变量。
count_cloudflare() {{ grep -c cloudflare {shlex.quote(str(calls))} || true; }}
curl() {{
  case "$*" in
    *baidu*) echo 200;;
    *cloudflare*)
      echo cloudflare >> {shlex.quote(str(calls))}
      {cloudflare_body}
      ;;
  esac
}}
verify'''), calls

    def test_transient_egress_failure_passes_after_retry(self):
        result, calls = self.verify(
            f"if (( $(count_cloudflare) < 3 )); then return 28; fi\n"
            f"      printf 'ip=%s\\n' {self.FAKE_PUB}")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f'PASS VPS 出口 {self.FAKE_PUB}', result.stdout)
        self.assertEqual(calls.read_text().splitlines().count('cloudflare'), 3)
        self.assertEqual(calls.read_text().splitlines().count('sleep'), 2)

    def test_wrong_exit_ip_fails_without_retry(self):
        result, calls = self.verify("printf 'ip=%s\\n' 203.0.113.99")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f'FAIL VPS 出口: 203.0.113.99，期望 {self.FAKE_PUB}', result.stderr)
        self.assertEqual(calls.read_text().splitlines().count('cloudflare'), 1)
        self.assertNotIn('sleep', calls.read_text())

    def test_persistent_unreachable_fails_after_bounded_retries(self):
        result, calls = self.verify('return 28')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f'FAIL VPS 出口: 不可达，期望 {self.FAKE_PUB}', result.stderr)
        self.assertEqual(calls.read_text().splitlines().count('cloudflare'), 3)
        self.assertEqual(calls.read_text().splitlines().count('sleep'), 2)


class PeerProbeTests(unittest.TestCase):
    """尾网对端以 pong 可达为验收；DERP 为显式降级通过（按实际路径报告）。"""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name)
        self.env = self.base / 'nmd-local.env'
        self.env.write_text('NMD_VPS_PUB=198.51.100.77\n')

    def shell(self, text):
        return subprocess.run(['bash', '-c', text], capture_output=True, text=True,
                              encoding='utf-8', timeout=15)

    def probe(self, ping_output, ping_status):
        out = self.base / 'ping.out'
        out.write_text(ping_output)
        return self.shell(f'''
NMD_LOCAL_ENV={shlex.quote(str(self.env))}
source {shlex.quote(str(ROOT / 'local-setup.sh'))}
timeout() {{ shift; "$@"; }}
tailscale() {{ cat {shlex.quote(str(out))}; return {ping_status}; }}
peer_probe 100.64.0.2''')

    def test_derp_pong_passes_as_degraded(self):
        result = self.probe(
            'pong from vm (100.64.0.2) via DERP(tok) in 286ms\n'
            'direct connection not established\n', 1)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('PASS 尾网对端（经 DERP 中继，无直连——已知降级）', result.stdout)

    def test_direct_pong_passes_without_degraded_marker(self):
        result = self.probe(
            'pong from vm (100.64.0.2) via 203.0.113.154:41641 in 32ms\n', 0)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('PASS 尾网对端（直连）', result.stdout)
        self.assertNotIn('DERP', result.stdout)

    def test_missing_pong_fails(self):
        result = self.probe('no route to host\n', 1)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('FAIL 尾网对端', result.stderr)


if __name__ == '__main__':
    unittest.main()
