# NMD macOS 实验性只读诊断

macOS 是桌面机。NMD 在这里的定位是监控（monitor）和诊断（diagnostics）。与 Clash Verge Rev 共同使用时，流量由 Clash Verge Rev 管理。桌面端长期客户端仍在调研（具体软件调研中，待定）。
默认的监控和诊断不部署 mihomo，不改 DNS、路由、TUN 或系统代理。显式实验接管，以及重载一个正在接管的常驻守护，会改变网络；见下文的预检和 `apply`。
在一台新的 Mac 上把实验性常驻守护装起来的命令顺序，见下文「新机器：实验性常驻守护」。那不是与 Clash Verge Rev 一起用时的默认路径。
平台分工见 [跨平台分工](platforms.md)。

Bash 入口按 Git 提交和文件权限选择 Rust 产物。源码检出可用 `cargo build --locked --manifest-path apps/nmd/Cargo.toml` 构建，再运行 `./nmd version --build` 核对。工作树有未提交改动时要重新构建，提交号本身不能证明改动已编入。
匹配的 Rust 产物支持采集、SQLite 快照、面板、顶层 `status` 和 `macos daemon` 的 `init`、`on-boot`、`status`、`takeover-stop`。停止接管会请求守护恢复网络，不能作为只读检查。
普通用户直接执行 `onboard`、`macos preflight` 和 `macos geodata ensure` 也走 Rust。预检只读。引导和补齐地理数据会按需下载，均不启动接管。用户工具保留旧配置的 `dns-mode=disabled`，Rust 常驻接管仍要求 native DNS。
管理安装中，匹配的 Rust 产物可执行 `desktop install|uninstall|status`、`desktop autostart on|off` 和 `update --check`。检查更新支持 `--home` 选择已有安装，只获取并比较版本，不切换检出、不改待应用状态。
使用[已校验的发布版](#1-管理安装)可通过 Rust 执行 `bootstrap --manager-only` 和 `update --home`。Rust 处理守护安装、卸载、启停、限时接管、`apply` 和 `refresh`。未安装常驻守护时直接记录当前版本。已安装时先准备地理数据和预检，再请求回退，确认恢复后才重载。守护收据损坏或重载失败时保留待应用状态并报错。
构建发布版时仍需 Python 3.9+ 检查保留脚本。流式安装必须将 `NMD_MACOS_BINARY` 设为同提交已验证发布版的绝对路径。缺少匹配产物时，普通命令会提示重新构建。未经校验的构建只能检查更新，不能安装或升级。帮助、参数错误和误用 Linux 命令均由 Rust 处理。前台接管、`accept` 及历史安装布局仍使用 Python。固定快照的[独立恢复](#独立恢复)由已安装的 Rust 程序执行。日常使用无需 Node 或 PyYAML。详见[阶段 12 执行顺序](rust-single-binary.md#阶段-12-macos-执行顺序)。
当前界面是浏览器面板；可选的用户级 Tauri 桌面壳（需 Rust 工具链）提供
`~/Applications/NMD.app` 包装，见 [desktop.md](desktop.md)。

## 先运行安全演示

```bash
cd ~/Projects/network-monitor-and-diagnostics
./nmd machine capabilities
./nmd monitor status --dry-run
./nmd gui --dry-run --port 8765
```

`monitor status --dry-run` 输出合成快照 JSON 后退出，不启动 HTTP 服务。
`gui --dry-run` 在前台绑定 `127.0.0.1:8765`，浏览器手动访问 `http://127.0.0.1:8765/`；
Ctrl+C 关闭并自动清理临时状态目录。所有样本带 `synthetic: true`，快照标记
`collector.data_origin: demo`，页面始终显示“模拟演示”，采集器卡片显示“模拟样本”。
未启动真实采集器、没有主动探测，也不读取 HOME 下的出口来源、代理、VPN 或其他网络工具配置。
合成记录只生成一次，稍后显示过期属于预期行为，不会后台刷新假数据。

只读面板与采集器独立。启动普通 `gui` 或刷新页面不会启动采集；`monitor status` 只读取
已有 SQLite，状态不存在时返回 `no_data` 且不创建目录。Linux 的新出口控制界面与自动故障切换保留。macOS 和 `--dry-run` 的出口控制按钮禁用，
macOS 拒绝通道保存/重命名、策略、测速和选择等五类出口 POST 端点及 `monitor run --sources-dir`，不会执行来源自动评估。
macOS 的 `/api/sources` 固定为
未配置状态，不读取私有来源注册表或查询控制器。

普通 `nmd gui` 在「设置与帮助」提供监控配置编辑（`/api/config`，`gui` 默认指向
`~/.config/nmd/monitor.json`，管理安装指向安装时记录的配置路径）：读取与保存采样周期、
超时、保留时长、样本上限和最多 16 个探测项，复用 `nmd monitor config-check` 的同一套
严格校验后原子写入（新建目录 0700、文件 0600）。前台采集在下次运行时加载新配置。
常驻守护的用户进程则监视配置文件，变更后重载采集线程。守护面板还可以停止正在进行的接管，
并保存下一次接管的 SOCKS 目标。权限和回退边界见 [常驻守护](macos-mihomo-tailscale.md#常驻守护phase-c)。

## Clash Verge Rev 配置校验（规划）

配置校验仍在规划中。设计、external-controller 边界和验收标准见 [跨平台分工](platforms.md#clash-verge-rev-配置校验规划)。

## 能力与边界

| 能力 | macOS 行为 |
|---|---|
| CLI、私有 SQLite、历史、事件、空窗 | 共用既有实现；重启/休眠缺口保留为证据缺口 |
| 接口名称与链路状态 | 显式采样时只读执行 `/sbin/ifconfig -a`；无 link status 时为 unknown |
| IPv4 路由 | 只读执行 `/usr/sbin/netstat -rn -f inet`；只保存指纹与默认路由条数 |
| 命令失败、超时、无有效输出 | unknown / 对应字段不可观测，保留脱敏错误原因 |
| systemd 服务 | 不支持；`services` 为空，`service_observation_error` 为 `unsupported_platform` |
| DNS/TCP/TLS/HTTP 探测 | 显式配置后运行；默认 `probes: []` |
| 浏览器面板 | 仅回环，同一账户读私有状态。数据 API 限制 Host 和跨站请求，`/api/config` 可保存监控配置；常驻守护另提供接管停止和下次出口设置 |
| 用户级桌面壳 | 可选；`nmd desktop install` 本机构建 `~/Applications/NMD.app`（无需证书），登录自启为可选 LaunchAgent，仅启动 GUI 壳本身。`nmd update` 不重装这个应用 |
| 后台采集/网络服务安装、来源控制、网络管理 | 常驻守护可选（`nmd macos daemon install`，默认关，含采集监督与面板服务）。`nmd apply` / `refresh` 在已安装守护时，若这次重载需要地理数据，先补齐缺少的文件，再做只读预检，通过后才执行 `nmd macos daemon restart`（先 stop 再 start）。下载或预检失败不 stop、不 sudo。进行中的接管会被这次 stop 回退；旧 Python 守护或已明确启用的 Rust 常驻版可按 `on_boot` 在新的一次开机开始接管。来源控制、Linux 网络部署与 systemd 仍在执行动作前拒绝 |
| 实验性自管接管（单次） | `sudo nmd macos takeover` 在前台运行 mihomo 接管出口，绝对截止（默认 10 分钟、上限 8 小时，按墙钟），STOP、到期或连续 3 个故障周期后回退。`accept` 的 sentinel 有实机恢复记录，睡眠唤醒仍待验收。见 [共存实验](macos-mihomo-tailscale.md) |
| 实验性自管接管（常驻 daemon） | `nmd macos daemon install`：root 管理器（launchd KeepAlive）常驻监督接管——无绝对截止，健康故障（默认连续 3 周期）或 mihomo 退出即自动回退，唤醒后复查托管状态且不因此启动接管，手动停止走 CLI 或面板。默认 Rust 构建只监控。Rust 常驻版需另行启用。试运行可显式加 `nmd macos daemon takeover-start --rollback-after 5m`：到点走同一回退，原因是 `rollback_after`，不写入 `on_boot`，也不作用于以后的开机。开机策略用 `nmd macos daemon on-boot` 读写 `daemon.json` 的 `on_boot`（JSON 布尔，默认关）；这条命令不加载守护，也不开始接管。`install`、`start`、`apply` 不改这个字段。面板归属 daemon，桌面壳自动复用。面板在常驻守护卡片里列出当前通告的 Tailscale 出口节点，选中后只更新 `takeover.inputs` 的 Tailnet 地址和端口，不改 `on_boot`，不开始接管，也不启用 Tailscale exit-node。常驻守护已在实机 Mac 上使用；睡眠唤醒和正式常驻验收仍未核实。策略见 `DAEMON_POLICY`。 |

两个本机元数据命令分别有 2 秒超时；超过 64 KiB 的命令输出明确视为不可观测。
不持久化接口 IP、MAC 地址、网关明细或命令原文。接口/路由存在、快照新鲜、单次探测成功
都不能证明整体联网、VPN 路径或实际代理出口可用。

默认观测适配器只读取本机元数据，后台采集与网络接管通过可选的常驻守护管理。
`nmd desktop autostart on` 写入的是桌面壳自己的登录 LaunchAgent，登录时只启动桌面壳。
macOS 支持 `bootstrap --manager-only`、`update`、`apply` / `refresh` 与 `desktop` 生命周期。
与 Linux 共享的动词留在顶层，包括 apply / refresh。macOS 的 apply 仍可能 bootstrap 未加载的 root job，并回退正在进行的接管。
`nmd status` 在 macOS 上显示修订记录、root 套接字应答、接管阶段和套接字返回的运行中开机策略。
读取采集快照用 `nmd monitor status`，读取磁盘开机策略用 `nmd macos daemon on-boot status`。
`apply` 记录当前版本；已安装常驻守护时，若这次重载会用到接管规则，先运行与 `nmd macos geodata ensure` 相同的补齐，再做只读预检，通过后才重载 root 管理器（`daemon restart` 等于先 stop 再 start）。
它不下载 Linux 的 mihomo 安装包，也不调用 `takeover-start`。下载失败或预检失败时不会 stop，也不会 sudo，待应用状态保留。
若当时有进行中的接管，stop 会先按快照回退，路由、DNS 或 Tailscale exit node 会变。
恢复检查通过后，回退流程会[清理本机 DNS 缓存](macos-mihomo-tailscale.md#回退时清理-dns-缓存)，避免沿用接管期间的解析结果。清理失败时保留快照，按回退未完成处理。只读预检不会清缓存。
已运行的 Rust 守护在回退或等待独立守卫释放会话锁时，仍通过原套接字回答 `nmd macos daemon status`。此时阶段为 `needs_rollback`，`takeover_active=false` 只表示接管已不在活动阶段。并发启动或重复停止接管会收到 `rollback_pending`，未获授权的启动请求仍会被拒绝。等阶段变为 `rolled_back`、`last_rollback_result` 为 `rollback_restored` 且 `rollback_checks` 为空，再核对原网。

回退没有完成时，`nmd macos daemon stop` 和 `takeover-stop` 失败，并且不会 bootout 仍在恢复的管理器。
`on_boot` 只由 `nmd macos daemon on-boot` 修改。`apply` 不改这个字段。若它已经是 true，且这次启动被管理器当成新的一次开机，它可能开始接管。
会话若停在 `active`、`starting` 或 `needs_rollback`，启动会先把那次回退做完。

Rust 常驻守护在手动或开机接管时先进入 `starting`。此时路由和 DNS 可能已经改变。原有健康检查通过后，守护用系统 curl 经 IPv4 请求 `https://www.cloudflare.com/cdn-cgi/trace`，校验证书，忽略环境代理和 curl 配置，不跟随重定向，不保存响应正文。单次请求限时 5 秒。请求完整结束、返回 HTTP 200 且本机健康检查仍通过，守护才进入 `active`。Mihomo 可以使用虚拟 IPv4 地址。这项检查只确认该站点可访问，不验证出口身份或原生 IPv6。

探测失败时，`last_health_failure` 可显示 `takeover_ipv4_https_unavailable`。守护在原有 60 秒启动窗口内重试，超时按 `ready_timeout` 回退。探测不延长 `--rollback-after` 的期限。进入 `active` 后不再周期性请求该站点。

Tailscale 更新或重启时，接管健康检查会区分后端未就绪、Tailnet 路由、Exit Node 偏好、DNS 和代理问题。短暂失联在现有故障阈值内恢复时继续接管；超过阈值则退出接管。自动回退先停止受管 Mihomo，再等待两个间隔 2 秒的采样都确认 Tailscale 在线、存在默认路由且 Tailnet 接口一致，之后才恢复原快照中的网络设置并读回校验。等待期间保持 `needs_rollback`，不会启动 VPN、切换到新的 Exit Node 或重新接管；手动回退仍保留原行为。

IPv4 默认路由比较在原 Exit Node 偏好读回一致、旧与当前 Tailnet 接口可辨认时，容许该接口上唯一一条默认路由的数字 `link#` 编号变化。缺失或额外路径、无法解释的网关变化仍算失败。路由读回通过后仍须验证实际出口请求。

**切换 Wi-Fi 后的回退。** 如果原生快照和当前网络只有同一 Wi-Fi 接口的私有 IPv4 网关和相应的作用域默认 DNS 一起改变，Rust 回退会[联合核对 DHCP 与系统读回](../apps/nmd/src/macos/rollback/wifi.rs)。新旧服务都须使用自动 DNS，Wi-Fi 接口索引须一致。在该索引上，原快照须有唯一、不限定域名的作用域默认解析器，可包含多个有效 DNS 地址。当前网络须由 DHCP 下发一个与当前网关相同的 DNS 地址，并与系统读回一致。间隔一秒的两次读回都要通过，复核须在五秒内完成。Tailscale 须在线，原 Exit Node 已恢复，Tailnet 接口和默认路由不变。其他解析器、服务 DNS、代理和缓存清理检查仍然生效。

独立回退的步骤中可见 `wifi_dhcp_change_verified`。这项判断不读取 SSID，不替换 pin，也不把旧网关写入当前网络。旧快照缺少所需证据、DHCP 读不到、使用手动 DNS 或同时发生其他无法解释的变化时，保留原有失败判定。遇到 `needs_rollback` 应保留现场。跨网络回退仍待隔离实机验收，不得将其当作原网一致的证明。

用 `nmd macos daemon status` 查看 `last_health_failure`（最近导致故障的健康检查）和 `rollback_checks`（最近一次回退的失败原因，不含地址或服务名）。恢复后确认原出口的实际请求可用，再决定是否显式重新接管。实机验收只在有本地控制台的隔离 Mac 上做：用一次短重启检查接管是否保留，再用超过阈值的中断检查等待、同一快照恢复及不自动接管。
`start` 在任务未加载时会 bootstrap，所以未加载的 root 管理器会被 `apply` 拉起。
守护重载成功后，`apply` 会检查[用户采集器和面板](#用户采集器和面板的更新)，仍在运行旧程序时重新加载它们。`install`（monitor）、`adopt`、`source`、顶层网络命令
及 `monitor start/enable/install/...` 仍是 Linux 管理能力，在 macOS 明确报不支持。
请勿通过直接运行 Linux 脚本尝试这些操作。

## 只读预检

三档分开，打开面板不要求接管才用得到的组件：

```bash
./nmd macos preflight
./nmd macos preflight --tier readonly
./nmd macos preflight --tier daemon
./nmd macos preflight --tier takeover
./nmd macos preflight --summary
./nmd macos preflight --json
```

| 档 | 什么时候用 | 查什么 |
| --- | --- | --- |
| `readonly` | 面板、只读诊断。默认就是这一档 | 当前用户能不能用采集目录；已安装守护时面板端口由谁占用。当前用户这份配置的健康采集器占着端口是预期通过。不查 mihomo、Tailscale、geodata |
| `daemon` | `daemon start` / `restart`，以及已安装守护时的 `apply` / `refresh` | mihomo 是否可执行、官方 Tailscale 命令行、`daemon.json`、状态目录权限。`on_boot` 为 true，或看不清守护是否正在接管时，同时要求下一档。守护自己正在接管时，它占用的 mihomo、198.18 和 DNS 端口不算另一份实例；缺组件或 Tailscale 没在运行仍然会拦住 |
| `takeover` | `accept`、`takeover`、`daemon takeover-start` 改网络之前 | 上一档之外，还有版本能力、离线配置、geodata、Tailscale 是否在运行、198.18 / 已有 mihomo / DNS 端口 |

`tun.dns-mode: native` 需要 mihomo 1.19.33 或更新。这是文档里 native 模式的要求，不是把曾经观测到的 1.19.34 当成最低版本。`dns-mode: disabled` 没有这道下限。

交互终端里，每项检查在真正完成时就写到标准错误并立刻 flush，结束时清掉这行进度，标准输出只留一份短中文摘要：总体是通过、失败、未知或不适用，加上阻塞项和去重后的建议。非终端默认仍打印原来的一整份 JSON，脚本可以继续解析标准输出。`--json` 在任何情况下都只打印这份 JSON，不混入进度。`--summary` 在管道里也给摘要；此时进度是标准错误上的普通文本行，不用 ANSI 控制符。`--json` 和 `--summary` 不能一起用。`result` 仍是 `pass`、`fail` 或 `unknown`。`unknown` 是探测没有得到结果，不会当成通过。退出码分别是 0、1、3。`fail` 和 `unknown` 都不会 sudo、stop、start 或改网络。失败项带一句中文的下一步，例如把官方 mihomo 或官方 Tailscale 装到哪。缺地理数据时，下一步是下面的 `nmd macos geodata ensure`。预检本身不会安装或下载，也不会打印配置正文、地址或密钥。守护、安装和 apply 的预检门禁仍读内存里的报告，不走这套终端文字。只读档里，面板端口若由当前用户这份 `daemon.json` 的健康采集器监听，这一项通过，摘要写「采集器已运行」。归属要同时对上用户 LaunchAgent 的 `run-user --config`、`launchctl print` 里正在运行的 pid，以及该 pid 的 `lsof -nP -a -sTCP:LISTEN -F n` 只列出 `127.0.0.1:端口`（程序先用 `/usr/sbin/lsof`，没有这个文件时用 `/usr/bin/lsof`；地址选择是 `TCP@127.0.0.1:端口`），并且采集目录可用。lsof 拒绝这条查询或列出别的地址时，这一项是 unknown，不会当成另一个程序占用。挂载点 stat 警告（例如 Docker overlay 或 nsfs 的 can't stat()，以及紧随的 Output information may be incomplete）不是拒绝查询；没有列出地址且退出码是 0 或 1 时，仍按没有这个回环监听处理。HTTP 状态码或命令行里出现 `nmd` 不能单独放行。其他进程、另一份配置、读不准归属或不健康的采集目录仍然失败或 unknown。daemon 和 takeover 不使用这条例外。壳启动时仍只复用 capabilities 组件为 `nmd-observability` 的已有面板，不会把别人占用的端口当成自己的。

示例（格式示意，不是某台机器的实测；非终端 `--summary` 时进度在标准错误，摘要在标准输出）：

```text
[失败] 面板端口：面板端口 8765 已有程序在监听。

预检（readonly）：失败

阻塞：
- 面板端口：面板端口 8765 已有程序在监听。

建议：
- 换一个端口，或停掉占用它的程序后再开面板。预检不会结束那个进程。
```

这些检查在本仓库里用替身和离线用例验证。它们不是实机验收，也不表示睡眠唤醒或 watchdog 恢复已经在真机上通过。

## 地理数据

生成配置不写 `geodata-mode`。mihomo 1.19 因此用 MMDB 做 `GEOIP`，用 `geosite.dat` 做 `GEOSITE`。`geoip.dat` 是打开 `geodata-mode` 才读的另一种格式，这条路径不下载它。目录里已有、并且带 MaxMind 标记的 `Country.mmdb` 或 `geoip.db` 算作 MMDB，不会再下一份 `geoip.metadb`。空文件、网页或截断内容不算已有数据；下载失败时原文件保持不变。`GeoSite.dat` 和 `geosite.dat` 按大小写不敏感认作同一个文件。

`geosite.dat` 和 `geoip.metadb` 来自 MetaCubeX `meta-rules-dat` 的 `latest`，使用随发布附带的
`.sha256sum` 校验。Linux 首次下载与日常更新分别使用不同入口，见 [mihomo 核心更新](../runbook.md#mihomo-核心更新)。

```bash
nmd macos geodata ensure
nmd macos geodata ensure --geodata-dir /path/to/dir --inputs inputs.json
```

不带 `--geodata-dir` 时写到当前账户的 `~/.config/mihomo`。这个目录也是 sudo 前台（`SUDO_USER` 的家目录）和 launchd（daemon 配置所有者的家目录）复制地理数据的地方。不要用 sudo 跑这条命令：它不会把文件写进 `/var/root`，也不会改 root 拥有的权限。显式 `--geodata-dir` 只写该目录，规则来自 `--inputs` 或已安装的 `daemon.json` 时都一样。规则里没有 `GEOSITE` 就不下 `geosite.dat`，没有 `GEOIP` 就不下 `geoip.metadb`。文件已经是合法的 MMDB 或 geosite 时不访问网络。下载或格式校验失败时，原来的字节留在原地；目录里剩下一个非空但无效的文件也不会 sudo、stop，或把这次 apply 记成已应用。复制进 mihomo 工作目录时包含 `geoip.db`，因为这个名字和 `geoip.metadb`、`Country.mmdb` 一样被 mihomo 1.19 认作 MMDB。

`accept`、`takeover`，以及需要接管检查的 `daemon start` / `restart` / `takeover-start`（含已安装守护上的 `apply`），会在 sudo、stop、start 之前做同一步。下载或校验失败则不继续，不改路由、DNS、代理或 Tailscale，也不把版本记成已应用。`preflight`、`help`、`daemon status` 和只读面板不会下载。顶层 `nmd status` 同样不会下载。

这一步在仓库里用替身验证，不是实机下载验收。

## 新机器：实验性常驻守护

这是显式选择的实验路径，不是与 Clash Verge Rev 共同使用时的默认监控。默认路径不部署 mihomo，不改 DNS、路由或系统代理。下面的顺序没有在本仓库的实机上跑过。入口是 `nmd onboard`。它不能从零装完一台 Mac：官方 Tailscale 仍要自己安装，Tailnet SOCKS 地址也要自己提供。mihomo 只有在已经存在当前用户可写的目录时才会被放进去；放不进去就停，不写 `daemon.json`，也不开始接管。

`install`、`start`、`restart` 和 `apply` 都不改 `takeover.on_boot`。`DAEMON_POLICY` 里 `takeover_on_boot_default` 仍是 false。同一次开机里的 KeepAlive 重启，以及睡眠唤醒，都不会因为这个标志再开一轮接管。on-boot、init、onboard 成功 JSON 里的 `loaded_daemon: false` 表示这条命令没有去加载守护，不表示守护处于未加载。

### nmd 装不了的前提

- 机器上已有 Python 3.9+、Git 和 Bash。`./install.sh --manager-only` 会再用 Git 克隆一份独立的 `main` 到 `~/.nmd`。凭证用你已经配好的 Git，命令行里不放 token。
- 官方 Tailscale。`onboard` 不下载、不安装、不登录，也不执行 `tailscale set`。命令需要已经出现在下面之一：`/Applications/Tailscale.app/Contents/MacOS/Tailscale`、`/usr/local/bin/tailscale`、`/opt/homebrew/bin/tailscale`、`/usr/bin/tailscale`。缺了或不可执行时命令停止，并说明要自己安装官方客户端。真正接管之前，客户端要已经连上。
- 官方 mihomo。已经在 `/usr/local/bin/mihomo`、`/opt/homebrew/bin/mihomo` 或 `/usr/local/sbin/mihomo` 且可执行时，`onboard` 直接用它，不再下载。否则只在当前用户拥有、且组和其他人不可写的目录里放一份：先看已经存在的 `/opt/homebrew/bin`、`/usr/local/bin`，再看 `~/.local/bin`（没有就建成 0700）。二进制来自单独固定的 MetaCubeX Darwin 发布（当前 `v1.19.34`），资源名是 `mihomo-darwin-<arch>-<VER>.gz`。`fetch-assets.sh` 本身只下 Linux deb，macOS 不跑它，也不调用 `brew`，也不使用 sudo。下载失败、这个文件名没有固定的 SHA-256、摘要不符、解开后不是 Mach-O，或没有这样的目录，命令停止，不写配置，也不放入二进制。解压前按完整资产文件名，把整个 `.gz` 的 SHA-256 与仓库里记下的摘要比较；相符之后才检查 gzip 和 Mach-O 文件头。发布列表没有单独的校验和文件或签名，`fetch-assets.sh` 也不核对 deb。实验 profile 的 `tun.dns-mode` 是 `native`，接管预检仍要求 mihomo 1.19.33 或更新；Linux 安装包默认取 GitHub latest，仓库不写死版本号。Darwin 固定版本不得低于这一下限。发现已有可执行文件时，不会覆盖或替换它；若版本过旧或无法确认，则请先更新该文件，再运行 `onboard`。完整接管预检仍须单独运行。
- 一份你自己的 SOCKS 输入。`server` 必须是 Tailnet 地址（`100.64.0.0/10` 或 `fd7a:115c:a1e0::/48`），`port` 是 1–65535 且不能是 22。`examples/macos-daemon.json` 和 `examples/macos-mihomo-takeover.inputs.example.json` 里的 `203.0.113.20` 是文档占位，`onboard`、`init` 和 `install` 都拒绝它，也不会拿它生成一份新配置。

这两个 SHA-256 来自该版本 GitHub 发布资产元数据的 `digest` 字段（[v1.19.34 发布页](https://github.com/MetaCubeX/mihomo/releases/tag/v1.19.34)，同一字段也在 [API](https://api.github.com/repos/MetaCubeX/mihomo/releases/tags/v1.19.34)）。摘要相符只说明下载到的字节与选定的那个发布资产相同。这项检查依赖首次记下的摘要，也依赖本仓库本身可信；它不能独立证明构建者身份或构建过程。以后更换 Darwin 固定版本时，两个架构的文件名和摘要要一起更新，并按当时的官方资产重新计算。

### 1. 管理安装

普通用户在独立源码检出中执行。先在与安装源 `main` 一致的干净提交上执行 [发布构建](../scripts/build-nmd.sh)。构建机需要 Rust 工具链和 Python 3.9+，检查旧脚本通过后才能生成可跨检出安装的 release。普通 `cargo build` 只构建本地 CLI。

```bash
./scripts/build-nmd.sh
./install.sh --manager-only
```

已校验的发布版直接执行 `nmd update` 时会核对远端版本。若远端已前进，旧版不能为新版签发校验结果，原安装会保留。已有管理安装需要升级时，在目标版本的发布检出中运行 `./nmd update --home "$HOME/.nmd"`，自定义安装目录请替换成实际路径。先用 `./nmd update --check --home "$HOME/.nmd"` 确认远端版本。校验通过后先放置新 CLI，再快进代码。合并失败时恢复旧入口和原来的待应用状态。中断后可从匹配目标版本的发布检出重复执行同一命令修复入口。此步骤不重装桌面壳、不重启守护、不切换网络。

发布回归运行 [`./tests/macos-release.sh`](../tests/macos-release.sh)，使用临时 HOME 和本地 Git 远端。

macOS 拒绝不带 `--manager-only` 的 bootstrap，也不部署 Linux 网络或采集服务。结束后按它打印的方式把 `~/.local/bin` 放进 PATH，然后用 PATH 里的 `nmd`。源码目录里的 `./nmd macos daemon install` 会在安装检查时被拒绝。

### 2. 用 onboard 记下地址

不要 sudo。下面的地址只说明形状，不要原样复制。`onboard` 只检查它落在 Tailnet 前缀里，不会分辨这是不是你的机器：

在交互终端里直接运行即可。地址没有默认值，macOS 上端口也没有默认值。代理名直接回车是 `VPS`。不要照抄下面会话里的形状地址。确认之前不下载、不写 `daemon.json`。直接回车、EOF 或 Ctrl-C 退出，不留下文件。

```text
nmd onboard
逐项填写 Tailnet SOCKS。确认之前不会下载，也不会写配置。
Tailnet 地址: fd7a:115c:a1e0::abcd
端口: 1081
代理名称 [VPS]:
请核对：
  地址  fd7a:115c:a1e0::abcd
  端口  1081
  代理  VPS
确认后才会检查 Tailscale 和 mihomo，并可能下载 mihomo。不会安装 Tailscale，也不会开始接管。
确认并继续？输入“是”继续，直接回车取消: 是
```

`nmd onboard --interactive` 是同一引导。不是交互终端时，这两条都会立刻失败，不会等待输入。脚本用下面的非交互写法：

```bash
nmd onboard --server fd7a:115c:a1e0::abcd --port 1081 --proxy-name VPS
nmd onboard --inputs /path/to/inputs.json
```

inputs 文件只有当前用户可读写，形状与 `init` 相同：

```json
{
  "proxy_name": "VPS",
  "server": "fd7a:115c:a1e0::abcd",
  "port": 1081
}
```

顺序是固定的。地址先在本地校验；交互模式还要等确认。占位地址 `203.0.113.20`、非 Tailnet 地址、端口 22 或不是整数，都在探测组件之前失败。校验通过（交互模式则还要确认）之后才找官方 Tailscale；没有或不可用就停，不下载 mihomo，也不写 `daemon.json`。Tailscale 可用而 mihomo 不在候选路径上时，才按上一节放到用户可写目录。放好或已经存在之后，才把地址写入管理安装记录的 `configDir/daemon.json`（默认 `~/.config/nmd/daemon.json`）。新建的父目录是 0700，文件是 0600。新建时 `on_boot` 是 JSON 布尔 `false`，`profile` 留空。已有合法文件只更新 `inputs`，原来的 `on_boot` 保持不动，包括已经是 `true` 的情况；这条命令不会因此加载守护或开始接管。二进制不在候选目录里时，把它的绝对路径写进 `takeover.mihomo_path`。失败、符号链接、组或其他人可写的目录，都不改这份文件。root 会被拒绝，避免写进 `/var/root`。成功时的 JSON 不重复打印地址，也不把 `loaded_daemon`、`takeover_started`、`apply_ran` 写成 true。

`nmd macos daemon init` 仍是只写配置、不检查 Tailscale、不下载 mihomo 的下一层命令。已有文件或符号链接时它不覆盖。相对的 `--mihomo` 会失败且不创建文件。

```bash
nmd macos daemon init --inputs /path/to/inputs.json
nmd macos daemon init --inputs /path/to/inputs.json --mihomo /absolute/path/to/mihomo
nmd macos daemon on-boot
```

`on-boot` 不带参数时只打印当前值。刚由 `onboard` 或 `init` 新建的文件应是 `false`。

### 3. 地理数据和预检

```bash
nmd macos geodata ensure
nmd macos preflight
nmd macos preflight --tier daemon
nmd macos preflight --tier takeover
```

`geodata ensure` 不带 `--inputs` 时读刚才的 `daemon.json`，把缺少的 `geosite.dat` / `geoip.metadb` 下载到当前账户的 `~/.config/mihomo`。不要 sudo。`preflight` 默认是 `readonly`，不要求 mihomo。在终端里它逐项显示并给出中文摘要；要给脚本解析时加 `--json`，在管道里只要摘要时加 `--summary`。`daemon` 档检查 mihomo 能否执行、官方 Tailscale 命令行、`daemon.json` 和状态目录；`on_boot` 仍是 false 且看得到守护没在接管时，这一档不要求 Tailscale 已连接，也不要求地理数据。`takeover` 档才要求地理数据、Tailscale 正在运行，以及 198.18 / 端口没有被别人占用。`fail` 和 `unknown` 都不会 sudo，也不会改网络。

### 4. 安装并加载

在当前 NMD 检出目录先构建本次要安装的产物；`nmd update` 只更新源码，不会替你构建，也不会替换已安装守护二进制。

```bash
cargo build --locked --release --manifest-path apps/nmd/Cargo.toml
nmd macos daemon install
```

旧的 Python LaunchDaemon 不会由 `install` 就地覆盖。**先用 `nmd macos daemon on-boot` 查看策略，不要先停止或卸载。** 如仍依赖开机自接管，先完成下文常驻版的准备。Rust 安装遇到 `on_boot=true` 会在写入或加载前返回 `rust_daemon_on_boot_unsupported`，不会替你关闭该设置。若已经安装旧守护，且已明确停用该策略并确认不再需要旧版的自动接管，按顺序执行 `nmd macos daemon stop`、`nmd macos daemon uninstall`、`nmd macos daemon install`。前一步失败就停止，不绕过所有权或回滚检查；卸载保留配置和状态，安装拒绝时也保留已有的 LaunchAgent 和安装收据。已使用 Rust 守护而仅升级产物时，不必卸载：构建、`daemon stop` 成功后再 `daemon install`。安装只使用匹配当前源码提交的产物，不会把旧构建当成新版本。

Rust 管理器以普通用户准备文件和核对收据，通过 `sudo` 调用固定路径的系统安装工具和 launchctl，写入 `/Library/LaunchDaemons` 并 `launchctl bootstrap` 系统任务。它不改 `on_boot`。因为上一步把标志留在 false，这次加载会启动 root 管理器，但不会开始接管。用户 LaunchAgent 写好后下次登录才生效，这次不启动它。升级时若旧的采集器和面板仍在运行，`install` 不重启它们，由随后的 `nmd apply` 换到新程序。`install` 自己不做上面的预检，所以先跑预检再安装。缺配置或仍是占位地址时，install 直接拒绝。

新 plist 的 `ProgramArguments` 第一项是 root 拥有的 `/Library/Application Support/nmd/nmd`，不是检出里的 `target/debug` 或 `target/release`。安装助手把构建产物复制到那个路径，不执行源文件。复制前和启动时都检查父目录以及能被非 root 换掉的祖先：必须是真实目录、属主为 root、不是符号链接、组和其他人不可写。安装新建的目录按这个条件创建；已经存在但不满足的目录不改权限。Python 实现仍在 `scripts/`。默认构建上的 `takeover.start` 返回 `prepare_unavailable`，不清除 exit node，也不开始新的接管。完整的切网顺序仍是 `sudo nmd macos takeover`。需要脱离守护恢复时，使用下文的[独立恢复](#独立恢复)。睡眠唤醒和同秒重复回退仍未核实。

#### Rust 常驻接管

仅在本地控制台可恢复网络、已保留原安装和原网快照时迁移。若缺少下列准备，继续使用原守护。安装仍要求 `on_boot=false`，不会自动替换运行中的 Python 守护。

1. 在受管检出中用 `./scripts/build-nmd.sh --macos-resident` 构建。该参数只在 macOS 可用，只启用 `macos-resident`，不创建授权标记。不要混用 `isolated-*`，混合构建禁止接管。核对 `nmd version --build` 和目标提交。保存配置、安装收据、两份 plist、当前会话及固定快照，准备独立的本机恢复入口。
2. 确保 `/Library/Application Support/nmd/` 及所有祖先为 root 所有且组和其他人不可写。管理员准备可信的同目录 `tailscale` 和 `mihomo`，以及 root 私有状态目录下的 `geodata/Country.mmdb` 和 `geodata/geosite.dat`。安装器不会下载这些特权组件。保留 Python 回退工具。
3. 经明确授权后用 `nmd macos daemon on-boot off` 暂停原开机策略。按上述顺序停止旧作业，确认原网络恢复、旧进程退出和接管预检通过，再卸载旧守护。管理员在已核验的安装目录创建 root 独占写入的普通文件 `native-cutover.enabled`，内容为 `nmd-macos-resident-v1`。旧实验标记无效。按上文安装，核对两份 plist、已安装产物和 IPC 的 `resident_enabled=true`。每一步失败都停止并恢复原安装。
4. 先用 `nmd macos daemon takeover-start --rollback-after 5m` 验证接管和手动停止后的原网络。按[隔离验收](macos-mihomo-tailscale.md#rust-隔离验收)核对 DNS、出口、代理、路由和真实请求。确认恢复后，按原策略决定是否执行 `nmd macos daemon on-boot on`。同次开机重载不会重新领取接管资格。用 `nmd macos daemon takeover-start` 显式开始无倒计时的常驻会话，仍由独立守卫保护。检查 `active`、Mihomo 进程归属、实际代理请求和网络状态。
5. 下一次开机若启用了自动接管，守护可在已登录的 Tailscale 停止时主动请求连接。登录、连接、实际代理 TCP 和连续三次就绪共用 15 分钟。超时或取消后保持未接管。需要手动恢复时，使用下文的[独立恢复](#独立恢复)。撤销授权前先用 `nmd macos daemon takeover-stop` 停止并核对原网，再停作业并移除管理员标记。恢复失败时保留现场，核对原快照和本机网络，不启动第二套守护。

已经 `stop` 过、需要再加载时：

```bash
nmd macos daemon start
```

`start` 也要 sudo。它会先按需补齐地理数据，再做只读预检，通过后才加载。它同样不改 `on_boot`。

#### 升级遇到未完成的旧回退

正常升级不变：先让旧守护回退并停止，再经受管入口安装同提交的候选。仅当旧守护停在 `needs_rollback`、候选包含所需的恢复修复时，才使用下面的独立入口。它不会加载或停止 launchd，不会替换运行中的二进制，也不会启动新的接管。

1. 在本地控制台保留独立联网和恢复手段。备份旧二进制、分别命名的两份 plist、配置、旧会话、pin 与快照。以系统 plist 的 `--state-dir` 为准，从原会话取得明确的快照名。不要使用最新快照代替。
2. 以普通用户在干净检出构建候选，核对完整提交和 SHA-256。仅在已确认安装目录及其祖先由 root 控制、且不存在同名暂存文件（包括符号链接）时，管理员可用 `sudo /usr/bin/install -S -o root -g wheel -m 755 "$CANDIDATE" "/Library/Application Support/nmd/nmd-recovery"` 暂存候选。再核对暂存副本的 SHA-256。不要从 checkout 或临时目录直接 sudo 执行候选。
3. 单独执行 `--check`，确认输出的提交、阶段、快照都对，且结果是 `upgrade_recovery_ready`。这是会话和文件检查，不验证网络已恢复。随后才用同样的参数改为 `--apply`。两个模式都会在会话锁下核对旧会话、操作员指定的快照名与原 pin 一致。失败不得换 pin、清会话或强制停旧守护。

```sh
sudo -- "/Library/Application Support/nmd/nmd-recovery" macos upgrade-recovery \
  --state-dir "$STATE_DIR" --snapshot "$SNAPSHOT" --check
# 核对输出后，才执行同一命令并将 --check 改为 --apply。
```

4. `--apply` 必须返回退出码 0 和 `rollback_restored`。失败时用 `rollback_checks` 定位，不继续升级。成功后检查原出口、DNS、代理、路由和真实 HTTPS，再用旧 CLI 正常执行 `nmd macos daemon stop`。它会读到同一会话已经回退完成，不再用旧逻辑重复回退。再按现有安装流程安装，并核对实际运行的版本和开机策略；不要把安装成功当作新版本的网络验收。完成后可由管理员移除暂存副本，备份留到实机验收结束。

#### 独立恢复

在本地控制台使用原会话的绝对状态目录（内含 `rollback-pin.json` 和原始快照）。常规入口可用时执行 `nmd macos rollback --state-dir "$STATE_DIR"`；即使检出、Git 或守护套接字不可用，也可直接调用受信的已安装副本：

```bash
sudo -- "/Library/Application Support/nmd/nmd" macos rollback --state-dir "$STATE_DIR"
```

这条路径不调用 Python，不重启守护，不执行检出产物。仅在确认二进制和所有祖先目录均由 root 控制且不可被非 root 替换时调用绝对路径；不要用检出里的二进制替代。pin 缺失、无效或目标缺失时停止，不按时间猜测快照。非零退出时保留原始 pin、快照和报告，按[网络恢复说明](macos-mihomo-tailscale.md#接管控制器phase-b)核对 DNS、出口与路由，不要继续接管。

旧版兼容窗口仍保留 `scripts/macos_takeover.py rollback --state-dir DIR`。仅在确认旧 Python 布局或已安装 Rust 副本不可用时，由操作者选择已核实的旧控制器与解释器显式执行；新版入口不会自动回退到 Python。若报告 `rollback_blocked_dirty_dns` 或 `rollback_incomplete`，先找出未恢复的读回项，不要盲目换控制器重试。

##### 独立恢复实机验收

仅在有本地控制台、可恢复系统快照的隔离 Mac 上做故障注入。不能失联的日用机或仅能 SSH 访问的机器只做只读预检，不做强制中断测试。此验收不测试开机接管、睡眠或前台 `accept`。

1. **固定产物和状态目录。** 在干净的目标提交构建 `./scripts/build-nmd.sh --macos-resident`，按[常驻接管](#rust-常驻接管)安装并保持 `on_boot=false`。先按上节核实安装路径及祖先权限，再以普通用户确认固定路径二进制的 `version --build` 与 `git rev-parse HEAD` 相符，并用 `/usr/bin/shasum -a 256` 核对已安装文件与本次候选。用 `/usr/bin/plutil -p /Library/LaunchDaemons/io.github.zzzhty.nmd-daemon.plist` 核对 `ProgramArguments`：首项为固定路径，`--state-dir` 的下一项才是本次的 `STATE_DIR`。不要猜用户目录，也不要使用 `-user` 采集目录。
2. **记录原网，先验正常回退。** 保留安装和状态备份以及本地恢复手段。记下原出口、Tailscale 的 accept-dns / LAN 偏好、服务 DNS、代理开关、默认和 Tailnet 路由；保存实际使用的普通域名、MagicDNS、分流域名及 HTTPS 请求结果。先做一轮带倒计时的 `takeover-start` 并正常 `takeover-stop`，确认恢复后的原网与基线一致；不一致就停止，不做故障注入。
3. **验证独立路径。** 另开一轮带倒计时的接管，在 `active` 后记下本次 pin 和异常前证据。仅在隔离机上让本轮已核对身份的 supervisor 和自动回滚守卫暂停，确认没有替代进程接管恢复；不能确认就正常停试验。不要停 Tailscale、不要删套接字、不要破坏真实检出。确认网络仍处于接管状态，从不含仓库的目录直接运行上面的绝对路径命令，保存退出码、JSON 和执行时间。若自动恢复已先发生，本轮只能算重复调用，不能算独立故障恢复通过。
4. **用读回判定。** 要同时看到退出码 0、`result=rollback_restored`、`snapshot` 与本轮 pin 一致，并确认受管 Mihomo 已退出、接管留下的 198.18 已清除、原出口 / 偏好 / DNS / 代理 / 路由与实际请求均恢复。保持同一 pin 再执行一次，确认不再次改写已恢复的设置。缺少读回、恢复失败、没有证据区分谁先恢复，均不算通过；立即停止后续用例，保留原始证据，从本地恢复，不开启新接管。试验结束后按原基线撤场，再启用守护并确认未自动接管。

只回传提交、机型/系统版本、结果、失败步骤和脱敏的前后差异。原始快照、tailnet 名称和地址、日志留在私有验收目录。没有故障注入条件时，把第三、四步的独立恢复结论记为未验证。

[保存策略、开机连接和故障回退的只读实机证据工具](macos-resident-evidence.md)可在上述独立验证之外取样并离线判定，不负责执行任何状态变更。

### 5. 开机是否接管

```bash
nmd macos daemon on-boot status
nmd macos daemon on-boot off
nmd macos daemon on-boot on
```

这三条只读或只写 `daemon.json` 里的 JSON 布尔值。`on` 写成 `true`，`off` 写成 `false`，不带参数或 `status` 只打印。字符串 `"true"` / `"false"` 不会被接受。配置缺失、不是合法 JSON、字段类型不对、属主不是当前用户、组或其他人可写、或路径上有符号链接时，命令失败并且不另造一份配置。不要用 sudo 或 root 跑。

写入后立即运行 `nmd macos daemon on-boot status` 回读，不需要固定等待。`nmd macos daemon status` 分别报告 `on_boot_configured`（当前已保存的配置）和 `on_boot_at_daemon_start`（守护启动时读到的值）；原 `daemon.on_boot` 仍表示后者。配置读不到或守护没有提供布尔值时，对应字段为 `null`，不把未知当成关闭。两值短期或长期不一致均不表示写入失败，也不用为读回而重启守护。

接管验收是另一件事：在本地控制台执行 `takeover-start --rollback-after 5m` 后，以 2 秒间隔查询 `daemon status`，最多等 30 秒；同时看到 `phase=active` 与 `takeover_active=true` 才继续测连通性。出现回退状态或超时就停止验收并核对网络，不重复启动接管。开机策略回读或同次开机的手动接管都不能代替实际重启验收。

把标志改成 true 不会加载 LaunchDaemon，也不会开始接管，不改路由、DNS、代理或 Tailscale。默认构建只报告该配置。已启用的 Rust 常驻版还会检查上次结果。健康故障回退留下的 `critical_failures` 会持续抑制开机接管，重新开机、切换 `on-boot` 或在空闲时执行 `takeover-stop` 都不会解除。

对仍使用旧 Python 守护的安装，之后的 `nmd macos daemon start` 或 `nmd apply`，只有在管理器把这次启动当成新的一次开机时，才可能马上开始接管。同一次开机里已经跑过管理器时，再 `start` 或 `apply` 通常不会因此接管；下一次真正开机，且上次结果不在抑制名单里，才会按 `on_boot` 开始。若在第一次 `install` 或 `start` 之前就把标志设成 true，那次启动没有旧的开机记录，会被当成新的一次开机，可能马上接管。不想这样，就保持默认 false，等管理器已经起来再改。

#### 健康故障后授权下次开机

确认原网已恢复、Tailscale 已在线，并核对上次故障原因后，普通用户可在本机终端执行以下命令。授权和撤销均通过已安装的受信程序请求管理员权限。

```bash
nmd macos daemon rearm-on-boot
nmd macos daemon status
```

不带参数的授权只适用于 Tailscale 健康故障导致的 `critical_failures`。如果上次是主动执行 `takeover-stop`，请先确认原网恢复且仍希望下次开机接管。只有 `result=manual_stop` 并且 `last_health_failure=null` 时，才能显式执行 `nmd macos daemon rearm-on-boot --after-manual-stop`。两种授权不能互换。限时到期、Mihomo 退出等其他抑制原因仍然生效。

仅已启用的 Rust 常驻版接受授权。必须已保存 `on_boot=true`，当前无接管、开机等待或待完成的回退，且接管预检通过。上次会话须同时满足 `phase=rolled_back`、`last_rollback_result=rollback_restored` 和 `rollback_checks=[]`。守护还会核对本次启动标识、会话凭证、固定快照及其 Tailscale 偏好和服务 DNS 记录。不要删除或手改会话、pin 或快照。

成功返回 `boot_rearmed`，随后应读到 `daemon.boot_rearm_pending=true`。命令保留上次停止原因和回退结果，不改开机策略，不切网。同一次开机重载不会启动接管。要撤销，执行 `nmd macos daemon rearm-on-boot --cancel` 并确认该字段为 `false`。撤销无需网络在线。另一次接管写入新会话后，旧授权也会失效。

只有开机时间和内核启动会话 UUID 均变化，守护才可使用这次授权。它在进入等待前就会消耗授权。新一次开机未启用策略、启动身份无法确认或恢复证据不再匹配时，守护拒绝接管。等待超时、取消或同次开机再次启动守护都不会重试。15 分钟内仍须满足登录、Tailscale 在线、代理 TCP 和连续三次就绪要求。进入 `active` 前仍要通过真实 IPv4 HTTPS 检查。开机接管没有 5 分钟试运行倒计时，如需停止用 `nmd macos daemon takeover-stop` 并核对原网。

启动和回退期间可以随时查询 `nmd macos daemon status`。预检期间仍显示最近确认的会话，启动记录落盘后才显示 `starting`。此时 `takeover_active=false`，即使 Mihomo 已启动，也要等所有就绪检查通过后才能视为接管成功。启动中请求停止会等待守护处理，原网恢复以回退结果和网络复查为准。

### 6. 记录版本

```bash
nmd apply
```

`refresh` 同义。它记录当前版本，不改 `on_boot`。还没安装守护时不执行 sudo。已经安装时，若这次重载需要地理数据，先补齐，再做只读预检，通过后才 `nmd macos daemon restart`（先 stop 再 start）。下载或预检失败则不 stop、不 sudo。进行中的接管会被这次 stop 回退。旧 Python 守护或已启用的 Rust 常驻版可按 `on_boot` 在真正的新一次开机开始接管；重启不会替换已安装的二进制。

Rust CLI 在回退检查通过并请求 `bootout` 后，会用 `launchctl print` 等待旧系统作业从 launchd 移除，最多等待 5 秒。作业仍在退出时不能直接 `bootstrap`。超时或状态不明时，`restart` 会报错并停止。先核对 `nmd macos daemon status` 和 `launchctl print system/io.github.zzzhty.nmd-daemon`。确认原网已恢复、旧作业已移除且安装仍有效后，才可用 `nmd macos daemon start` 加载已安装的守护。

#### 用户采集器和面板的更新

守护重载成功并记录版本后，`apply` 核对登录作业正在运行的程序文件与 `/Library/Application Support/nmd/nmd` 是否为同一份，再决定是否处理：

- 程序没变时不重启。作业没有加载或没有在运行时不启动。
- 程序已更换时，先确认 LaunchAgent 仍是安装时写入的文件，再用 `launchctl bootout` 卸载旧作业，确认移除后用 `launchctl bootstrap` 重新加载。这一步不用 sudo，不涉及守护、路由、DNS 或接管。面板会短暂断开。
- 重新加载后，在 20 秒观察窗口内确认同一 PID 运行当前安装文件至少 2 秒才算成功（状态查询本身有独立超时）。这只确认进程及文件身份，不代表采集或面板健康。

这一步失败时，`apply` 以退出码 1 结束，报告能够确认的作业状态；若卸载或加载超时、状态查询失败或作业归属不符，则停止重试，不推断旧进程仍在或新作业已停止。先只读核对 launchctl 状态，确认登录域、旧作业移除及安装文件可信后才手动恢复。守护和版本记录仍然有效，不要为此重跑 `nmd apply`，它会再次重载守护并回退接管。守护重载失败时不会处理用户作业。

需要手动更新时也要先卸载再加载，不要用 `launchctl kickstart -k`。登录时加载的作业会保留旧程序的签名约束，原地重启的第一次启动会被系统以 `Launch Constraint Violation` 终止，约 10 秒后才重试。

`nmd macos daemon restart` 只重载 root 管理器，不处理用户作业。

Linux 的 `apply` / `refresh` 仍是原来的资源下载和网络部署，不受这些 macOS 子命令影响。

## 可选：显式本机单次观测

下面的单次前台采样以当前用户读取真实接口及路由元数据，并写入临时状态目录。先审阅配置，
保持 `probes: []`，避免添加主动探测目标。执行时无需 sudo。

```bash
cd ~/Projects/network-monitor-and-diagnostics
nmd_state=$(mktemp -d "${TMPDIR:-/tmp}/nmd-local.XXXXXX")
./nmd monitor config-check --config examples/monitor-local.json
./nmd monitor run --config examples/monitor-local.json --state-dir "$nmd_state" --once
./nmd monitor status --state-dir "$nmd_state"
./nmd gui --state-dir "$nmd_state" --port 8765
```

去掉 `--once` 才会持续前台采样，Ctrl+C 结束；关闭 GUI 不会停止这个独立采集器。
`--state-dir` 必须由当前账户独占且目录为 0700、文件为 0600；读取者必须同 UID。
未指定路径时，Rust 源码入口使用绝对的 `$XDG_STATE_HOME/nmd-monitor` 或 `~/.local/state/nmd-monitor`。受管入口优先使用受信 `daemon.json` 的 `takeover.state_dir`，其次用安装记录中的 `stateDir`。如果首选目录属于 root 或不满足采集器的私有权限要求，用户采集器会改用同级的 `<目录名>-user`。该目录已有用户数据库时，默认快照与独立面板也读取它。显式 `--state-dir` 始终只使用指定路径，权限不合格就报错。

旧版出现 `PermissionError` 时，先确认用户采集器使用的目录。默认安装可用 `nmd monitor status --state-dir "$HOME/.local/state/nmd-monitor-user"` 读取。不要放宽 root 接管目录的权限。
开发验证请使用合成目标和配置，避免把真实网络配置或密钥作为测试输入。

## 原生网络与唤醒通知

普通用户在监控配置中显式设置 `"macos_readonly": {"enabled": true, "vps": null}` 后，持续运行的采集器会订阅 SystemConfiguration 的主网络、DNS、代理与链路变化，以及 IOKit 的唤醒完成通知。前台 `monitor run` 和用户 LaunchAgent 共用这条路径。默认配置、`--once` 和 root 进程不订阅。启用此选项也会开启原有的[只读采集](../apps/nmd/src/localobs/readonly.rs)，包括按配置执行的连通性检查。

用 `nmd monitor status` 查看 `collector.macos_events`。这里只保留最近一次观测，下一次采集器启动时清除旧值。写入提示失败时记录 stderr 警告，并尽力将原因写入 `collector.macos_events_error`；若数据库写锁也阻止错误记录，则在后续正常样本提交后重试记录。可选提示及错误写入均不等待 SQLite 写锁，已到期的采样优先处理。旧提示可能仍然存在，不代表当前状态。错误字段在下一次成功写入提示或采集器重新启动时清除。正常样本仍使用原有数据库等待和失败处理策略。

| 字段 | 含义 |
| --- | --- |
| `observed_at` | 读取本机状态的 Unix 时间（秒）。正在执行的探针结束后才处理积压通知。 |
| `network_notifications`、`wake_notifications` | 两类订阅各自是否可用。订阅失败时仍按原周期采样。 |
| `network_changed`、`woke` | 这次刷新收到的事件类型。首次读取时可以都为 `false`。后续从首条通知起合并 500 毫秒内的变化。 |
| `ipv4_primary`、`ipv6_primary` | 系统是否报告对应协议的主接口。读取异常为 `null`。有主接口不能证明互联网可达。 |

通知只刷新上述字段，不保存接口名、地址或原始通知，不追加探针样本、推进故障计数、更新 `last_sample_at` 或触发接管和恢复。提示写入失败不停止定时采样。样本写入失败和数据库损坏仍按原有错误退出。判断在线状态仍要看定时探针结果和采样时间。

## 平台实现与验证范围

`nmd` 用 Bash 解析命令链接，保留参数与 stdin，不依赖 GNU readlink。
[只读采集](../apps/nmd/src/localobs/readonly.rs)在显式开启后运行固定的系统查询。命令超时或输出超限只影响对应观测项。检查 `macos_readonly` 内各项状态，不能只看采集器的 `fresh`。
共享状态目录仍逐级 no-follow 校验所有权、私有权限、链接和目录身份；Linux 使用 procfs
描述符路径，macOS 使用 `/.vol/<device>/<inode>` 并先验证身份，保持目录改名后指向原对象。
Apple 将此路径机制定义为兼容行为，未来 OS 或部分文件系统可能不支持；此时失败关闭，
不静默改用可被重定向的原路径。机制来源见
[Apple XNU 路径解析](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_lookup.c)。
同 UID 的恶意进程和 root 仍不在现有信任隔离边界内；不为适配放宽权限。

可在仓库运行以下标准库测试；只读元数据全部使用 fixture，真实 HTTP 只访问回环测试服务：

```bash
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=tests:scripts python3 -m unittest \
  test_macos test_monitor test_observability test_dashboard test_review_regressions -v
node --check web/app.js
bash -n nmd
```

可选 Chromium 浏览器 fixture 仍使用原有 Playwright 工具链；没有现成依赖时跳过，不自动安装。
离线测试覆盖替身与回环交互。实机只读采集记录及待验收项目见 [共存实验](macos-mihomo-tailscale.md)。
默认路由计数限 IPv4。代理和 VPN 字段只提供可观测证据，应用实际路径与桌面壳运行还需实机核对。

Channel 扩展仍不开放 macOS 来源配置：`nmd channel` 与 `nmd source` 均提前拒绝，
GUI 的 `channel_management` 为 false，新建/重命名接口在读取私有来源前拒绝。
`gui --dry-run` 与 `monitor status --dry-run` 不读取真实通道，也不会因为新通道模型开始自动探测或切换。
