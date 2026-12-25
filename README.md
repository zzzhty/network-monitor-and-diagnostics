# Network Monitor & Diagnostics (NMD)

NMD collects network observations and serves a local dashboard on Linux, macOS,
and Windows. Linux can also use NMD to manage a mihomo gateway. Monitoring alone
does not deploy a proxy or change system routes, DNS, or TUN settings.

| Platform | Monitoring and diagnostics | Traffic management |
| --- | --- | --- |
| Linux | Local collection with a user or system systemd service | Optional mihomo TUN gateway and egress selection. Tailscale exit nodes are managed separately. |
| macOS | Local collection and a dashboard, with an optional resident daemon | Off by default. Experimental takeover is opt-in and has its own preflight and recovery steps. |
| Windows | Local collection and a per-user Scheduled Task that runs while signed in | None. NMD does not deploy mihomo or Tailscale on Windows. |

When used with **Clash Verge Rev** on macOS or Windows, NMD provides network monitoring
and diagnostics; Clash Verge Rev manages traffic. The
long-term desktop client is still under evaluation. Clash Verge Rev configuration
validation is planned, not implemented. See the
[platform roles and boundaries](docs/platforms.md).

## Try the dashboard without changing your network

From a trusted source checkout on Linux or macOS, build the matching Rust CLI
using Rust, a C compiler, and CMake. The following commands do not install a
service or change network settings:

```sh
./scripts/build-nmd.sh --debug
./nmd monitor status --dry-run
./nmd gui --dry-run --port 8765
```

The status command prints a synthetic snapshot and exits. The dashboard listens on
`http://127.0.0.1:8765/` and uses temporary synthetic data. Stop it with
Ctrl-C. This does not start a real collector or probe network destinations.
The optional Tauri desktop shell uses the same local dashboard.

## Install and operate

Start with the [User Guide](docs/user-guide.md) for setup, everyday commands,
and troubleshooting, or browse the [documentation index](docs/README.md).
The detailed platform guides below are in Chinese.

- **Linux:** [Install, build, update, and recover](docs/linux.md).
  The application runtime does not require Python. Python-only Unix installation and launcher fallback have been retired.
  A debug build is for local development, not a substitute for a validated
  release binary. Installing a monitor does not start it; installing or
  updating the manager does not deploy the gateway.
- **macOS:** [Monitoring, experimental takeover, and recovery](docs/macos.md).
  Takeover and reloading an active takeover can change the network. Review
  preflight and recovery before enabling either. Some older paths still use
  Python; see the [application architecture and migration scope](docs/rust-single-binary.md).
  For the resident daemon, distinguish the saved boot policy from the daemon's
  startup snapshot. A verified rollback can still suppress the next boot takeover;
  follow the [boot policy and one-time rearm guidance](docs/macos.md#5-开机是否接管).
  Use the [read-only evidence guide](docs/macos-resident-evidence.md) for live
  acceptance; a successful manual or same-boot test does not verify a cold boot.
- **Windows:** [Install, start, and remove local collection](docs/windows.md).
  Follow the Windows guide for Python requirements and Scheduled Task behavior.
- **Dashboard:** [Monitoring configuration and retention](docs/mvp.md) ·
  [Desktop shell](docs/desktop.md) · [Troubleshooting](docs/diagnostics-runbook.md).
- **Linux gateway:** [Network deployment and recovery](runbook.md) ·
  [Egress channels, nodes, and policies](docs/egress-sources.md).
  Installing monitoring and deploying the gateway are separate operations.

### Linux Rust CLI

See [building and checking a validated Linux binary](docs/linux.md#linux-rust-cli)
before installing or updating a managed checkout.

<a id="网络部署恢复与可选探测"></a>

For gateway recovery and optional probes, see the
[Linux recovery guide](docs/linux.md#网络部署恢复与可选探测).

## Verification and license

The [offline CI workflow](.github/workflows/offline-tests.yml) uses isolated
state, fixtures, and loopback services. It does not establish that a live
gateway, takeover, or recovery works on your host. See
[operational acceptance and open work](docs/todo.md) for those checks.

[MIT License](LICENSE)
