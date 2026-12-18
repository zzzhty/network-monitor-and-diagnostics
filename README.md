# Network Monitor & Diagnostics (NMD)

Linux 网关默认让国内、私网和 Tailnet 流量直连，其余经 Tailnet 内的 VPS SOCKS5 出海。
Tailscale 登录、控制服务、DERP 和 MagicDNS 独立于 VPS 代理。

Linux 作为服务器或网关，由 NMD 部署系统 mihomo，用 TUN 接管整机流量。macOS 与 Windows 上，NMD 的定位是监控（monitor）和诊断（diagnostics）。与 Clash Verge Rev 共同使用时，流量由 Clash Verge Rev 管理。桌面端长期客户端仍在调研（具体软件调研中，待定）。分工和规划中的配置校验见 [跨平台分工](docs/platforms.md)。

Linux 可显式添加 Tailnet SOCKS5、普通路径 SOCKS5 或订阅通道。通道（Channel）管理来源，
节点（Node）表示实际出口，自动策略（Policy）引用 2–8 个按优先级排序的明确节点。
`nmd channel` 和兼容入口 `nmd source` 使用同一份私有注册表。Linux 面板可添加或重命名通道、
显式刷新订阅、编辑策略和选择已部署节点。添加、刷新、部署和选择是独立操作。
配置、测速和切换边界见 [出口通道](docs/egress-sources.md)。

