# macOS 常驻接管：只读证据与离线判定

这个独立工具核对常驻守护的状态字段和独立恢复语义。它不启动、停止、重启、安装或回退任何组件，不读私有快照或凭据，也不用 sudo。只在启用 `--https` 时，额外以 IPv4 和 IPv6 分别向同一固定双栈站点发送一次 HTTPS 请求，不走环境代理、不跟随跳转、不保存原始响应。结果证明该站点的实际连接，不证明所有服务可达、不证明外网看到的源 IP。这里的原网对照涵盖 Exit Node 选择、Tailnet LAN/DNS 偏好、有效系统 DNS/代理、两族默认路由及在线状态；不等同于逐项审计所有网卡的持久偏好。

只在有本地控制台且准备好独立恢复入口的隔离 Mac 上做操作员控制的验收。选定经验证、彼此匹配的安装产物和候选 CLI；从同一普通用户执行。工具不负责故障注入或修改策略。不要把故障注入交给仅能远程访问的连线。操作超出预期时先保全原网，随后将该轮记为未通过或不可判定；不要为了拿 PASS 而延误恢复。

## 采样

从候选源码目录运行。每次试验独立生成本地密钥；不要提交或分享密钥。所有样本在同一个 Mac 使用同一个密钥；先准备命令再开始，以免错过短暂状态。命令每次只取一个样本，跨阶段状态不一致时不输出未经确认的数据。失败或漏掉的样本可用同一阶段重新采样，保持每阶段只有一个最终样本。

```sh
umask 077
trial="$(mktemp -d)"
python3 -c 'import secrets,sys; sys.stdout.buffer.write(secrets.token_bytes(32))' > "$trial/key"
nmd_cli="/绝对路径/到候选目录/nmd"
sample() {
  python3 -B scripts/macos_resident_evidence.py collect "$@" \
    --key-file "$trial/key" --nmd "$nmd_cli" >> "$trial/evidence.jsonl"
}
```

