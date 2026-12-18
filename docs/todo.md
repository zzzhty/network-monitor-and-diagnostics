# 运维与验收待办

当前待办链接到负责执行与验收的文档。历史观察保留在本页原有记录中。

## P1 — 进行中

1. **观察 VPS mihomo 是否再次静默挂起**。复发时对照 `nmd-vps-watchdog` 的探测和重启结果，
   再核对 HOME 侧 `all_unhealthy` 时段。看门狗定义由 [VPS 安装脚本](../vps-setup.sh) 管理。
2. **优先完成 [macOS 应用迁移](rust-single-binary.md#阶段-12-macos-执行顺序)**。先验证已安装的独立恢复，再迁移前台 `accept`、`takeover` 和旧守卫。保留旧版显式恢复窗口，分开记录离线回归和实机验收。
   Linux 当前布局已完成运行时迁移，Windows 安装入口和计划任务后续推进。范围见[应用架构与迁移范围](rust-single-binary.md#应用架构与迁移范围)。
   [桌面与面板迁移](rust-single-binary.md#前端迁移与验收)随产品阶段推进。

## 待验收与实现

- [Linux 连续采集和故障恢复验收](mvp.md#验证与尚未完成的验收)
- [macOS 实验接管的后续实机验收](macos-mihomo-tailscale.md#合并前与之后)
- [Clash Verge Rev 配置校验（规划）](platforms.md#clash-verge-rev-配置校验规划)

## 已关闭（留档）

- **VPS 看门狗部署**。2026-11-02 日志定性为静默挂起（11-01 复发 12 窗口，
  最长 62min；journalctl 全天仅 1 行、零报错零退出，`Restart=always` 无效；无 OOM、
  负载 0、磁盘 35% 空闲，外部因素排除，系进程内部停摆）。`nmd-vps-watchdog` 定期检查
  VPS 直连和自己的 SOCKS5 出口。直连成功的轮次里，累计 3 次 SOCKS5 探测失败会重启 mihomo，
  成功的 SOCKS5 探测清零。2026-11-02 的部署记录为三件套直装、mihomo 零触碰、首检 ok、
  NRestarts=0。2026-11-11 复核 VPS 侧运行正常。

- **真 P2P 直连（已定性收档，2026-11-02）**：HOME↔VPS 稳定运行于 peer-relay
   （aliyun UDP，71ms 零抖动）。VPS 侧 root 实勘：端点通告正常
   （203.0.113.154:41641）、netcheck UDP true、且日志出现过 `via=direct` 到 HOME
   公网地址——但 HOME 侧始终 `direct connection not established`。结论：该线路
   WG 形态 UDP 受 GFW 间歇干扰，单包可穿、会话不稳，**peer-relay 即终态方案**；
   仅换 VPS/线路时再重开此项。

- P1 oness 订阅：2026-11-11 用户取消订阅（供应商已迁移且节点长死）。本地遗留
  `~/.config/nmd/egress-defs/`（含私钥订阅 URL 的 oness.json 与旧版 vps-tailnet.json）
  已整目录清除；现行 `egress/sources.json`、监控库、auto 候选均无 oness 残留。
- P0 出口中继：2026-10-30 打通 peer-relay，24h 监控达标后于 10-31 关闭。
- P2 vm-aliyun 安全组 UDP 41641：2026-10-30 用户完成。
- P2 GUI 亮色主题对比度：2026-10-30 修复（ink-300/400 加深，双主题 WCAG 断言）。