[应用架构与迁移范围](docs/rust-single-binary.md#应用架构与迁移范围)说明 Rust 核心、回环面板和桌面壳的分工。Linux 当前布局的应用运行时无需 Python。迁移重点是 macOS 前台接管，测试和工具可继续使用 Python。

## macOS 实验性只读诊断

普通命令要求匹配当前提交的 Rust 产物。缺失、错版或权限不安全时，入口会提示重新构建。用 `cargo build --locked --manifest-path apps/nmd/Cargo.toml` 构建后，采集、快照和浏览器面板可独立运行。普通用户也可直接运行 Rust 版 `onboard`、`macos preflight` 和 `macos geodata ensure`。管理安装中的桌面壳管理命令和 `nmd update --check` 也已迁到 Rust。从[已校验的 macOS 发布版](docs/macos.md#1-管理安装)可直接安装个人管理器和更新指定检出。常驻守护管理和重载已接入 Rust。[独立恢复](docs/macos.md#独立恢复)使用受信的已安装 Rust 程序。发布构建、历史布局、前台实验和旧版显式恢复工具仍需 Python 3.9+，详见 [macOS 迁移进度](docs/rust-single-binary.md#阶段-12-macos-执行顺序)。下面仅查看合成数据，采集和实验性接管都需要另行启动。可选的用户级桌面壳安装为 `~/Applications/NMD.app`。

```bash
cd ~/Projects/network-monitor-and-diagnostics
./nmd machine capabilities
./nmd monitor status --dry-run   # 临时合成快照 JSON；不运行真实采集或 HTTP 服务
./nmd gui --dry-run --port 8765  # 前台只读面板，浏览器访问 http://127.0.0.1:8765/
```

`--dry-run` 只使用自动清理的临时数据库；页面明确标记模拟样本，不读取真实出口来源或网络工具配置。
普通面板可在「设置与帮助」编辑用户的 `monitor.json`。本机前台采样用 `nmd monitor run`，
可选的常驻守护负责监督后台采集并提供面板。使用方式见 [macOS 使用说明](docs/macos.md)。
单次前台接管和常驻守护接管均须显式选用。新机器配置常驻守护从 `nmd onboard` 开始，
需要已安装的官方 Tailscale。默认 Rust 构建不切网，管理员可显式启用 [Rust 常驻接管](docs/macos.md#rust-常驻接管)。接管与回退细节见 [macOS 共存实验](docs/macos-mihomo-tailscale.md)。

## Windows 本机采集

Windows 可以在当前用户下安装本机采集和诊断，不部署 mihomo、Tailscale 或 VPS，也不改系统网络。
后台用当前用户的计划任务，仅在该用户登录期间运行。安装登记任务，`nmd monitor enable`
添加登录触发，`nmd monitor start` 立即启动采集。安装和核对命令见
[Windows 使用说明](docs/windows.md)。

智能应用控制（Smart App Control）会拦截 uv 生成的 `python.exe` 跳板，包括
`%USERPROFILE%\.local\bin\python.exe` 和 `uv venv` 建出的 `.venv\Scripts\python.exe`。
安装脚本不会调用 `uv venv`。需要虚拟环境时，用已经能运行的 python：

```powershell
python -m venv --without-pip .venv
```

之后 `uv pip install`、`uv sync` 或 `uv run` 会复用这个环境。采集器只用标准库，安装本身不建虚拟环境。

## 安装范围与目录分工

下表适用于 Linux。开发源码与日常管理安装是独立的 Git checkout；安装后可移动开发仓库，不能直接移动
管理安装。产品名称为 Network Monitor & Diagnostics，简称 NMD；唯一命令入口为 `nmd`。
GitHub 仓库为 `zzzhty/network-monitor-and-diagnostics`。

| 位置 | 默认个人安装（user） | 显式系统安装（system） |
|---|---|---|
| 管理代码 | `~/.nmd`，当前用户拥有 | `/opt/nmd`，root 拥有 |
| 命令链接 | `~/.local/bin/nmd` | `/usr/local/bin/nmd` |
| 监控配置 | `~/.config/nmd/monitor.json` | `/etc/nmd/monitor.json` |
| 私有出口来源 | `~/.config/nmd/egress/sources.json` | `/etc/nmd/egress/sources.json` |
| 诊断状态 | `~/.local/state/nmd-monitor` | `/var/lib/nmd-monitor` |
| monitor 单元 | `~/.config/systemd/user/nmd-monitor.service` | `/etc/systemd/system/nmd-monitor.service` |
| 采集身份 | 当前用户 | 专用非 root 账户 `nmd-monitor` |

个人安装遵循绝对的 `XDG_CONFIG_HOME` / `XDG_STATE_HOME`；配置和状态路径在安装时记录。
系统安装位置固定，代码与父目录不能由普通用户写入。系统 mihomo 的 `/usr/bin/mihomo`、
`/etc/mihomo` 和 tailscaled 不属于 monitor 安装范围，也不会随 monitor 卸载而删除。

## 安装监控

Linux 监控使用 Bash、Git、systemd 和与目标提交匹配的 Rust 发布产物。目标机器无需 Python 或 Cargo。个人服务还需要可用的 systemd 用户会话。
不要求先部署 mihomo、登录 Tailscale 或配置网络。私有仓库访问需要已有 Git 认证；
个人安装使用 GitHub CLI 时可先完成 `gh auth login` 和 `gh auth setup-git`。

先在构建机的干净检出中[准备发布产物](#linux-rust-cli)，或将可信的同版本产物放到目标检出的 `apps/nmd/target/release/nmd`。个人安装与系统安装任选一种。系统安装还需由管理员单独部署[受信程序](runbook.md#linux-管理员程序)。

```bash
./install.sh                    # 默认个人安装，不加 sudo
sudo ./install.sh --system      # 显式系统安装，需管理员权限
```

两种安装都会独立克隆远端 `main`、安装命令链接、本地采样配置与 monitor 单元。
安装不会启动、启用或重启采集器，不会启用用户 lingering，不会下载代理资产、部署
mihomo、修改 DNS/路由/TUN/Tailscale 或执行网络验收。Git 克隆仍会访问远端仓库。
已有配置与诊断历史保留。首次个人安装后，如当前终端未包含命令目录，按输出设置 PATH
或打开新终端。系统安装的 Git 认证必须在管理员执行上下文可用，不要把访问令牌写入地址。

个人也可使用已认证的 GitHub CLI 流式安装。先准备可信、可执行且与远端 main 对应的发布文件，用绝对路径指定。

```bash
set -o pipefail
export NMD_LINUX_BINARY="$HOME/Downloads/nmd"
gh api repos/zzzhty/network-monitor-and-diagnostics/contents/install.sh --jq .content | base64 --decode | bash
```

私有仓库不使用匿名 Raw 下载链接。SSH 用户可设置
`NMD_REPOSITORY=git@github.com:zzzhty/network-monitor-and-diagnostics.git`。
`--manager-only` 仅安装管理代码与命令，稍后用 `nmd install` 或 `nmd monitor install`
安装 monitor 单元。个人安装可用 `--home PATH` / `--bin-dir PATH` 改变代码和命令位置；
它们不改变已记录的配置与状态路径。系统安装不接受自定义代码或命令目录。
运行 `./install.sh --help` 查看选项。已有安装不会被普通初始化调用自动拉取更新。

### Linux Rust CLI

构建机需要 Rust 工具链、C 编译器和 CMake。制作可跨检出安装的 release 还要用 Python 3 检查仓库中保留的旧脚本。构建前确保源码检出干净且提交与安装目标的 `origin/main` 一致。日常开发可使用 `./scripts/build-nmd.sh --debug`。

```bash
./scripts/build-nmd.sh
./nmd version --build
git rev-parse HEAD
```

构建脚本校验权限、提交和语法，通过后才发布新文件。提交标记用于核对版本，不能验证来源。开发中的改动不会改变提交标记。缺失、过期或权限不安全的产物会使当前 Linux 入口停止，详见[运行形态](docs/rust-single-binary.md#当前运行形态)。

有新提交时，从带有**目标版本发布产物**的源码检出运行 `./nmd update --home "$HOME/.nmd"`。自定义目录请替换路径。旧版本的 `nmd update` 无法为新提交提供产物时会拒绝快进。修复旧服务单元用 `nmd monitor install`，让运行中的采集器载入新代码用 `nmd monitor restart`。两步都不部署网络。

## 日常使用

以下以个人安装为例。系统安装的管理操作用 `sudo /opt/nmd/nmd ...`，由 root 管理代码
和单元；不要给个人安装命令加 sudo，也不能靠 sudo 将个人安装变成系统安装。

```bash
nmd version
nmd update --check          # fetch main 并查看更新，不切换版本
./nmd update --home "$HOME/.nmd"  # 从备好目标版本的源码检出执行，只更新代码
nmd install                 # 安装/修复已记录 scope 的 monitor 单元，不启动
nmd monitor start           # 只启动采集器
nmd monitor stop
nmd monitor restart
nmd monitor enable          # 仅启用，既不启动也不配置 lingering
nmd monitor disable         # 仅取消启用，不停止正在运行的采集器
nmd monitor service-status  # systemd 服务状态
nmd monitor logs
nmd monitor status          # 读取诊断快照，与 service-status 不同
nmd gui                     # 个人模式 GUI，默认 127.0.0.1:8765，含出口节点页
# 需要卸载时二选一：
nmd monitor uninstall       # 停止、取消启用并移除本安装的 monitor 单元
nmd uninstall               # 卸载 monitor 及所属 nmd 链接；保留代码、配置、历史
```

所有 monitor 服务操作使用安装时记录的 scope，不根据当前是否使用 sudo 来猜测。
个人服务依赖用户 systemd 会话；启用服务不等于退出登录后持续运行，也不保证登录前启动。
需要系统级持续采集时选择显式系统安装。更新后如需采集器加载新代码，另行执行
`nmd monitor restart`。GUI 与采集器独立，关闭 GUI 不停止采集。

系统诊断数据只允许 `nmd-monitor` UID 读取；管理员可运行：

```bash
sudo -u nmd-monitor /opt/nmd/nmd monitor status
sudo -u nmd-monitor /opt/nmd/nmd gui
```

不要为了 GUI 放宽状态目录权限；需要个人账户直接读取时使用个人安装。
更新拒绝未提交修改、分叉历史和陌生命令覆盖，不执行强制 reset。

## 显式网络管理（与 monitor 分开）

下列示例适用于 Linux。顶层 `nmd start` 启动系统 mihomo，采集器由 `nmd monitor start` 启动。
运行前需满足 Ubuntu/systemd-resolved、已登录的 Tailscale、curl、系统权限与 VPS 配置等
原有条件。涉及提权的渲染与 Tailscale 检查还依赖[管理员程序](runbook.md#linux-管理员程序)。这些命令会影响真实网络，安装 scope 不会把它们变成用户级网络服务。

```bash
nmd onboard          # 交互终端逐项填写。端口直接回车是 1080。确认前不下载、不写配置。
                     # 非终端会立刻失败。nmd onboard --interactive 是同一引导
nmd onboard --server ADDR --port 1080
                     # 非交互。Tailscale 不在时停止（仓库没有安装器）。
                     # mihomo 不在 /usr/bin/mihomo 时只跑 fetch-assets.sh 下载 deb，
                     # 不 dpkg、不 setup、不 apply；二进制仍不可执行则不写端点文件
nmd status           # 安装 scope、版本、网络待应用状态及服务/Tailscale/DNS/路由
nmd apply            # 对已有核心部署当前配置并验证；refresh 为同义命令
nmd check            # 校验网络配置
nmd verify           # 主动联网检查 Tailscale 和分流
nmd start            # 以下顶层启停命令仍针对 mihomo
nmd stop
nmd restart
nmd enable
nmd disable
nmd logs
nmd test-stop        # 临时停 mihomo 验证 Tailscale，结束时恢复原运行状态
```

`nmd onboard` 在 Linux 上把 `NMD_VPS_TS_IP` 写到当前用户的端点文件（已记录的 `configDir/nmd-local.env`，否则是 `~/.config/nmd/nmd-local.env`），不写 `/etc/mihomo/nmd-local.env`，也不填文档占位的公网地址。端口只能是现有路径里的 1080，地址只能是 Tailnet 的 IPv4。交互询问里的代理名会核对，但不会写入这个文件。它不执行 `apply`。无参数只在交互终端里询问；管道或脚本里请带 `--server` 和 `--port`，或使用 `--inputs`。macOS 上的同名命令见 [docs/macos.md](docs/macos.md)，不下载 Tailscale。

`nmd update` 不再隐式部署网络，即使显示待应用也不会自动重试 apply。
快进失败时当前版本不变，`pendingApply` 恢复为更新前的值（原先未设置则仍不设置），不会把未改变的修订标成待应用。
macOS 也把 `apply` / `refresh` 和 `status` 放在顶层。已安装常驻守护时，`apply` 在准备和预检
成功后重载 root 管理器，可能回退正在进行的接管。`status` 读取版本记录和 root 套接字状态。
具体影响与开机策略见 [macOS 使用说明](docs/macos.md)。
Linux 上 `nmd status` 的“待应用”表示当前代码尚未完成显式网络部署，不表示 monitor 安装失败；
只使用诊断时无需为了清除该状态而运行 apply。网络部署失败后，修复问题并显式重试
`nmd apply`。个人安装的显式网络操作仍可能通过 sudo 执行该 checkout 中的辅助脚本，
必须信任整个 checkout；scope 不改变网络操作的系统权限。系统安装与更新检查整个
checkout 及其祖先为 root 所有、不可由其他用户写入且无符号链接。

Linux 个人安装也可在「出口节点」页使用「应用配置」或「应用并切换」。系统管理员授权窗口由
本机 polkit 提供，部署与终端 `nmd apply` 共用流程。前置条件见 [从面板应用配置](docs/egress-sources.md#从面板应用配置)。

Linux 本机和 VPS 都可用 `nmd mihomo-update` 升级核心并随后更新地理数据，或用 `nmd geo-update`
单独更新地理数据。VPS 的 `/usr/local/bin/nmd` 由该机器上的 `vps-setup.sh` 安装，只提供这两项更新。
版本、校验和恢复边界见 [mihomo 核心更新](runbook.md#mihomo-核心更新)。

使用旧单 VPS 模式时，先在 VPS 上运行完整安装，再在 Linux 本机的私有配置中填写
`NMD_VPS_TS_IP` / `NMD_VPS_PUB`。仓库内地址均为文档占位符。Linux 上的 NMD 不会设置或清除
Tailscale exit node。启用分流前先在 Tailscale 中取消选择。端点和部署步骤见[运维手册](runbook.md#旧-vps-端点的本机配置)。

多来源模式下，`nmd apply` 成功后用 `nmd source status` 核对实际节点和期望节点。
两者一致且符合预期时，无需再切换。需要更换已部署节点时，先用 `nmd source nodes` 查看 ID，
再按[出口通道](docs/egress-sources.md#最小操作闭环)显式选择。手动选择会暂停已启用的自动切换。


## 旧安装与 scope 迁移

没有 scope 记录的旧管理安装需要显式采纳，不能根据 sudo 或目录名自动推断。
不要调用旧版 `nmd update` 来完成首次迁移，它可能仍隐式部署网络。
在确认新版已发布到该安装的 origin/main 后，从已审阅的新版源码目录执行：

```bash
./nmd adopt --home "$HOME/.nmd" --user
./nmd update --home "$HOME/.nmd"    # 使用新版的 code-only 更新逻辑
"$HOME/.nmd/nmd" monitor install   # 仍不启动或启用
```

版本升级、旧命令链接清理和 user/system 切换步骤见 [迁移 runbook](runbook.md#旧安装与-scope-迁移)。
切换 scope 必须先卸载旧 monitor，再在目标范围全新安装，不能直接 `mv` checkout。
旧代码、配置和数据库默认保留；跨 UID 的历史数据不自动复制或放宽权限。


## 网络部署恢复与可选探测

新网关应先按 [首次部署与续接](runbook.md#首次部署与续接) 准备资产和 mihomo，再显式启动。
`nmd apply` 发现 `/etc/mihomo/.initial-deploy-pending` 时才会续接首次安装流程。
没有该标记时，`apply` 用现有核心校验和部署当前配置，并保留服务的启停状态。

`nmd verify` 不再依赖固定的个人设备、局域网网关或个人 MagicDNS 名称。
可选设备诊断单独运行，失败不会影响日常部署：

```bash
NMD_TAILNET_HOST='your-device.invalid' NMD_LAN_HOST='192.0.2.1' nmd diagnostics
```

VPS 安装先下载到私有临时目录并验证配置，随后替换并重启服务；重复运行也会加载新配置。
HTTPS SOCKS5 就绪检查最多 10 次，每次总超时 5 秒（间隔 1 秒）；下载总超时 120 秒。
验证失败返回非零并尝试恢复此前的二进制、配置、unit 和启停/自启状态。退出成功仅说明
通过该出口检查，实际公网绑定/访问控制仍应在 VPS 上人工验证。恢复失败时保留私有临时目录
中的原文件备份并打印位置，需查看系统日志并人工恢复后清理。安装器拒绝替换符号链接或
其他非普通文件，包括 masked unit，避免破坏操作员管理的配置。

离线回归测试使用临时目录、替身与回环服务。来源用例需要 [requirements-sources.txt](requirements-sources.txt) 中的依赖。

```bash
python3 scripts/check_architecture.py
./scripts/build-nmd.sh           # Linux 或 macOS，先构建 CLI
(cd apps/nmd && cargo test --locked && cargo test --locked --examples)
./tests/linux-release.sh         # 在干净的 Linux 发布检出中执行
python3 -m unittest discover -s tests -p 'test_*.py' -v
(for script in install.sh fetch-assets.sh nmd local-setup.sh vps-setup.sh; do bash -n "$script" || exit; done)
```

测试覆盖首次部署 DNS/就绪/enable/verify 失败后的重试、主动停机保留、可选诊断、
VPS 校验失败不激活、探测失败恢复以及已运行服务重启。[Rust 实网故障演练](apps/nmd/examples/live_proxy_failure.rs)单独运行，
按[运维手册](runbook.md)操作前，需要单独授权和可恢复的真实主机环境。

## 诊断与 GUI

Linux、macOS 和 Windows 的诊断均可独立于 mihomo 运行。下面的源码命令适用于 Linux 与 macOS。
Windows 的命令和计划任务见 [Windows 使用说明](docs/windows.md)。可选的 Tauri 2 桌面壳与浏览器
共用回环面板，另提供托盘和自动切换通知。前端迁移见[桌面与面板目标架构](docs/rust-single-binary.md#桌面与面板目标架构)。
Linux 和 macOS 用户可运行 `nmd desktop install` 安装桌面壳，需要 Rust 工具链。
macOS 首次安装前先运行 `./install.sh --manager-only`，无需证书，也不生成 DMG。详见[桌面壳安装指南](docs/desktop.md)。
`nmd update` 不会重装已经装好的桌面壳；macOS 上要更新菜单名或 `NMD.app` 时再跑一次
`nmd desktop install`。

```bash
# 先验证本地观测配置；不会发出主动网络探测
./nmd monitor config-check --config examples/monitor-local.json
# 前台运行；Ctrl-C 停止。网络探测必须在配置中显式添加/启用
./nmd monitor run --config examples/monitor-local.json
# 另一个终端：历史 JSON 与本地面板（默认 127.0.0.1:8765）
./nmd monitor status
./nmd gui
./nmd machine capabilities
```

面板提供概览、探测明细、事件记录和出口节点。场景配置只定义诊断目标。
采集配置、存储保留与验收边界见 [诊断与监控指南](docs/mvp.md)，故障处理见 [诊断手册](docs/diagnostics-runbook.md)。
真实主机连续 24 小时和故障演练需要单独部署验收；离线测试与 GUI 测试不构成此项证明。
后续验收入口见 [待办](docs/todo.md)。
