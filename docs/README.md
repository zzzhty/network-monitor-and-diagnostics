# NMD Documentation

Start with the [User Guide](user-guide.md) for the usual path from setup to
diagnosis. The detailed platform and operations references are in Chinese.

| If you want to… | Read |
| --- | --- |
| Choose which host should monitor or manage traffic | [Platform roles and boundaries](platforms.md) |
| Set up platform monitoring | [Linux](linux.md), [macOS](macos.md), or [Windows](windows.md) |
| Configure sampling, interpret results, or open the desktop app | [Monitoring and dashboard](mvp.md) and [desktop shell](desktop.md) |
| Diagnose a missing sample, failed probe, or interrupted collection | [Diagnostics runbook](diagnostics-runbook.md) |
| Deploy or recover a Linux gateway | [Gateway runbook](../runbook.md) and [egress sources and policies](egress-sources.md) |
| Evaluate experimental macOS takeover | [macOS preflight and recovery](macos.md), [coexistence design](macos-mihomo-tailscale.md), and [acceptance evidence](macos-resident-evidence.md) |
| Work on NMD itself | [Repository rules](../AGENTS.md), [application architecture](rust-single-binary.md), and [open work and acceptance](todo.md) |

The diagnostic runbook is for interpreting evidence. Gateway or takeover
recovery is only for a host where that mode has actually been enabled.
