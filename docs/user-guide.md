# NMD User Guide

[Documentation index](README.md)

Start with monitoring. It records network observations without changing your
system routes, DNS, TUN, or proxy settings. Managing traffic is a separate
operation: Linux can run a gateway, macOS takeover is experimental and opt-in,
and Windows only monitors. If Clash Verge Rev already manages your traffic on
macOS or Windows, leave it in charge.

## 1. Choose how to start

- **Just looking:** Try the [synthetic dashboard demo](../README.md#try-the-dashboard-without-changing-your-network)
  on Linux or macOS. It does not start a real collector or probe the network.
  Its samples are generated once, so they will eventually appear stale.
- **Linux:** Follow [Install monitoring](linux.md#安装监控). Use a validated
  release binary for the target checkout. Choose a personal or system install
  before you begin; the two scopes use different services and data locations.
- **macOS:** Start with [a one-shot local observation](macos.md#可选显式本机单次观测)
  as your ordinary user. Keep `probes: []` if you only want to observe local
  interfaces and routes. You do not need to install the experimental takeover
  daemon to take a sample or view the dashboard.
- **Windows:** Follow [Install, run, and uninstall](windows.md#安装运行卸载).
  The guide covers the Python requirement and the per-user Scheduled Task.
  Collection runs only while that user is signed in.

## 2. Collect and view data

After a personal Linux or Windows install, run:

```text
nmd monitor start
nmd monitor service-status
nmd monitor status
nmd gui
```

`start` starts collection and can run any probes enabled in your monitoring
configuration. `service-status` checks the service or task;
`monitor status` reads an existing snapshot. A running service does not
guarantee a usable sample. For a Linux system install, use the
[system-scope commands](linux.md#日常使用) rather than substituting `sudo`
into the personal commands.

Open the local URL printed by `nmd gui`; the default is
`http://127.0.0.1:8765/`. Opening the dashboard does not start the collector,
and closing it does not stop collection. Use `nmd monitor stop` to stop a
Linux or Windows collector. Starting now and enabling future starts are
separate: see the [Linux](linux.md#日常使用) or
[Windows](windows.md#安装运行卸载) guide. On macOS, use the same state
directory for the collector and viewer when following the one-shot example.

To set probe targets, sample intervals, or retention, see
[monitoring configuration](mvp.md#场景配置不是网络模式) and
[retention limits](mvp.md#保留与资源上限). The optional
[desktop shell](desktop.md) opens the local dashboard on supported systems.

## 3. Read the evidence before changing anything

| What you see | What to check next |
| --- | --- |
| `no_data` | Confirm a collector has produced a sample and that the reader uses the same install scope and state directory. |
| `stale` | Check when sampling stopped, the service or task status, and its logs. A stale sample is not proof of a current outage. |
| `fresh` | Check the individual probe results. Fresh describes sample age, not network health. |
| `unknown` or `skipped` | Check whether the probe was configured and enabled and whether observation was possible. Neither result proves an outage or recovery. |

See [how to interpret results](mvp.md#解释结果) and the
[diagnostics runbook](diagnostics-runbook.md#2-从已有证据开始) for targeted
checks. Redact private endpoints, paths, and credentials before sharing
configuration, logs, or diagnostic evidence.

## 4. Update or recover

Use the update instructions for [Linux](linux.md#linux-rust-cli),
[macOS](macos.md#1-管理安装), or [Windows](windows.md#安装运行卸载).
Updating the management CLI is not the same as restarting a running collector,
replacing the desktop shell, or applying network changes.

- **Linux gateway:** Use the [gateway operations and recovery runbook](../runbook.md).
  Do not use gateway commands to restart the monitor. For egress policy,
  including observation without automatic switching, see
  [egress sources and policies](egress-sources.md).
- **macOS takeover:** Read [preflight](macos.md#只读预检) and
  [independent recovery](macos.md#独立恢复) before enabling takeover or
  reloading an active daemon. The saved boot policy and the running daemon's
  startup snapshot are distinct. Use the
  [boot policy and one-time rearm guide](macos.md#5-开机是否接管) after a
  rollback. A successful manual stop does not establish that automatic
  recovery or cold-boot takeover works; see the
  [acceptance evidence guide](macos-resident-evidence.md).
- **Monitoring only:** Use the relevant platform guide to stop or remove the
  collector. Do not use gateway or takeover recovery commands for a missing
  sample or a dashboard that will not open.
