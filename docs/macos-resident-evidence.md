# macOS 常驻接管：只读证据与离线判定

这个独立工具对照 [#40](https://github.com/zzzhty/network-monitor-and-diagnostics/pull/40) 的状态字段和 [#39](https://github.com/zzzhty/network-monitor-and-diagnostics/pull/39) 的恢复语义。它不启动、停止、重启、安装或回退任何组件，不读私有快照或凭据，也不用 sudo。只在启用 `--https` 时，额外以 IPv4 和 IPv6 分别向同一固定双栈站点发送一次 HTTPS 请求，不走环境代理、不跟随跳转、不保存原始响应。结果证明该站点的实际连接，不证明所有服务可达、不证明外网看到的源 IP。这里的原网对照涵盖 Exit Node 选择、Tailnet LAN/DNS 偏好、有效系统 DNS/代理、两族默认路由及在线状态；不等同于逐项审计所有网卡的持久偏好。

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
