# Network Monitor & Diagnostics (NMD) 运维

本机分流模板为本仓库 `config.yaml`，Ubuntu 使用 systemd 和 systemd-resolved。
故障排查与出口切换的操作者决策树（按只读观察/配置保存/显式网络修改/回滚分类）见
[诊断与切换运维 Runbook](docs/diagnostics-runbook.md)。
可选[多出口来源管理](docs/egress-sources.md)在已记录 scope 的 configDir/egress 中保留
私有来源与缓存。订阅只导入节点。Linux 面板可添加或重命名通道、显式刷新订阅、切换出口、
单节点测速及编辑自动策略。修改连接定义、删除通道和顺序测速通过 CLI 执行。Linux 个人安装
可通过 [图形授权](docs/egress-sources.md#从面板应用配置) 发起部署。
未启用来源时，兼容原来的 VPS SOCKS5 `203.0.113.20:1080` 与 `NMD_VPS_PUB` 注入。

## 管理安装与 monitor 范围

源码仓库通常位于 `~/Projects/network-monitor-and-diagnostics`，日常管理使用安装器独立
克隆的 checkout。安装前按 [Linux Rust CLI](docs/linux.md#linux-rust-cli) 备好目标版本的产物。唯一入口是 `nmd`；安装 scope 写入安装凭据，后续命令不会根据 sudo 猜测。

| 项目 | user（默认） | system（显式） |
|---|---|---|
| 安装命令 | `./install.sh` | `sudo ./install.sh --system` |
| 管理代码 / 所有者 | `~/.nmd` / 当前用户 | `/opt/nmd` / root |
| 命令链接 | `~/.local/bin/nmd` | `/usr/local/bin/nmd` |
| 监控配置 | `~/.config/nmd/monitor.json` | `/etc/nmd/monitor.json` |
| 诊断状态 / 采集身份 | `~/.local/state/nmd-monitor` / 当前用户 | `/var/lib/nmd-monitor` / `nmd-monitor` |
| systemd 单元 | `~/.config/systemd/user/nmd-monitor.service` | `/etc/systemd/system/nmd-monitor.service` |
| systemd 目标 | 用户 `default.target` | 系统 `multi-user.target` |

个人配置与状态默认值遵循绝对 XDG 路径，实际路径在安装时记录。`--home` 和 `--bin-dir`
仅供个人安装指定代码与命令位置；系统位置固定，不支持个人可写代码。system 采集器使用
专用非 root、不可交互登录的 `nmd-monitor` 账户，管理员负责代码和单元。

普通 bootstrap 和 `nmd install` / `nmd monitor install` 只安装本地监控配置及单元，
保留已有配置，不下载代理资产、不部署 mihomo、不改 DNS/路由/TUN/Tailscale、不做网络
验收，也不会 start、enable、restart 或启用 lingering。Git 克隆/fetch 仍需访问仓库。
`--manager-only` 暂不安装 monitor 单元。已有安装不会被普通 bootstrap 自动更新。
Git 认证由执行安装/更新的账户现有配置负责，不把令牌写入仓库地址；系统安装需管理员
上下文具备私有仓库访问权限。个人管理命令不加 sudo；系统管理使用绝对入口
`sudo /opt/nmd/nmd ...`，避免 PATH 同时存在两个安装时选错范围。

### Linux 管理员程序

系统安装和提权后的部署渲染、Tailscale 检查只认 `/usr/local/libexec/nmd`。个人监控和只读源码诊断不需要它。管理员要通过受信渠道取得适配本机的发布文件，核对来源和版本，再用管理员控制的文件部署。不要以 root 运行用户仓库里的构建产物。示例假设管理员已把核验过的文件放入 `/root/releases/nmd`，目标目录由 root 独占写入。

```bash
sudo install -d -o root -g root -m 0755 /usr/local/libexec
sudo install -o root -g root -m 0755 /root/releases/nmd /usr/local/libexec/nmd
sudo /usr/local/libexec/nmd version --build
```

路径的每一层都必须由 root 拥有，不能包含符号链接，也不能对组或其他用户开放写权限。文件必须可执行且没有其他硬链接。系统升级前先准备目标提交的管理员程序。此路径不属于个人安装，卸载个人 monitor 不会删除它。

### monitor 生命周期

```bash
nmd install                 # 与 nmd monitor install 相同，不自动启动
nmd monitor start
nmd monitor stop
nmd monitor restart
nmd monitor enable          # 不启动，不启用 lingering
nmd monitor disable         # 不停止
nmd monitor service-status  # systemd 状态，不是诊断快照
nmd monitor logs
nmd monitor status          # 本账户的诊断快照
nmd gui
```

以上为个人模式示例；系统模式的单元管理用 `sudo /opt/nmd/nmd monitor ...`。
个人单元依赖可用的用户 systemd 会话，enable 不保证登出后继续运行或登录前启动。
需要系统级持续运行时应显式选择 system。安装不会替你决定 start、enable 或 lingering。
两种单元均无 mihomo 的 Requires / PartOf 依赖，关闭 mihomo 或 GUI 不停止采集器。

状态目录必须由采集账户独占，不允许为了方便读取而改成共享目录。系统快照和 GUI 由
同一服务 UID 运行，例如 `sudo -u nmd-monitor /opt/nmd/nmd gui` 与
`sudo -u nmd-monitor /opt/nmd/nmd monitor status`；不要以 root 或个人账户读取系统数据库。
系统 GUI 只读安装凭据，不需要把 root 的 Git checkout 设为服务账户可写。

`nmd monitor uninstall` 停止、取消启用并删除确属此安装的 monitor 单元；
`nmd uninstall` 另外只移除确实指向此 checkout 的 `nmd` 符号链接。二者都保留代码、
配置、诊断历史与系统服务账户，不删除或更改 mihomo / tailscaled。陌生链接、其他安装的
单元或不安全权限应先人工检查，不能强制覆盖。安装与卸载不会主动删除旧诊断数据库。

## 旧安装与 scope 迁移

旧管理安装没有 scope 时必须显式采纳；仅记录范围和默认配置/状态位置，不搬迁、不改
所有权、不修改网络。旧版本可能没有 adopt 命令，先确认新版已发布到该安装的
origin/main，再从已审阅的新版源码目录执行：

```bash
./nmd adopt --home "$HOME/.nmd" --user
./nmd update --home "$HOME/.nmd"
"$HOME/.nmd/nmd" monitor install
```

第二步使用当前新版实现进行 code-only 校验和快进，不调用旧安装的 update 入口。
第三步安装监控单元，但仍不启动/启用。若远端未发布新版，先等待发布，不能假定 adoption
已经替换旧代码；若存在未提交修改或分叉，保存并处理后再继续，不强制 reset。

原有安装凭据中的 home 必须与当前路径一致，操作账户必须是 checkout 的所有者。
`--system` 仅接受 root 所有的 `/opt/nmd`，不能把家目录 checkout 直接改为系统模式。
旧 `nmd update` 可能仍会隐式 apply，不要用它完成这一步升级。
确实位于 `/opt/nmd` 的旧 root 安装需管理员用新版[管理员程序](#linux-管理员程序)执行
`sudo /usr/local/libexec/nmd adopt --home /opt/nmd --system`、`sudo /usr/local/libexec/nmd update --home /opt/nmd`，
然后 `sudo /opt/nmd/nmd monitor install`；这不是将旧个人目录转换为系统安装的办法。

旧命名安装的 `--migrate-from` 选项已随 mh 一代彻底清理而退役。安装不再接管或删除
任何 `mh` / `mihomoctl` 链接；如果机器上仍残留指向旧目录的命令链接，先手动确认并
删除它们再安装——`bin/nmd` 若是指向旧 checkout 的链接，安装会按“路径已被占用”拒绝。

切换 user/system 使用人工明确的顺序：

1. 确认旧范围、代码和数据位置，备份配置与历史；旧版本必要时先完成显式采纳和代码升级。
2. 以旧安装的所有者通过绝对入口执行 `nmd uninstall`，停止、取消启用并卸载旧 monitor
   及所属命令链接。配置、数据库和 checkout 保留，mihomo / tailscaled 不受影响。
3. 从新版源码在目标范围全新安装：个人用 `./install.sh`，系统用 `sudo ./install.sh --system`。
   保留旧 checkout，不能直接 `mv`，因为安装凭据和单元记录绝对路径，状态绑定采集 UID。
4. 审阅目标安装的配置与探测目标；默认从空的私有状态目录开始。不要盲目复制不同 UID
   的 SQLite 数据库、锁文件，或递归 chown/chmod 旧数据来绕过校验。历史转移需在采集器
   停止后单独审核、备份并确认目标账户和安全权限，系统不会自动迁移。
5. 显式 `nmd monitor start`，按需要另行 `nmd monitor enable`；检查
   `nmd monitor service-status`、同 UID 的诊断快照及 GUI。
   确认目标安装正常前保留旧数据。验收只证明实际检查到的项目，不代替真实长期运行证据。

如果目标路径已有其他安装，不覆盖它；先检查它的凭据、所有者和数据，再决定处理方式。

## 显式系统网络管理

scope 只决定 NMD monitor 的安装与服务范围，顶层 start / stop / restart / enable /
disable / logs 仍针对系统 mihomo，不能用它们代替 `monitor ...`。网络操作仍依赖
Ubuntu/systemd-resolved、Tailscale、VPS 与系统权限。个人安装显式执行 apply/start 等
网络命令时，旧辅助脚本仍会请求 sudo 并以系统权限运行该用户 checkout 内的代码；这是
对整个 checkout 的信任，不能把代码留给不可信进程或其他账户修改。拒绝 sudo 时停止
对应系统操作，不影响已经安装的独立 monitor。系统安装和更新则检查整个 checkout 与
祖先均由 root 拥有、不可由组/其他用户写入，拒绝符号链接。

这些检查不把用户级 monitor 变成用户级网络控制，也不免除管理员审阅网络脚本和配置。
纯诊断使用无需调用 apply/start 等顶层网络操作。

### 旧 VPS 端点的本机配置

本节仅适用于没有来源注册表的旧单 VPS 模式。多来源仍按当前 selector 和来源的可选
`expected_egress_ip` 验收。来源模式不会读取本机旧 VPS 覆盖值。Linux 上的 NMD 保留
Tailscale 的 exit node 设置，启用分流前请在 Tailscale 中取消选择。

仓库里的 SOCKS5 服务地址 `203.0.113.20` 和公网出口 `203.0.113.10` 均为文档占位符，
不能作为部署目标。把 `examples/nmd-local.env.example` 复制到 checkout 外的私有位置，
用自己的地址填写 `NMD_VPS_TS_IP` 与 `NMD_VPS_PUB`，再由管理员保存到
`/etc/mihomo/nmd-local.env`。文件需让该安装的操作账户可读：个人安装可由该账户
拥有并设为 0600，系统安装可用 root:root、0600；管理员也能读取该文件。
也可通过同名环境变量配置；文件可读时以文件为准。非 root 的 verify 可使用仅当前账户可读的
`NMD_LOCAL_ENV` 文件或显式变量；经过
sudo 时以该私有文件为准，不能假定 sudo 保留环境变量。部署不会改写这份本机数据。`nmd onboard` 也不会写 `/etc/mihomo/nmd-local.env`。它把 Tailnet 的 IPv4 记到当前用户自己的 `nmd-local.env`（已记录的 configDir，否则 `~/.config/nmd`），端口固定 1080。在交互终端里可以不带参数运行：地址必填，端口直接回车是 1080，确认之前不下载、不写文件；直接回车、EOF 或 Ctrl-C 退出。不是交互终端时不带参数会立刻失败。脚本使用 `nmd onboard --server ADDR --port 1080` 或 `--inputs FILE`。官方 Tailscale 不在 `/usr/bin/tailscale` 或 `/usr/local/bin/tailscale` 时，命令在下载之前停止；这个仓库没有 Tailscale 安装器。mihomo 不在 `/usr/bin/mihomo` 时，它只运行现有的 `fetch-assets.sh` 把 deb 下载到 checkout，不执行 `dpkg`、`setup` 或 `apply`，也不改 DNS、路由或代理。deb 落地之后二进制仍不可执行，则不写端点文件。已有文件里的 `NMD_VPS_PUB` 若仍是文档前缀（`192.0.2.`、`198.51.100.`、`203.0.113.`），同样在下载之前停止，不改写该文件。

文件只接受这两个变量的字面 IPv4 赋值（可带单/双引号）、空行和独立注释，不执行
shell、export、变量替换或命令替换。旧 VPS 的部署、`verify` 和 `test-stop`
在地址未填写时会在 sudo、探测或系统变更之前失败。`status` 仍只读，未配置时跳过
旧 VPS 的目标路由查询；帮助、停止和已部署服务的启停边界不因此改变。

部署/源配置校验会把两个占位值替换成私有配置中的值；缺少对应占位字段时拒绝生成
未注入的配置。文档中的手工来源模板同样需要先填写自己的 Tailnet 地址。真实配置、
来源、缓存和运维事故记录不应提交到 Git。更新当前文件不会清除旧 commit、PR diff、
Actions 日志或产物中的旧值；公开前需要单独处理这些表面。

| 命令 | 行为 |
|---|---|
| `onboard` | 记下 Tailnet IPv4。无参数只在交互终端询问，确认前不下载不写。不安装 Tailscale；mihomo 缺失时只下载 deb，不 dpkg、不 apply、不写 /etc |
| `install` / `monitor install` | 安装当前 scope 的 monitor 单元，不自动启动/启用，不部署网络 |
| `update --check` | fetch origin/main，显示更新；不改 checkout 或运行配置 |
| `update` | 拒绝脏目录/分叉 → fetch → 临时候选代码语法校验 → Git 快进；不下载资产、不 apply、不重启 |
| `apply` / `refresh` | 补齐 checkout 资产，用现有核心部署配置和 DNS，再运行 `verify`。续接已有首次部署标记时会完成启动和自启 |
| `mihomo-update` / `geo-update` | 前者校验并替换核心，成功后接着更新地理数据。后者单独校验并替换地理数据。见 [mihomo 核心更新](#mihomo-核心更新) |
| `version` | 管理安装的完整 Git 提交号 |
| `status` | 安装 scope、目录、远端、提交、网络待应用状态及服务/Tailscale/DNS/路由 |
| `install-cli` | 修复已记录安装的命令链接；个人范围按需注册 PATH |
| `check` | 在临时目录校验网络配置和 geodata，不改运行配置 |
| `verify` | 主动检查真实 DNS、登录/控制 HTTPS、MagicDNS、尾网、直连路由、出口和 fake-ip；出口探测有界重试 |
| `start` / `restart` | 校验已部署配置后启动/重启 mihomo；不切换 exit node 或自启 |
| `stop` | 停止 mihomo、清 DNS 缓存并确认 TUN 消失；保留 Tailscale |
| `enable` / `disable` | 仅更改 mihomo 开机自启 |
| `logs` | 旧单 VPS 模式显示最近 50 条 mihomo 日志。来源模式用 `nmd source status` 查看脱敏状态 |
| `setup` | 无运行配置时用 checkout 里的资产安装核心和部署配置。采集单元由 `nmd monitor install` 管理 |
| `test-stop` | 临时停止 mihomo 检查 Tailscale，退出时尝试恢复原状态 |
| `uninstall` | 卸载 monitor 及所属命令链接，保留代码/配置/历史和 mihomo/tailscaled |

### 对端路径的验收边界

`peer_probe` 仅按当前 `tailscale ping` 是否收到 pong 报告可达，输出会区分直连和
DERP 中继。收到 pong 不代表已建立直连，也不保证延迟或业务可用性。中继问题需要在
有权操作的两端自行排查；真实主机标识、地区、延迟和故障时间应留在私有运维记录中。

## 更新状态与失败续接

Git 是版本记录；安装 checkout 的 `.git/config` 中 `nmd` 段记录 home、scope、命令目录、
配置/状态目录，以及上次成功网络部署提交与 `pendingApply`。无需手改凭据。安装/更新
操作有互斥锁，不并发切换 checkout 或部署配置；路径与所有权检查不是自动迁移工具。

先运行 `nmd update --check` 查看目标提交。个人升级从带目标发布产物的独立检出执行 `./nmd update --home "$HOME/.nmd"`。确认安装路径与当前分支，保留原有配置、数据库和安装记录。候选代码、发布产物或目录权限检查失败时不切换版本。Git 合并失败会恢复原入口和原来的待应用标记。若进程异常中断导致入口版本不匹配，核对安装目录与目标提交后，重新从同一份已验证的目标产物执行上述命令。无法快进或工作树有改动时先调查，禁止自动重置。

代码快进后标记待网络应用，但不会
自动下载资产、执行网络校验或触碰任何服务。已有采集器需显式 `nmd monitor restart`
才能加载新进程中的代码；需要刷新 monitor 单元时显式运行 `nmd monitor install`。
安装和代码更新都不会自动启动或重启采集器。

`pendingApply` 只对应旧网络部署，不能解释成 monitor 尚未安装或采集失败。纯监控使用
可以一直不 apply。显式 `nmd apply` 的 sudo、服务或验证失败会保留待应用状态；修复问题
后再次显式 `nmd apply`。重复 `nmd update` 不会重试网络部署，已经最新时也不重启服务。

更新拒绝覆盖管理克隆的未提交修改；开发工作保存在源码仓库并推送，再从管理命令更新。
误改管理安装时先检查和保存修改，不要盲目 reset。更新只跟随本项目 main。`nmd update`
不下载、不更换 mihomo。

### mihomo 核心更新

Linux 本机和 VPS 默认取 MetaCubeX/mihomo 的 GitHub Releases `latest`。要指定某次使用的
`vX.Y.Z` 标签，在实际下载进程的环境中设置 `NMD_MIHOMO_VERSION`。经过 `sudo` 时应确认变量
传到提权后的进程。地理数据取 `meta-rules-dat` 的 `latest`。macOS 实验路径使用独立固定版本的
Darwin 二进制，见 [macOS 使用说明](docs/macos.md#新机器实验性常驻守护)。

| 目的 | 入口与效果 |
| --- | --- |
| 部署当前配置 | Linux 本机 `nmd apply` 使用 checkout 里的 `geoip.metadb` 与 `GeoSite.dat` 覆盖部署目录中的副本，并保留已有核心。资产缺失时由 `fetch-assets.sh` 下载 deb 与两份数据；此下载流程没有 SHA-256 校验 |
| 升级核心和地理数据 | `nmd mihomo-update` 先按发布资产的 SHA-256 校验官方 gz，再替换核心。核心阶段成功后自动执行地理数据更新。Linux 本机使用不带 `-v3` 后缀的 `mihomo-linux-<arch>-<tag>.gz`，路径为 `/usr/bin/mihomo`。VPS 使用 `/usr/local/bin/mihomo`，amd64 且 CPU 有 avx2 时选 `-v3` |
| 仅更新地理数据 | `nmd geo-update` 按发布附带的 `.sha256sum` 校验 `geoip.metadb` 与 `geosite.dat`，分别安装为 `/etc/mihomo/geoip.metadb` 与 `/etc/mihomo/GeoSite.dat` |

两个命令会在终端按文件显示下载进度，并提示校验与安装阶段。重定向标准错误时，进度以普通阶段日志呈现。

两个更新命令都需要系统权限。每一阶段在下载和校验通过后才停止正在运行的 mihomo，替换文件，
然后重启服务。原先停止的服务保持停止。替换后启动失败时，脚本尽力恢复该阶段已有的文件并再尝试
启动。核心已更新而地理数据阶段失败时，整条命令返回失败，核心保留新版本；修复报错后可单独重试
`nmd geo-update`。两条更新命令写入系统目录，后续 `nmd apply` 仍会从 checkout 复制地理数据。

VPS 安装在该机器上执行。运行仓库的 `vps-setup.sh` 完成部署后，`sudo vps-setup` 仍用于完整安装，
包括重写 1080 配置及看门狗。它还安装 `/usr/local/bin/nmd`，供 `sudo nmd mihomo-update` 和
`sudo nmd geo-update` 使用。旧安装的 `sudo vps-setup geo` 仍是地理数据更新入口。Linux 本机的
管理命令只作用于本机，VPS 的升级需登录该 VPS 执行。

以下系统文件只属于显式网络部署，不由 monitor install / uninstall 管理：

| 系统文件 | 来源/用途 |
|---|---|
| `/etc/mihomo/config.yaml` | 管理安装里的 config.yaml |
| `/etc/mihomo/config.yaml.previous` | 上次 apply 前的配置 |
| `/etc/mihomo/geoip.metadb`, `GeoSite.dat` | 管理安装下载的资产 |
| `/etc/systemd/system/mihomo.service.d/10-tailscale.conf` | 启动前校验、退出后清 DNS 缓存 |
| `/etc/systemd/resolved.conf.d/mihomo-tailscale.conf` | 独立 Tailscale 公网域 DNS |
| `/etc/mihomo/nmd-local.env` | 本机真实 VPS 端点（NMD_VPS_TS_IP / NMD_VPS_PUB）；不由部署改写 |

旧的 `tailnet-search.conf` 会移为 `.previous`，搜索域由 tailscaled 维护。
部署会重启 resolved，不会注销或重启 tailscaled。系统部署不是跨服务事务，中途失败
会停止后续步骤并保留现场，不自动切换 exit node 或恢复旧的不安全配置。

## 避免 Tailscale 与 VPS 循环依赖

1. Tailscale 的 5210–5270 规则先于 mihomo 的 9000 规则执行。带 `0x80000`
   标记的 tailscaled 传输走主路由表；尾网互访走表 52；mihomo 使用表 2022。
2. `100.64.0.0/10`、尾网 IPv6、VPS 公网端点排除 TUN；VPS SOCKS5 显式绑定 tailscale0。
3. `tailscale.com` / `tailscale.io` 不返回 fake-ip，且优先 DIRECT。进程规则也让
   `tailscaled` 直连，但不把进程识别当成唯一保护。
4. resolved 的 `~tailscale.com ~tailscale.io` 比 TUN 的 `~.` 更具体；使用
   `223.5.5.5` / `119.29.29.29`。这两个 DNS IP 同时排除 TUN，避免 mihomo
   挂起时登录域名查询仍被劫持。公共 DNS 与物理网络本身必须可达。
5. 模板保留 `route-exclude-address` 和直连规则中的测试网段 `198.51.100.0/24`、
   `203.0.113.0/24` 作为文档占位。DERP IP 会变化，tailscaled 的标记路由保护其传输。
6. MagicDNS 由 tailscaled 独立管理。mihomo 停止时仍可解析尾网设备名。
   exit node 必须为空，否则停止分流后整机仍会依赖 VPS。

范围依据：[Tailscale 官方网络要求](https://tailscale.com/docs/reference/faq/firewall-ports)。
配置字段依据：[mihomo TUN](https://wiki.metacubex.one/config/inbound/tun/) 和
[DNS](https://wiki.metacubex.one/config/dns/) 文档；resolved 域路由语义见本机
`man resolved.conf` / `man systemd-resolved.service`。
若更换实际 DNS 或 VPS 地址，应核对新地址的绕行规则并重新验证。

## 故障处理与验收

Ubuntu 的 NetworkManager 使用 `connectivity-check.ubuntu.com` 检测互联网连通性，
并将请求绑定物理网卡。该域名必须返回真实 IP 并直连；fake-ip 会导致实际联网正常时
仍显示 `limited`，并使默认路由 metric 增加 20000。应用配置后可运行
`sudo nmcli networking connectivity check`，预期为 `full`；用
`nmcli -t -f STATE,CONNECTIVITY general` 和 `ip -4 route show default` 查看状态。

VPS 不可用时，海外代理流量会失败；国内直连及 Tailscale 的基础连接应独立工作。
mihomo 正常停止或崩溃时，内核会移除其非持久 TUN 设备及设备路由，resolved
随设备移除丢弃该链路 DNS。[systemd 退出钩子](systemd/mihomo-override.conf)执行
`/usr/bin/resolvectl flush-caches`。`nmd stop` 在停止服务后也会显式清理缓存，失败时返回非零。
这能清除本机旧记录，不能防止上游再次返回错误答案。策略规则可能残留，不能仅凭
规则列表判断黑洞，应检查实际 `ip route get` 和联网探测。不要清空整个路由表或防火墙。

```bash
nmd stop
nmd status
nmd verify          # 停止时跳过海外出口；Tailscale 项应通过
nmd start
```

自动恢复原启停状态的停机演练：`nmd test-stop`。
此命令不进行 logout/login，不启动浏览器 SSO，也不重启 tailscaled。
若恢复失败会返回非零并明确报告；用 status/logs 排查。
要长期保持直连，另执行 `nmd disable`。

崩溃与挂起属于不同的实机验收场景；只在本地控制台或具备备用连接时执行：

```bash
# 崩溃：包自带 Restart=on-failure，默认约 10 秒后重启
sudo systemctl kill --kill-whom=main --signal=SIGKILL mihomo
nmd verify
nmd status

# 挂起：独立 DNS/控制路由应可用；执行后必须恢复进程
sudo systemctl kill --kill-whom=main --signal=SIGSTOP mihomo
# 测试登录和尾网（verify 中海外代理测试预期失败）
nmd verify
sudo systemctl kill --kill-whom=main --signal=SIGCONT mihomo
```

进程挂起时普通代理业务依然可能卡住；这里保护的是 Tailscale 管理连接。
外网、Tailscale 官方服务、第三方身份提供商或设备认证自身故障不属于本配置能保证的范围。
浏览器旧 DNS 缓存可能需刷新；不通过注销当前设备来验证，以免影响已有远程会话。

## Linux Tailscale 断联检测与受控恢复

[独立 systemd 服务](systemd/nmd-tailscale-watch.service)默认不安装。它不改变 monitor 的权限。
进程崩溃仍由发行版的 tailscaled 单元处理，先用 `systemctl show tailscaled -p Restart` 核对。
需要本机控制台或备用管理通道才能试用恢复模式，重启 tailscaled 会中断尾网连接。

先按上文部署同版本的受信管理二进制。管理员核对单元后，将其放在
`/root/releases/nmd-tailscale-watch.service`。确认没有遗留的 recover 覆盖配置，
并确认本机有 `/usr/bin/systemctl`、`/usr/bin/tailscale` 和 `/usr/bin/ip`。先只观察。

```bash
sudo install -o root -g root -m 0644 /root/releases/nmd-tailscale-watch.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now nmd-tailscale-watch.service
sudo journalctl -u nmd-tailscale-watch.service -f
```

每 20 秒采样，慢探针串行执行。日志只记状态变化。检查主表 IPv4 默认路由和网卡载波、
Tailscale 后端和本机在线状态、tailscale0 及表 52。多来源部署按控制器当前选择读取
已部署的节点。对 Tailnet IP 还检查实际路由和 TCP 连接。公网 IP 跳过此项。
旧模板、域名节点或无法核对当前选择时记为 `target_unknown`，不确认恢复。
`ready` 只代表以上检查通过，不能证明代理认证、DNS 或业务请求成功。

在隔离机验证后，如需启用恢复，用 `sudo systemctl edit nmd-tailscale-watch.service`
写入下列覆盖并执行 `sudo systemctl restart nmd-tailscale-watch.service`。

```ini
[Service]
Environment=NMD_WATCH_MODE=recover
```

只有同一 active 实例连续三轮的 `tailscale status --json` 和 `tailscale ip -4`
都超过各自 4 秒时限，且每轮前后都看到可用的默认链路，才请求 systemd
`try-restart`。观察模式仅报告 `hung_observe_only`。主动停止、登录失效、后端报告离线、
路由或节点探测失败都不会单独触发重启。服务不改登录、Exit Node、Mihomo 或出口选择。

每次开机最多请求两次，间隔至少 10 分钟。计数保存在 `/run/nmd-tailscale-watch`，
重启观察服务不会清零。请求失败也消耗一次。超限或无法记录时报告 `restart_suppressed`。
`restart_requested` 只表示请求已提交，之后连续三次检查通过才记 `recovered`。
用 `journalctl -u tailscaled` 核对进程是否真的重启，并用 `nmd verify` 验证实际出口。
关闭恢复可将覆盖值改回 `observe` 后重启观察服务。完全停用执行
`sudo systemctl disable --now nmd-tailscale-watch.service`。

## 仓库验证

```bash
python3 scripts/check_architecture.py
./scripts/build-nmd.sh      # Linux 回归前先构建
(for script in install.sh fetch-assets.sh nmd local-setup.sh vps-setup.sh; do bash -n "$script" || exit; done)
python3 -m unittest discover -s tests -p 'test_*.py' -v
```

以上为离线检查，不运行真实系统服务或网络故障演练。下列原有网络验收需要实际 mihomo
资产与主机环境，必须另行明确授权，不是 monitor 安装或日常代码更新的一部分：

```bash
bash local-setup.sh check
cargo run --locked --manifest-path apps/nmd/Cargo.toml --example live_proxy_failure
```

最后一项在 Linux 上需要 Rust 工具链、ip、dig、timeout、curl 和 /usr/bin/mihomo。可追加 `-- 配置路径` 复验旧配置。它启动临时 mihomo 实例，关闭 TUN、更换端口，模拟一个无法连接的 VPS。
它验证四个 Tailscale 域名返回真实 IP、登录与控制服务 HTTPS 可达，并确认普通海外
请求确实失败；同时检查 NetworkManager 检测域名返回真实 IP，绑定物理网卡及通过
故障代理实例请求均能得到联网成功响应。需要物理网络能直连官方服务；不覆盖系统
DNS 集成或 TUN 崩溃清理。

生命周期测试使用临时真实 Git 仓库，覆盖源码与管理安装隔离、流式安装、更新预览、
候选代码校验/远端失败、未提交工作保护、分叉拒绝、并发锁，以及显式 apply 失败后的重试。
特权系统动作由测试替身记录；这些测试不代替实机停机、崩溃和挂起验收。
实际安装和待应用状态以 `nmd status` 为准。这里的 `nmd status` 是 Linux 的 `installation_status` 加 `local-setup.sh status`。

## 其他限制

- IPv6 仍不经代理；硬编码 IPv6 的应用可直连绕过分流。
- 普通应用旧 fake-ip 缓存可能在停止后短期失效，系统缓存会清理，应用缓存由应用管理。
- 硬编码 IP / DoH 的应用主要靠 sniffer 和 GEOIP 分流。
- VPS 1080 仅绑定尾网地址；ACL 与 VPS 部署继续由原有 `vps-setup.sh` 管理。


## 首次部署与续接

1. 新网关先准备已登录的 Tailscale、可用的出口和私有配置。旧模式按 [本机端点配置](#旧-vps-端点的本机配置)
   准备两个地址；来源模式按 [出口通道](docs/egress-sources.md#最小操作闭环) 准备并选择节点。
2. 当没有 `/etc/mihomo/config.yaml` 时，先在管理 checkout 运行 `bash ./fetch-assets.sh`，再运行
   该安装的 `nmd setup`。`setup` 在缺少 `/usr/bin/mihomo` 时安装已下载的 deb，并部署配置和 DNS。
   若系统已有配置，先确认它的归属与核心是否可执行，再使用 `nmd apply` 部署。核心缺失时须先安装核心。
3. 首次启动前，先在 Tailscale 中确认未选择 exit node。若 mihomo 尚未启动，运行 `nmd start`，
   再用 `nmd verify` 验证。按需执行 `nmd enable` 设置开机自启。
4. 已运行的 mihomo 在 `nmd apply` 成功后已完成部署与验证。多来源模式用 `nmd source status`
   检查实际选择与期望是否一致。只有需要更换节点时，才对已部署的节点执行
   `nmd source select <节点ID> --confirm`，随后用 `nmd verify` 复验。

底层 `local-setup.sh deploy` 的首次安装分支会在安装系统包前创建 `.initial-deploy-pending`。
已有该标记时，修复报错后再运行 `nmd apply`，会继续完成 DNS、服务就绪、开机自启及必要验证，
成功后删除标记。没有标记时 `apply` 保留原启停状态；历史半安装应确认操作意图后再显式启停。

- 真实设备的名称、接口、DNS、路由与出口观测由操作者在获授权环境中核验，保存在仓库外的私有运维记录中；公开验收说明只保留通用步骤与合成样例。
- VPS 安装失败会尝试恢复旧文件和服务状态；这是尽力恢复，并非 systemd / 文件系统原子事务。恢复失败时不删除备份，按错误输出中的私有目录恢复旧文件并检查服务后再手动清理。主机崩溃、断电和 SIGKILL 不受 shell trap 保护。
- 实机验收仍需确认 systemd 启停、自启、TUN、DNS、直连隔离、VPS 重启后 1080 仅绑定 tailnet，以及故障恢复后旧代理可用。

- VPS 安装器拒绝覆盖符号链接、masked unit 和非普通文件；请先人工确认这些路径的管理意图。
- [离线 CI](.github/workflows/offline-tests.yml) 覆盖架构、语法、各平台单元测试、桌面壳检查及 Chromium 合成页面。实机网络故障演练需要另行授权。
