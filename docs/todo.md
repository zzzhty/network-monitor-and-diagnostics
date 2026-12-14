# 运维与验收待办

当前待办链接到负责执行与验收的文档。历史观察保留在本页原有记录中。

## P1 — 进行中

1. **观察 VPS mihomo 是否再次静默挂起**。复发时对照 `nmd-vps-watchdog` 的探测和重启结果，
   再核对 客户端侧 `all_unhealthy` 时段。看门狗定义由 [VPS 安装脚本](../vps-setup.sh) 管理。
2. [全仓库移除 Python 依赖](rust-single-binary.md#全仓库移除-python-依赖)。先迁移产品，再等价替换测试、CI 与工具。
   [macOS 执行顺序与验收边界](rust-single-binary.md#阶段-12-macos-执行顺序)按采集、用户命令、特权安装和实机恢复分批推进。
   [桌面与面板迁移](rust-single-binary.md#前端迁移与验收)随产品阶段推进。

## 待验收与实现

- [Linux 连续采集和故障恢复验收](mvp.md#验证与尚未完成的验收)
- [macOS 实验接管的后续实机验收](macos-mihomo-tailscale.md#后续实机验收)
- [Clash Verge Rev 配置校验（规划）](platforms.md#clash-verge-rev-配置校验规划)