若使用[一次性开机授权](macos.md#健康故障后授权下次开机)，重启前的样本应有 `status.boot_rearm_pending=true`。领取后该值为 `false`。旧版缺失字段记为 `null`。此字段只表明授权是否待用，不能证明已尝试连接或接管。采样不会记录授权凭证。

在每个阶段执行 `sample <阶段>`，在表中标注的阶段加 `--https`：

| 阶段 | 由操作员确认后采样 |
| --- | --- |
| `policy_before` | 守护运行，已保存策略与启动快照相同。 |
| `policy_changed` | 合规修改已保存的开机策略后立即取样；不等待或重启守护。 |
| `policy_restored` | 恢复原策略，仍由同一守护提供启动快照。 |
| `connect_before` | 下一次真实开机；提前按验收方案打开 boot policy。守护已经进入等待，已登录的 Tailscale 后端明确为 Stopped，尚未发起连接。无法及时观察时记录缺失，不用手工启动补出证据。 |
| `connect_after --https` | 同一开机和守护，观察到 NMD 的请求与稳定采样，接管活跃。独立读取实际在线状态、Tailnet 路由、DNS 与双栈 HTTPS。只验证开机连接，不推出活动期能主动重连。 |
| `network_before --https` | 另开故障试验，设备已回到原网；尚无接管。 |
| `fault_active` | 证实接管活跃、有 mihomo PID，且该轮未设 `--rollback-after`。与下一两行之间不得另开接管。 |
| `fault_pending`（可选） | 若观察到 `needs_rollback`，保留同一故障和原因作为旁证；首次自动恢复成功可以直接进入终态。 |
| `fault_restored --https` | 同一轮自动退回且网络恢复后；不要在这之前手工触发任何 NMD 恢复。 |

收集时可能观察到 CLI 读不到守护、Tailscale CLI 没有权限、未抓到过渡状态、候选与已安装版本不符等情况。不要提权运行采集脚本或放宽私有文件权限。DNS、代理和网络身份只有按次随机密钥做的比较指纹；原始命令输出、地址、域名、启动 UUID、PID（除只在内存用于判断有无 Mihomo）均不在回传范围。

## 开机接管期间的代理比对

独立开机验收脚本使用 [macos_boot_acceptance.py](../scripts/macos_boot_acceptance.py)。在本次开机放行接管前，先通过 `proxy_services` 采集每个网络服务的 DNS、代理、自动发现和绕过列表，再用 `proxy_scopes` 记录 IPv4 默认路由表中各接口的代理配置。保留本轮比较所需的脱敏值，不保存服务器、端口或绕过列表原文。

接管稳定后再次采集服务设置，调用 `active_proxy_check`。服务数量和设置必须相同。全局代理字典发生变化时，只有在路由表确认默认接口已切换、两个阶段的字典分别匹配放行前对应接口、且两次都确认所有服务代理关闭时，才可通过。接口证据不完整、同一接口的字典变化或启用代理时，不能用接口切换解释差异。

该规则只用于接管期间。回退后仍以本次开机放行前的原网为基线，逐项复查全局代理字典、服务设置、路由、DNS、出口及双栈连通性。跨重启差异单独保留。

## 离线验收

```sh
python3 -B scripts/macos_resident_evidence.py verify "$trial/evidence.jsonl" \
  --revision "$EXPECTED_SHA" --no-manual-connect --no-manual-recovery
```

先将 `EXPECTED_SHA` 设为已核验的完整候选提交。只有操作员确定没有手工连接 Tailscale、没有启动第二轮接管或手工完成回退时，才分别加两个声明。**状态不是恢复执行者的证明**：`manual_stop` 在 `needs_rollback` 阶段可能保留原 `critical_failures`。因此需要同一 boot/job 的按序基线→活跃→已恢复证据、终态保留 Tailnet 健康失败原因，再加真实操作记录；未能排除人为动作时不能算自动通过。命令不会认证证据来源，也不检测未记录的并行操作。独立守卫丢失、`manual_stop`、`rollback_after` 及启动超时都不是本用例的 Tailnet 健康阈值回退。已通过恢复和双栈检查也不能覆盖该区别。

输出各项 `PASS`、`FAIL`、`UNKNOWN`；总退出码分别为 0、1、3，确认的失败优先于信息缺失。路由比较只在能辨认在线 Tailnet 接口且其唯一默认路由仍在同一接口时忽略数字 `link#` 编号变化；不同出口、接口、网关、默认路由条数或标志不应视为等价。若网络仍在变化，先记录不确定，再按所选试验边界重新采样，不要择优覆盖已确认的失败。

## 原生前台双守卫：独立证据

本节只补充[隔离前台 accept 试验](rust-single-binary.md#bounded-foreground-trial-operator-run-not-a-production-upgrade)，不更改常驻验收或 Python 入口。它验证**指定守卫实际执行的恢复**，不是所有前台停止/回退方式的通用通过条件。每个故障或正常截止试验使用新的密钥、证据文件和独立状态目录。

原生试验的会话、pin、ready/result 文件由 root 保管。采集脚本仍以普通用户运行，不调用 sudo、不读取原始快照、不遍历私有状态目录。操作员在隔离机上按试验步骤分别导出活跃时和恢复完成后的六个固定名称文件：

- `daemon-session.json`、`rollback-pin.json`
- `rollback-watch-ready.json`、`rollback-sentinel-ready.json`
- `rollback-watch-result.json`、`rollback-sentinel-result.json`（尚未生成的保留缺失，不伪造空回执）

每次导出使用独立、仅本用户可访问的目录（0700）及普通文件（0600、本用户所有、单硬链接）。不得修改源文件所有权或权限，也不得导出实际快照、票据以外的凭据或配置。原始导出含 pin、票据和 PID，仅留在本机；只分享采集脚本输出。无法安全导出、错过活跃状态、或不能确认文件确属该轮的相应阶段时，保留 UNKNOWN，不补造回执。不要为了采样而延误恢复。

沿用上节的 `sample` 函数，在同一轮依次执行：

```sh
sample foreground_before --https
# 活跃且两个 ready 回执已出现时，立即采集本轮活跃导出。
sample foreground_active --receipt-dir "$trial/active"
# 恢复后等待守卫自然退出，再导出终态回执并采样。
sample foreground_restored --receipt-dir "$trial/restored" --https
```

离线判定时显式指定操作员实际验证的触发条件：

```sh
python3 -B scripts/macos_resident_evidence.py verify "$trial/evidence.jsonl" \
  --revision "$EXPECTED_SHA" --foreground-trigger watchdog_dead \
  --verified-receipt-export --no-manual-recovery
```

`--verified-receipt-export` 声明两套导出确实来自同轮受信安装和当时阶段，且没有遗漏已存在的回执；它不是数字签名，也不自动认证来源。不能确认时不加该参数。`--no-manual-recovery` 声明没有另开接管、人工恢复或其他恢复执行者。没有这些操作员证据时不能算通过。其余原网与双栈请求的检查与常驻模式相同。前台模式使用同一系统启动标识，不依赖 launchd 守护身份。

离线判据与 [Rust 守卫回执](../apps/nmd/src/macos/accept_evidence.rs) 对齐：

- 两阶段会话和独立 pin 必须匹配；活跃记录须明确允许变更、属于 acceptance、早于绝对截止时间。终态必须为 `rolled_back`、`rollback_restored`，且回退检查为空。
- 两份 ready 回执必须匹配 pin、票据、截止时间和父进程；守卫 UID 为 root，PID/PGID 一致，两个守卫及父进程不同，sentinel 引用该 watchdog。恢复后仍须有相同 ready 回执。
- 指定执行者的 result 必须严格绑定同一 pin、票据、截止时间和 watchdog PID，并明确列出 `steps=["native_session_restore"]` 及成功恢复的 snapshot。**sentinel 的 result 中 PID 仍是 watchdog PID**，不是它自身；sentinel 的身份由固定文件名及两份 ready 回执共同确定。
- `watchdog_dead` / `watchdog_stuck` 要求 sentinel 执行恢复；死亡或卡住的 watchdog 可没有 result。已存在的非执行者回执必须为同代成功观察，且 steps 为空；缺失的必需回执和无法解析的回执都不是成功证据。其余守卫触发模式要求 watchdog 执行，并有 sentinel 的 `watchdog_restored` 观察回执。
- `deadline` 是正常到期，不是自动故障；`watchdog_stuck` 还要求终态采样不早于截止后 45 秒。`parent_dead` 须有明确的 watchdog 触发回执；其会话原因保留触发读取的原始 pipe/lease 分类。其他可验证触发条件为 `watchdog_controller_lost`、`watchdog_heartbeat_lost`、`watchdog_channel_lost`。同一恢复过程中出现其他故障原因或人工回退时，不能将其标为所选触发通过。只有空 steps 的成功回执不能证明守卫执行了恢复。
- 指纹只比较相同密钥下的字段，不输出原始票据、pin 或守卫 PID。截止时间保留作顺序判断。结果仍为 PASS/FAIL/UNKNOWN，退出码 0/1/3。成功的网络读回不能补足守卫归属或代次证据缺口。

上述合成回归不证明真实故障注入成功、各进程已退出、权威记录已释放、launchd 或开机策略未变化；这些仍须按隔离试验手册实机核对。正常 controller 手动停止、正常 controller 定时恢复以及先失败后改由其他执行者重试的复杂场景，保留原始回执和网络读回，不能用本节的单一守卫归属判据代替其独立验收。
