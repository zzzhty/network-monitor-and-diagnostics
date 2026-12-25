# 运维与验收待办

当前待办链接到负责执行与验收的文档。历史观察保留在本页原有记录中。

## P1 — 进行中

1. **观察 VPS mihomo 是否再次静默挂起**。复发时对照 `nmd-vps-watchdog` 的探测和重启结果，
   再核对 客户端侧 `all_unhealthy` 时段。看门狗定义由 [VPS 安装脚本](../vps-setup.sh) 管理。
2. **优先完成 [macOS 应用迁移](rust-single-binary.md#阶段-12-macos-执行顺序)**。先验证已安装的独立恢复，再迁移前台 `accept`、`takeover` 和旧守卫。保留旧版显式恢复窗口，分开记录离线回归和实机验收。
   Linux 当前布局已完成运行时迁移，Windows 安装入口和计划任务后续推进。范围见[应用架构与迁移范围](rust-single-binary.md#应用架构与迁移范围)。
   [桌面与面板迁移](rust-single-binary.md#前端迁移与验收)随产品阶段推进。

## 待验收与实现

- [Linux 连续采集和故障恢复验收](mvp.md#验证与尚未完成的验收)
- **监控采集性能评估（独立后续工作）**：先在隔离状态目录和获授权的 Linux 主机记录
  本机观察、各主动探测、整轮采样、SQLite 写入/保留清理、面板读取耗时及锁等待。
  对照不同探测数、超时、数据库规模和 24 小时连续运行证据，再决定并行探测、清理降频
  或存储模式优化；不改变当前事件确认顺序、保留上限和样本新鲜度契约。详见
  [采集性能验收](mvp.md#采集性能验收)。
- [macOS 实验接管的后续实机验收](macos-mihomo-tailscale.md#后续实机验收)：Tailscale 自行上线后，
  一次性授权触发的开机接管已在一台 Apple Silicon Mac 实测通过；手动停止后恢复原网
  。仍需验证 NMD 主动连接 Tailscale、接管期间原生 IPv6、睡眠唤醒和过夜稳定性。
  用[只读证据工具](macos-resident-evidence.md)分别核对连接、接管和恢复。
- [Clash Verge Rev 配置校验（规划）](platforms.md#clash-verge-rev-配置校验规划)

