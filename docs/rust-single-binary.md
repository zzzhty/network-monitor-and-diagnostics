<a id="把-nmd-收成一个-rust-二进制"></a>

# NMD 应用架构与 Rust 迁移

<a id="全仓库移除-python-依赖"></a>

## 应用架构与迁移范围

**目标**　各平台的应用逻辑统一在 [Rust 核心](../apps/nmd/src)实现。CLI 与回环面板共用业务规则、配置校验、权限检查和错误处理。平台模块适配 systemd、launchd 和 Windows 计划任务。Bash 与 PowerShell 负责启动、安装和调用系统工具，已有部署脚本的职责见[当前运行形态](#当前运行形态)。

**数据与界面**　采集器写入 SQLite，面板后端提供快照和受控操作。浏览器与 Tauri 2 桌面壳共用同源回环 API 和静态资源。前端逐步统一到 Svelte 5 与 TypeScript，现有 JavaScript 的范围见[桌面与面板目标架构](#桌面与面板目标架构)。

**验收边界**　按应用实际执行的路径验收，包括错误处理、后台服务和独立恢复。已迁移路径不得新增解释器依赖或失败时回退到 Python。[测试、CI 与工具](#测试ci-与工具的边界)可以继续使用 Python。

**此前清理检查点（2026-12-15）**　[面板](../apps/nmd/src/panel.rs)已移除解释器桥接。[本机服务回归](../apps/nmd/tests/local_setup.rs)覆盖资产下载、配置注入、旧端点、退出节点、服务状态和 DNS 清理。[引导域名检查](../apps/nmd/src/bootstrap_dns.rs)供系统解析和隔离解析器共用。[图标工具](../apps/nmd/examples/build_icons.rs)与[故障演练](../apps/nmd/examples/live_proxy_failure.rs)的离线测试在 `apps/nmd` 运行 `cargo test --locked --examples`。实网演练仍须另行授权。仓库还保留 19 个 Python 脚本和 32 个测试及夹具文件。

<a id="rust-部署后的收口顺序"></a>

### 平台进度与优先级

| 平台 | 当前运行路径 | 后续工作 |
| --- | --- | --- |
| macOS（优先） | 普通命令、管理安装、常驻守护和固定快照独立恢复已使用 Rust。有匹配产物时前台实验接管及旧守卫的帮助和参数结构校验已原生化，合法执行仍调用 Python。 | 按[阶段 12](#阶段-12-macos-执行顺序)验证独立恢复、迁移前台控制器，在隔离 Mac 上核对开机、唤醒、异常退出和网络恢复。 |
| Linux | 当前布局的 CLI、采集、面板、出口管理和安装升级已完成 Rust 迁移。目标机使用匹配提交的发布产物。 | 已退出 Python-only 安装兼容；保持原生安装的升级、权限、现有私有状态及恢复。可选的 [Tailscale 观察与受控恢复](../runbook.md#linux-tailscale-断联检测与受控恢复)独立运行，默认不安装。 |
| Windows（后续） | 源码入口可启动 Rust，安装器、已安装命令和计划任务仍需 Python。 | 交付同提交的可信 `nmd.exe`，迁移安装、命令和任务，覆盖旧任务升级、登录触发、ACL、重解析点、失败回退和卸载。 |

2026-12-25：Linux 已完成部署，退出旧 Python-only Unix 启动与安装兼容，退役 Linux `adopt` 旧布局采纳命令。仅有旧 Python manager 的检出不再作为 Linux 原生检出识别；源码与流式安装均要求匹配 Rust 产物，缺失时拒绝而非调用解释器。保留当前 Rust 安装的更新、SQLite 历史与私有状态、scope 归属保护和失败恢复。旧 Python 实现仅在 macOS、Windows 和对照测试仍有调用方时保留。VPS 独立命令保持原有职责。

### Linux 验收范围

**Linux 验收范围**　下表只覆盖 Linux。其他平台的实机结果单独记录。

| 已验证的范围 | 尚未验收 |
| --- | --- |
| [采集与探针](../apps/nmd/tests/phase3.rs)在隔离目录写读 SQLite，空注册表清理旧状态，运行中策略与旧实现对照。 | 其他操作系统的实机解析器、根证书、采集服务和中断恢复。 |
| [出口管理](../apps/nmd/src/egress/tests.rs)覆盖私有注册表、受限导入、刷新回退、策略抢占、读回与脱敏。合成控制器 13 轮对照中，状态、事件、写入与旧实现一致。v1、v2 策略保留失败计数和待回读状态，明确写入后才升级。断网回环 TLS 代理完成两节点共 36 次模拟请求并恢复选择。两份提供者文件和渲染的配置与原实现一致，权限为 `0600`。 | 真实订阅和吞吐测量、全部历史文档兼容性、授权部署与真实网关。旧注册表中未配对的 UTF-16 码元支持 CLI 只读报告，写入时拒绝有损转换。 |
| [面板](../web/src/read.ts)通过浏览器夹具与 Rust 服务联测，回归覆盖切换后迟到的旧轮询、过期样本和能力响应损坏。Linux 的 Xvfb 会话验证了 Tauri 新建与复用面板、退出只回收自建服务、缺少 CLI 时显示错误窗口。 | 实机托盘与通知、写入表单组件化、macOS 和 Windows 窗口。 |
| [Linux 发布与更新](../apps/nmd/src/release.rs)在无解释器、无 Cargo 的断网环境完成个人安装、流式安装、旧版升级、历史续写和同版本修复。覆盖中文及空格路径、权限掩码 0002 与 0077、产物错版、Git 合并失败和强制中断后重试。构建机拒绝损坏的旧脚本。 | 发布渠道和来源认证。提交标记只核对版本。 |
| [Linux 服务](../apps/nmd/src/scope_install.rs)在真实 systemd 用户会话用独立临时单元启动、重启、停止。两次运行均确认可执行文件路径与 SQLite 新样本。断网容器真实创建专用账户并运行采集，卸载保留配置和历史。 | 容器里的 systemctl 使用命令替身，未接管宿主机系统服务。 |
| [桌面管理与引导](../apps/nmd/src/linux)验证实际构建安装、自启、路径变更、外来文件拒绝、卸载、端点输入和错误。隔离的管理员程序完成私有配置与提供者文件渲染。图形授权用替身检查拒绝、失败和成功。 | 真实 polkit 交互、桌面托盘通知、网络部署和实网验收。 |

**复验与后续**　从干净的 Linux 目标提交运行 `./scripts/build-nmd.sh` 和 [发布回归](../tests/linux-release.sh)。该测试用本地 Git 远端和解释器替身检查安装、错误路径与恢复，另需用确实没有解释器的环境检查运行过程。安装与恢复步骤见 [Linux Rust CLI](linux.md#linux-rust-cli) 和 [运维手册](../runbook.md#linux-管理员程序)。后续优先验证 macOS，保留旧版回退窗口。

### 阶段 7 执行入口

在 Linux 的独立源码检出根目录以普通用户执行以下命令。Python 用于旧行为对照。先确认 `version --build` 输出的提交与 `git rev-parse HEAD` 一致，避免误测旧产物。

```bash
./scripts/build-nmd.sh
./nmd version --build
git rev-parse HEAD
(umask go-w && cd apps/nmd && cargo test --locked --test phase3)
python3 -m unittest discover -s tests -p 'test_socket_probe.py'
```

1. 在[采集集成测试](../apps/nmd/tests/phase3.rs)覆盖下表。每个场景用独立的临时 `HOME`、`XDG_CONFIG_HOME`、`XDG_STATE_HOME` 和权限为 `0700` 的空来源目录。执行 `monitor run --once --config FILE --sources-dir DIR`，在同一环境执行 `monitor status`。另用 `monitor status --state-dir DIR` 与 `machine status --state-dir DIR` 核对显式历史目录。不要使用已安装的服务或真实来源。
2. [采集器](../apps/nmd/src/collect.rs)调用 [Rust 自动策略](../apps/nmd/src/egress/policy.rs)。安全的空来源目录会把 SQLite 的 `auto_runtime` 设为 `{}`、`auto_fault` 设为 `null`。另测注册表存在、权限异常、符号链接和损坏数据。用[合成控制器](../apps/nmd/src/egress/tests.rs)验证变更后的策略和人工选择优先。
3. [套接字探针](../apps/nmd/src/socket_probe.rs)由同一个二进制的短生命周期子进程执行。用 `strace -f -e trace=execve,execveat` 跟踪合成场景，再在无解释器环境复测。逐项检查样本和进程，保留脱敏结果。通过[仓库检查](../AGENTS.md#当前验证要求)后更新检查点。

| Linux 场景 | 预期子进程数量 | 验收，均不得启动 Python |
| --- | --- | --- |
| 仅被动采集 | 1 次，来自 `auto_evaluate` | 写入本地样本，保持自动策略关闭时的状态语义 |
| 仅增加 DNS 探针，目标 `127.0.0.1` | 2 次，另一次来自套接字探针 | 成功，计时只含 `dns` |
| 仅增加 TCP 探针，回环端口正在监听 | 2 次 | 成功，保留解析、连接和总耗时 |
| 仅增加 TLS 探针，回环端口返回明文 | 2 次 | 失败，错误为 `tls_error`，不泄漏对端信息 |

隔离验证应确认四种场景均未启动 Python，样本符合上表预期。用命名管道阻塞 `/etc/hosts` 时，1 秒预算加父进程 0.5 秒余量后记录 `timeout`。与旧实现逐轮比较合成控制器的选择、事件和运行状态，覆盖写锁占用、控制器故障、切换后回读、恢复、全部失败与人工暂停。没有触碰已安装的服务和真实出口。Linux 的子命令帮助、参数错误和未知命令均在 Rust 中处理。macOS 与 Windows 尚未执行这组无解释器验证。

### 产品迁移

阶段编号沿用原计划，用于追溯各批次的验收范围。执行优先级见[平台进度](#平台进度与优先级)。各项先以现有实现和独立场景确认行为，再切换调用方。保留[已有兼容约束](#必须保持不变的行为)。中途失败时保留上一个可用版本和原有私有状态。macOS、Windows 旧入口仍有产品、回退或测试调用方时继续受原检查保护。[前端迁移](#前端迁移与验收)随阶段 7–12 推进。

| 阶段 | 改动范围 | 通过条件 |
| --- | --- | --- |
| 7 采集 | `collect.rs`、`runner.rs` 和 `bridge.rs`。原生实现 DNS、TCP、TLS，空来源目录不启动策略桥接。HTTP 保留 curl。 | 用 [套接字用例](../tests/test_socket_probe.py) 核对单次解析、IPv6/IPv4 回退、总超时、阻塞解析回收、SNI、证书验证、累计计时、停止和脱敏。已有注册表仍能启用自动策略，损坏或不可信的文件不会被当作空注册表。 |
| 8 出口管理 | 将 `egress_sources.py`、`egress_bench.py`、`egress_diagnose.py` 和 PyYAML 的受限导入迁入 Rust。CLI、面板、采集器和部署渲染共用同一实现。 | 合成控制器覆盖导入、刷新、选择、测速、诊断、自动切换与恢复。核对旧策略迁移、写锁、并发选择、期望出口 IP、失败分类、事件保留和凭据脱敏。覆盖启用策略的真实执行分支，不能靠返回空结果通过。 |
| 9 公共入口与发布 | 覆盖 `dispatch.rs` 的委托命令、帮助和错误路径、桌面管理、`checkout.rs` 对 `manager.py` 的定位依赖、`lifecycle.rs` 的 Python 编译检查与 `scope_install.rs` 的错误解释。让安装与更新取得可验证、与版本匹配的二进制。 | 空白安装、旧版升级、异常中断、卸载和回退都可复现。保留 CLI 参数、退出码、JSON、PID、权限及私有状态。缺失、过期或不可信的产物须明确失败并提供恢复办法。禁止 root 执行用户检出产物。 |
| 10 Linux | 替换 `install.sh`、`local-setup.sh` 内嵌 Python、`check-tailscale-dns.py`、面板提权和 systemd 管理路径。覆盖个人和系统安装。 | 隔离演练旧 Python 单元升级、重启、回退和历史续写。用替身验证部署、验收失败、已选择 exit node 时拒绝启动及多来源切换。更新代码不应用网络。真实网关验收按[运维手册](../runbook.md)单独执行。 |
| 11 Windows | 迁移 `install.ps1`、`nmd.ps1`、已安装的 `nmd-entry.ps1` 和计划任务，去掉解释器发现与绑定。 | 在 Windows 上验证首次安装、含空格和非 ASCII 的路径、任务启动与登录触发、失败回退、卸载和 ACL。保留 Smart App Control、重解析点和不安全启动路径的防护。 |
| 12 macOS | 迁移引导、只读采集、预检、地理数据、出口读写、守护安装、特权重入、前台接管与独立回退。清除旧 plist 和 IPC 对 Python 的依赖。 | 默认构建仍不切网。验证受信安装、旧收据、开机就绪、睡醒、异常退出、同秒回退及失败后禁止再次接管。按[实机验收](macos-mihomo-tailscale.md#rust-隔离验收)执行。遵守阶段 5 的至少一个发布周期回退要求，证据不足时保留原恢复工具并标明未完成。 |

**产品验收**　在三端无 Python 环境分别验证源码与已安装入口、后台服务、面板、桌面壳适用功能、升级及回退。覆盖正常、错误和可选功能。检查子进程、动态加载及生成的服务命令，包含绝对路径、内嵌解释器和后备分支。仅清空 PATH、查看主进程或运行 `version --build` 都不足以通过。离线结果与实机结果分别记录，实机网络变更不纳入常规 CI。

### 阶段 12 macOS 执行顺序

本阶段尚未完成。源码构建、受管检出、系统安装的守护和桌面应用各有独立版本。先在源码检出执行 `cargo build --locked --manifest-path apps/nmd/Cargo.toml`，分别检查 `./nmd version --build` 与 `nmd version --build`。用两份 launchd 作业的实际程序路径、安装收据和守护 IPC 核实后台版本与接管状态。不要用 `apply` 更新守护二进制，重载会中断当前接管。

**前台迁移第一批**　匹配的 Rust CLI 已直接处理 `accept`、`takeover`、`rollback-watch`、`rollback-sentinel` 的帮助、必需参数、定时范围和快照名称等拒绝路径；合法请求仍交给原控制器，未切换特权执行或降低双守卫要求。

**前台准备与守卫**　普通用户执行 `macos foreground-prepare accept` 或 `macos foreground-prepare takeover` 时，Rust 根据本次请求补齐并校验地理数据，再执行接管预检。冲突或未知会阻断交接。通过只会输出供已安装程序暂存资源的参数，不会提权或切网。原生双守卫的回执区分本进程发起的恢复与其他进程已完成的恢复。

**下一批工作**　保留[独立恢复实机验收](macos.md#独立恢复实机验收)作为前置检查。在隔离机上核实旧会话已恢复、旧接管入口已停用，再按下文的手动试验验证前台生命周期和回执兼容性。满足切换条件后将[前台控制器](../scripts/macos_takeover.py)的 `accept`、`takeover`、`rollback-watch` 和 `rollback-sentinel` 迁入 Rust，同步切换 [Bash 入口](../nmd)与 [Rust 分发](../apps/nmd/src/dispatch.rs)。复用常驻守护的快照校验和回退逻辑，保留前台会话的信号、超时、守卫握手和控制器异常退出保护。验证预检失败时零网络变更、并发回退幂等和恢复不完整时拒绝再次接管。旧版显式恢复至少保留一个发布周期。

| 顺序 | 范围与进度 | 进入下一步前要验证的行为 |
| --- | --- | --- |
| 1 采集与查询 | [只读观测](../apps/nmd/src/localobs/readonly.rs)、[原生网络与唤醒通知](macos.md#原生网络与唤醒通知)、[状态目录](../apps/nmd/src/managed.rs)、[采集线程恢复](../apps/nmd/src/macos/installed.rs)已实现。 | 用独立 HOME 与状态目录分别开关 `macos_readonly`。在隔离 Mac 切换网络和睡醒后核对 `collector.macos_events`，确认不会额外采样。核对代理冲突、IPv6 解析器、最长路由、输出超限和脱敏。对比默认 `monitor status`、`machine status` 与显式历史路径。权限错误不能通过放宽目录权限解决。 |
| 2 用户命令和面板 | [用户 CLI](../apps/nmd/src/macos/cli.rs)提供顶层状态、守护帮助、初始化、开机策略、守护状态与停止接管。[出口读写](../apps/nmd/src/macos/exits.rs)和[套接字客户端](../apps/nmd/src/macos/ipc.rs)已原生化。 | 用临时配置和合成守护检查初始化拒绝覆盖、只改指定字段、拒绝链接和不安全权限。保存下次出口不启动接管。停止超时、回复超限或回退不完整均不得报告成功。实际停止只在隔离验收时测试。 |
| 3 安装前准备 | 普通用户直接执行的 [onboard](../apps/nmd/src/macos/setup/onboard.rs)、[macos preflight](../apps/nmd/src/macos/setup/preflight.rs) 和 [macos geodata ensure](../apps/nmd/src/macos/setup/geodata.rs) 已迁移。安装、重载和接管内部调用随第 4、5 批切换。 | 对照旧实现验证交互取消、目标和版本拒绝、只读预检的 0/1/3 退出码、下载校验、并发和失败保留旧文件。预检失败或未知不得提权或停止原守护。 |
| 4 安装和升级 | [桌面壳安装、卸载、状态与登录自启](../apps/nmd/src/macos/desktop.rs)、[更新检查与已校验发布版的安装和指定目录更新](../apps/nmd/src/lifecycle.rs)、[守护安装与卸载](../apps/nmd/src/macos/deploy.rs)、[启停、重载与接管](../apps/nmd/src/macos/control.rs) 已迁移。流式安装可显式提供已验证的发布版，代码快进仍需要目标版本对应的发布版。 | 在隔离安装中验证匹配构建、旧 plist 与收据、运行中拒绝覆盖、升级中断后恢复、历史续写。默认构建拒绝切网。root 只执行受信的已安装程序。核对新版桌面窗口、托盘、通知、面板复用和退出回收。 |
| 5 恢复与实机 | 已安装的 Rust 程序承担固定快照回退和常驻守卫。`macos rollback` 不经 Git、检出产物或套接字，直接路由到受信安装，只恢复会话 pin 对应的快照。前台接管、`accept` 及旧版的显式恢复仍依赖 Python，至少保留一个发布周期。 | 先按[独立恢复实机验收](macos.md#独立恢复实机验收)核对固定安装、会话 pin 和原网读回；再按[隔离验收](macos-mihomo-tailscale.md#rust-隔离验收)分别测主动重连、开机就绪、唤醒、守护中断、同秒回退和失败后拒绝重入。对照同次开机的 DNS、代理、双栈路由和实际请求。恢复不完整时停止部署，保留固定快照。 |

第 4 批用[隔离桌面壳测试](../apps/nmd/tests/macos_desktop.rs)检查归属冲突、目录大小写迁移和登录项。[macOS 发布回归](../tests/macos-release.sh)检查安装范围、版本匹配、旧入口恢复、待应用状态与损坏的守护收据。构建机仍校验旧脚本。守护重载复用第 3 批的检查。守护重启可以识别自己的接管，前台接管必须把同一现象判为冲突。活动状态未知时阻止停止和提权。最后在可本地恢复的隔离 Mac 上验证受信安装和桌面生命周期。

每批执行[当前验证要求](../AGENTS.md#当前验证要求)。源码验证使用匹配的 Rust 产物和禁止启动 Python 的环境，核对正常输出、错误响应和实际 SQLite 样本。真实无解释器机器上的安装与恢复、旧版回退窗口和实机网络演练仍是独立的关闭条件。

<a id="测试ci-与工具迁移"></a>

### 测试、CI 与工具的边界

Python 可长期用于集成测试、对照实现、夹具、[架构检查](../scripts/check_architecture.py)、[发布构建校验](../scripts/build-nmd.sh)和[开机验收](../scripts/macos_boot_acceptance.py)。Rust 模块优先用 Rust 测试覆盖。运行时若调用某个脚本完成安装、提权、服务启动或故障恢复，该调用仍计入应用迁移。

保留 [AGENTS.md 的验证要求](../AGENTS.md#当前验证要求)和[三平台 CI](../.github/workflows/offline-tests.yml)。替换检查时用独立预期验证成功与拒绝路径，覆盖退出码、隐私、权限、破坏性操作、跨平台命令、状态续写和故障恢复。保留对比度、平台文档和 Windows 启动安全等检查。证明等价后同步更新仓库规则、CI 和使用说明，禁止放宽架构基线或跳过平台。实网演练单独授权。

**完成条件**　逐平台确认受支持的应用路径在无 Python 环境中通过[产品验收](#产品迁移)，实机验证与兼容窗口均有证据。构建机和测试机可以安装 Python。保留有调用方的旧实现，删除前核对安装入口、服务定义、恢复依赖和对照测试。

## 桌面与面板目标架构

**当前状态**　[依赖清单](../web/package.json)锁定 Svelte 5.61.0 和 TypeScript 5.9.3，[桌面壳](../apps/desktop/src-tauri/Cargo.lock)锁定 Tauri 2.13.1。访问路径、空窗、探测与事件列表使用 Svelte。概览指标、主题、能力与快照响应校验已迁入 TypeScript。静态标题和样式继续由架构检查覆盖，写入表单、守护操作与轮询调度暂留在 [dashboard.js](../web/src/dashboard.js)。开发和构建方法见[桌面说明](desktop.md#构建面板)。

浏览器和桌面窗口打开同一个回环地址，使用同一份静态资源。没有桌面壳的机器也能通过浏览器使用后端开放的全部面板功能。

```mermaid
flowchart TD
    Browser["浏览器"] --> UI["Svelte 5 + TypeScript 面板"]
    Desktop["Tauri 2 系统 WebView"] --> UI
    UI -->|"同源 HTTP /api/*"| Panel["Rust 面板服务"]
    Panel -->|"读取快照"| DB[("SQLite")]
    Collector["Rust 采集器"] -->|"写入样本和事件"| DB
    Panel --> Core["Rust 配置、出口与平台管理"]
    CLI["nmd 命令行"] --> Core
    Core --> System["私有文件与系统服务"]
```

| 组件 | 职责与边界 |
| --- | --- |
| [Rust 后端](../apps/nmd/src/panel.rs) | CLI 和面板共用业务逻辑。后端负责采集、配置校验、写锁、权限检查、脱敏与恢复。保留回环监听、Host 与 Origin 校验、请求体限制和内容安全策略。 |
| Svelte 5 + TypeScript | 在 `web/` 内按页面拆分组件。统一的 TypeScript 客户端处理请求、响应校验、超时与错误。根据 `/api/capabilities` 显示操作，能力未知时禁用写入。轮询不得覆盖未保存的编辑或较新的操作结果。 |
| [Tauri 2 桌面壳](desktop.md) | 独立的 `nmd-desktop` 管理窗口、托盘、通知和本地错误页。优先复用已识别的面板，只回收自己启动的子进程。所有业务写入走同一 HTTP API，页面无需 Tauri 专用 IPC。 |
| [SQLite 与私有状态](mvp.md) | Rust 采集器写入历史，面板后端读取快照。保留现有库、事件、空窗、保留策略和采集锁。配置与来源注册表沿用原有私有文件。页面和桌面壳不直接访问数据库或凭据。 |

### 前端迁移与验收

1. **阶段 7–8，先固定接口，再迁移只读页面。** 以 `/api/capabilities`、`/api/snapshot` 和现有错误响应为准定义类型，保留 `schema_version` 与 `native_desktop` 语义。先迁移概览、探测明细、事件记录和主题切换。覆盖空数据、过期样本、观测空窗和服务断开，区分探测失败与没有观测结果。
2. **阶段 9，交付静态资源并单独升级桌面壳。** 前端构建使用锁定依赖，Node.js 只用于开发、构建和测试。安装与更新取得和后端匹配的预构建资源，用户无需运行前端开发服务器或安装 Node.js。首版沿用 `/`、`/app.js`、`/style.css`、`/logo.png`，保持 Rust 与过渡期 Python 服务的资源白名单一致。保留独立的 `desktop-error.html`。单独验证 Tauri 2.12.4 到 2.13.1 的升级，Tauri 3 预览版不在本轮范围。
3. **阶段 10–12，按平台迁移写操作。** Linux 验证出口、自动策略与显式授权部署。Windows 和 macOS 验证监控配置编辑。macOS 守护面板另验停止接管和保存下次出口，保存操作不得启动接管。使用合成服务验证拒绝、超时和重复提交，保留只读与演示模式。
4. **分批验收。** 每批页面先通过 [Playwright 用例](../web/tests/dashboard.spec.cjs)，再用 Rust 面板服务验证实际构建产物。脚本与样式从同源文件加载。将页面移入组件前，先确保静态检查仍能检查文字和样式，避免只检查空挂载点。浏览器继续在亮暗主题下检查导航序号、弱化文字和页脚的 WCAG AA 对比度。阶段 13–14 替换检查工具时沿用这些场景。

桌面壳继续在三平台构建和测试，在已支持安装的 Linux 与 macOS 上实测窗口、托盘、通知、复用已有服务和退出回收。浏览器测试与桌面实测分别记录。前端切换失败时恢复上一套兼容静态资源，桌面壳升级失败时恢复旧壳。两种回退均保留采集服务、SQLite 和网络配置。

## 当前运行形态

Linux 在目标检出根目录运行 `./scripts/build-nmd.sh` 构建 release，加 `--debug` 构建 debug。
脚本只在构建进程中收紧组和其他人的写权限，保留调用者更严格的权限掩码。它在临时目录里重新编译，校验权限和构建提交后原子替换目标文件。构建或校验失败时保留原产物。
直接运行 Cargo 会继承当前 umask，也可能复用已有产物。若出现组可写的产物，请用脚本重新构建对应版本。不要直接给来源不明的文件改权限。

系统采集器以 `nmd-monitor` 身份读取 root 拥有的 `/opt/nmd`。Linux 入口确认 `/`、`/opt`、`/opt/nmd` 和 `/opt/nmd/.git` 都是 root 拥有、组和其他人不可写的真实目录后，仅在本次读取 HEAD 时向 Git 传入 `-c safe.directory=/opt/nmd`。个人检出沿用 Git 默认的属主检查。无法读取 HEAD 时，入口不会选择 Rust 产物，也不会修改全局 Git 配置。

Linux 和 macOS 的 Bash 入口解析符号链接，执行前再次用绝对路径读取 UID。普通用户只运行当前提交对应的普通可执行文件，拒绝符号链接和组或其他用户可写的产物。按 release、debug 的顺序查找，每个目录先看 `nmd`，再看 `nmd.exe`。当前布局普通命令没有匹配产物时明确失败。仅 macOS 前台接管及旧守卫保留显式兼容入口；不再接受没有原生项目的历史布局。独立恢复走受信安装，不回退到 Python。

Linux 安装与更新由[生命周期模块](../apps/nmd/src/lifecycle.rs)处理。跨检出安装使用构建机在干净目标提交上完成语法校验的 release。更新先检查独立候选工作树，再放置目标入口并快进。合并失败恢复旧入口与待应用状态。中断后如果版本不匹配，从目标发布检出重跑 `./nmd update --home 安装目录`。安装端不编译 CLI，也不执行候选版本的 Python 文件。

Linux root 不执行检出里的构建产物。系统管理、特权渲染和 Tailscale 检查使用[独立管理员程序](../runbook.md#linux-管理员程序)。系统采集仍以专用账户运行，要求入口与父目录由 root 控制。普通用户安装不自动写入管理员程序。

Windows 源码入口是 `nmd.cmd` → `nmd.ps1`。合格的 `apps\nmd\target\release\nmd.exe`（否则 debug）存在时启动那份文件，并设置 `NMD_REQUIRE_SAFE_PYTHON=1`。合格指普通文件、不是重解析点、构建提交与检出一致，且不落在 `Find-NmdPython` 已经拒绝的 `.local\bin`、`WindowsApps` 或 uv venv 跳板路径。能找到安全解释器时把它的 `sys.executable` 写入 `NMD_PYTHON`。二进制在 Windows 上委托和面板桥接都只用这个选择：合格的绝对路径就用它。`NMD_REQUIRE_SAFE_PYTHON=1` 且没有合格解释器时，这两处都不搜索 `PATH`。没有打开安全模式时，桥接的 `PATH` 查找仍会跳过 `.local\bin`、`WindowsApps` 和 uv venv 的 `Scripts\python.exe`。没有安全解释器时，委托直接失败，不启动被拦的跳板；不需要 Python 的原生命令仍然运行。没有合格 `nmd.exe` 时，入口仍是 `Find-NmdPython` 加 `scripts\manager.py`。

Rust 采集器在三端使用同一份 DNS、TCP、TLS 探针代码，HTTP 继续调用 curl。Linux 面板的来源列表、新增、改名、选择、单节点测速和自动策略配置与采集器共用 Rust 注册表。订阅刷新、诊断、串行测速、部署前渲染和出口校验也有 Rust 实现。图形部署使用固定的 pkexec 入口，部署验证成功后才执行指定节点选择。Linux 部署脚本调用受信 Rust 程序，缺失时停止。

未迁移平台的委托仍由 `scripts/manager.py` 分发。Linux 上二进制对 `apply` 仍执行 `local-setup.sh`，由它做 mihomo、DNS 和 systemd 的变更。采集循环和回环面板由二进制提供；对应的 Python 模块留在树上。

| 角色 | 谁把它拉起来 | 实际执行的文件 |
| --- | --- | --- |
| Linux 源码 CLI | 用户执行 `nmd` | Bash 入口执行匹配的 Rust 产物。失败不委托解释器。 |
| macOS 源码 CLI | 用户执行 `nmd` | 普通命令要求匹配的非 root 构建产物。前台接管、验收及旧守卫保留 Python 控制器。`macos rollback` 只执行受信的已安装 Rust 程序。 |
| Windows 源码 CLI | `nmd.cmd` → `nmd.ps1` | 合格的 `nmd.exe`，否则 `Find-NmdPython` 选中的 `python.exe` + `scripts/manager.py` |
| Windows 已安装命令 | `%LOCALAPPDATA%\nmd-bin\nmd.cmd` | 安装时生成的 `nmd-entry.ps1` 仍启动记下的解释器 + `scripts/manager.py`。安装不编译 Rust。 |
| Windows 计划任务 | 任务 `\NMD\Monitor` | 仍是记下的解释器 + `scripts/observability.py` `monitor run` |
| Linux 采集器 | systemd 用户或系统单元 | `scope_install.rs` 生成使用安装入口的 `monitor run` 命令。Bash 进程通过 exec 换成 Rust 采集器。 |
| macOS root supervisor | launchd `KeepAlive`，`/Library/LaunchDaemons` | 新安装的 `ProgramArguments` 指向 root 拥有的 `/Library/Application Support/nmd/nmd`，参数是 `macos daemon supervise`。不指向检出里的 `target/debug` 或 `target/release`。`--home` 仍是安装树。旧 plist 在重新 `daemon install` 之前仍是当时的解释器 + `scripts/nmd_daemon.py`。 |
| macOS 用户采集器 | 用户 LaunchAgent | 同一个已安装二进制 + `macos daemon run-user`。预检仍接受旧的五参数 Python 形状。 |
| 本地面板 | `nmd gui`，或上面的 daemon 持有的回环 HTTP | 二进制提供 `web/`。`scripts/observability.py` 仍在，供 Windows 计划任务和尚未原生的委托。 |
| 桌面壳 | 可选的 Tauri 程序 `nmd-desktop` | 优先复用已有面板，找不到时启动 `nmd gui --port <port>`。不直接调用 `scripts/*.py`。`native_desktop` 仍是 false。 |
| VPS 上的 `nmd` | `vps-setup.sh` 复制到 `/usr/local/bin/nmd` | 独立的 shell，只有 `mihomo-update` 和 `geo-update`。家里的 `nmd` 不调用它。本阶段不改。 |

桌面壳在 `apps/desktop/src-tauri`，包名 `nmd-desktop`。它通过 Tauri 2 管理系统 WebView 和窗口。面板资源是 `web/` 下的静态文件，由 `nmd gui` 读取。

macOS 单次接管和验收是 `sudo nmd macos takeover|accept`，仍进入 Python；`nmd macos rollback` 只进入受信的已安装 Rust 程序。shell 在 euid 0 时不执行检出产物。非 root 时 `scripts/macos_takeover.py` 用绝对路径 `/usr/bin/sudo -- <trusted python> <script> …` 把进程换成 root。解释器要沿有限跳数的、属主可信的符号链接找到普通文件（uv 的布局）。root supervisor 和用户采集器的 plist 在 `daemon install` 时写好，之后不跟着 `PATH` 走。默认构建上的 `takeover.start` 仍返回 `prepare_unavailable`。独立恢复和旧版显式兼容路径见 [macOS 手册](macos.md#独立恢复)。

## 「单二进制」指什么

核心交付物为各平台构建的 `nmd` 或 `nmd.exe`，负责命令分发、诊断、采集、面板服务和平台管理。特权入口使用受信安装，不能用用户检出的产物代替。各平台仍在使用的兼容入口见[当前运行形态](#当前运行形态)。

以下组件独立交付。

- 桌面壳和面板静态资源按[目标架构](#桌面与面板目标架构)独立交付。
- `local-setup.sh`、`install.sh`、`vps-setup.sh` 是 shell。VPS 上的 `/usr/local/bin/nmd` 继续是 `vps-setup.sh` 的副本。家里的入口不能拿去覆盖 VPS 的命令。
- Windows 的 `nmd.cmd` / `nmd.ps1` 在有合格 `nmd.exe` 时启动它。没有这份文件，或命令仍要委托时，继续用 `Find-NmdPython` 挑解释器。智能应用控制要挡的是 uv 生成的 `python.exe` 跳板；Rust 构建的 `nmd.exe` 不是那条路径。脚本里不能出现命令行 `uv venv`。安装后的 `nmd-entry.ps1` 和计划任务在安装会编译并安装这份二进制之前，仍启动记下的解释器。

## 必须保持不变的行为

没在下面「刻意允许的差异」里点名的行为都要保持，并用测试锁住旧结果：

- 命令行参数、退出码和标准输出、标准错误的分工。管理错误是退出码 1，stderr 以 `ERROR: ` 开头。Linux 上未知命令是退出码 2。macOS 预检仍是 0、1 或 3。子进程失败时把那个进程的退出码传出去。
- JSON 的 `schema_version`、键顺序、2 空格缩进、`ensure_ascii=False`。`nmd machine capabilities` 的 `component` 仍是 `nmd-observability`，`native_desktop` 仍是 false。这个字段描述的是诊断组件，不是「仓库里有没有 Tauri 壳」。
- 文件格式：`monitor.json`、`daemon.json`、来源注册表、SQLite 快照、launchd plist、systemd 单元、`.git/config` 里的 `nmd` 段、回滚 pin 和快照 JSON。
- 已有的安全判断：接管变更白名单、占位地址 `203.0.113.20`、符号链接和祖先目录检查、解释器符号链接的跳数和属主、组或其他人可写则拒绝、回滚时 `198.18` 仍在则 `rollback_blocked_dirty_dns`、Windows 安装不用 `uv venv` 并保留 `python -m venv --without-pip`。
- 平台分工不变。macOS 和 Windows 默认是 monitor 和 diagnostics。与 Clash Verge Rev 一起用时，流量仍由 Clash Verge Rev 管理。文档里的「具体软件调研中，待定」和「Clash Verge Rev 配置校验（规划）」留在原处。

委托给 Python 时必须 `exec`（Windows 没有 `exec` 时才等待子进程并传回退出码），不能在 Rust 父进程下面挂一个 Python 子进程。桌面壳、sudo 重入和前台接管都靠 pid 不变：调用方启动的那个进程要变成最后的解释器。

## 迁移阶段

以下阶段 1–6 记录当时切换的范围与过渡约束。下文的阶段性委托、旧文件清单和验证步骤保留作历史记录。当前工作见[应用架构与迁移范围](#应用架构与迁移范围)，检查命令以 [AGENTS.md](../AGENTS.md#当前验证要求) 为准。

每一阶段都保留上一阶段的测试，并加上该阶段新行为的测试。没被该阶段替换的 Python 不删。已安装的 launchd、systemd 和计划任务在对应阶段明确切换之前不改。

### 阶段 1 — 前门（本变更）

新 crate `apps/nmd`，二进制名 `nmd`，与 `nmd-desktop` 分开。非 root 的 `nmd` 在检出里已经有一份普通、可执行、组和他人不可写的构建产物时，改 exec 这份产物。查找顺序是 `apps/nmd/target/release/nmd`，然后是同目录的 `nmd.exe`，再是 `debug` 的同样两个名字。符号链接、组或其他人可写、不是普通文件，都跳过。

二进制只原生回答恰好两个参数的 `machine capabilities`。其余参数，包括 `machine capabilities --help` 和 `--state-dir`，以及全部 `macos`、`apply`、`monitor`、`gui`，都用和今天相同的 `python3 -c` 小程序 exec 回 `scripts/manager.py`。

euid 0 不走构建产物。`sudo nmd …` 仍是原来的 Python 小程序。检出里的二进制自己若发现 euid 是 0，也不走原生分支，直接委托。阶段 1 不改 plist。当时 root supervisor 的 plist 仍指向 Python 和 `nmd_daemon.py`。阶段 5 才把新安装的 `ProgramArguments` 改到已安装二进制。

没有构建产物时，入口回退到 Python。`install.sh` 和 `nmd update` 不编译 Rust，所以还没在这棵检出里 cargo build 的机器行为不变。

Windows 的 `nmd.ps1` 不改。VPS 的 shell `nmd` 不改。桌面壳不改。

### 阶段 2 — 只读 CLI

把已经有黄金输出的只读命令搬进二进制：`version`、`help`、`monitor status`（含 `--dry-run`）、`monitor config-check`、`machine status`。先分平台锁住 `version`：Linux 要先过 `managed()`，macOS 不能写 `pendingApply`，多余参数仍是错误。写操作、安装、`apply`、`macos` 继续委托。

### 阶段 3 — 采集器和面板

把 `nmd_monitor.py` 的采集循环和 `observability.py` 的回环 HTTP 放进二进制。`nmd gui` 和 `nmd monitor run` 由这份文件提供，`web/` 仍从安装树读取。字节级对齐快照 JSON、错误 JSON 和 `/api/capabilities` 之后，再改 `install_scope.py` 写出的 `ExecStart` 和示例单元。桌面壳继续 spawn `nmd gui --port`，不改它的参数表。切换单元之前，旧的 Python `ExecStart` 仍能启动。

### 阶段 4 — Linux 生命周期

搬 `manager.py` 里的安装范围、更新和 `apply`。`local-setup.sh` 可以仍由二进制 exec，直到有单独的一步替换这段特权 shell。个人安装和系统安装的目录、属主和「系统代码不能由普通用户写入」保持原样。

### 阶段 5 — macOS daemon 与接管（最后）

最后搬 `nmd_daemon.py`、`macos_takeover.py`、`macos_prepare.py`、`macos_preflight.py`、`macos_geodata.py`、`macos_coexist.py`、`macos_readonly.py`。条件：

- 现有合成测试在 Rust 实现上通过，包括解释器符号链接跳数、白名单、脏 DNS 拒绝回滚、plist 参数身份。
- 新 plist 指向 root 拥有的已安装二进制，不指向检出里的 `target/debug` 或 `target/release`。
- 切换 plist 的那一版仍带 Python 实现。旧版 Python 恢复保留为[显式兼容入口](macos.md#独立恢复)。Python 至少再留一个发布周期，不在切换的同一个变更里删除。
- 不在本仓库的 CI 里对真实网卡、Tailscale 或 launchd 系统域做实验。睡眠唤醒和同秒重复回退仍按 `docs/macos-mihomo-tailscale.md` 的未核实项处理，不把它们写成已经通过。

阶段 5 本变更切换新安装的 plist，并保留 Python。已安装二进制只在它自己的路径是 `/Library/Application Support/nmd/nmd`、且属主为 root、不是符号链接、组和他人不可写时走原生路径。从它的父目录一直到 `/`，每一层也必须是真实目录、属主为 root、不是符号链接、组和其他人不可写；安装新建的目录按这个条件设好，已经存在但不满足的目录不改权限，安装和启动都拒绝。检出里的 `target/debug` 或 `target/release` 仍委托 Python；root 不执行那份文件，安装时只把它复制到已安装路径。`supervise` 和 `run-user` 留在这个进程里，这样 launchd 看到的参数和 plist 一致。非 root 的提权是 `exec` `/usr/bin/sudo -- <可信解释器> <脚本>`，不留下一个跳过 Python 回滚的 Rust 父进程。

已安装的用户 LaunchAgent 仍用可写的 `<state>-user` 兄弟目录采集，`monitor.json` 的修改时间变化后重启采集，并把守护状态、停止和出口保存接到同一条 UNIX 套接字和仍在树上的 Python 校验。默认构建的 supervisor 不开始新的接管。 获授权的 `takeover.start` 可在内存生成 Mihomo 配置及只读快照；未知路由、DNS、系统代理、服务 DNS 或不能指定原出口时拒绝。Rust 支持自定义出口组及规则，但拒绝修改 profile 的固定安全约束，包括 `dns-mode=disabled`；不静默回退默认规则。该候选不落盘、不启动 Mihomo，不等于已验证 `mihomo -t` 或已启动独立回滚保护。 已安装二进制有独立回滚进程入口：启动须匹配会话凭证与固定快照，控制器断开、心跳过期或达到试运行期限时只回滚该会话。旧守卫不能回滚新会话。父进程以新文件名原子落盘快照并记录未提交会话；两个独立守卫各自脱离控制器会话组，使用同一会话凭证、固定快照和独立心跳管道。只有双方都确认且仍在线，才更新兼容旧工具的 pin 并允许第一次变更。控制器发现任一失联即回滚；若控制器及其中一个守卫退出，另一个仍可通过 EOF 或租约过期恢复。已安装 supervisor 还持有 root 私有 controller.lock（不同 state 目录也不可同时启动另一个 native supervisor）；开始变更之前另将可信 state 的标准路径、设备/inode、watch ticket 与快照写入 root 私有 controller-authority.json；即便控制器遭 SIGKILL，其他 state 也不得接管，除非原会话已确认恢复完成或从未获得变更资格。原 state 可由现有 supervisor 恢复；目录、凭证或快照缺失/不匹配时拒绝移动 authority。这是 native 控制器的恢复门禁，不能替代 legacy Python watchdog 冲突检查。重复恢复由同一会话锁和凭证串行化；首次恢复前先持久化 needs_rollback 与触发原因，执行中断时幸存守卫继续原会话的幂等恢复。离线测试覆盖双握手、进程隔离、并发恢复及一个守卫死亡；不表示实机验收已完成。此 Rust 租约双守卫不是 Python accept 的 watchdog 专用 sentinel 状态机，后者仍待迁移。握手失败或试运行已过期时不调用变更；快照名冲突则拒绝覆盖。该顺序用离线子进程验证。实验启动链验证 root 所有且路径可信的 Tailscale/Mihomo、提供私有的地理数据、用禁网沙箱运行 `mihomo -t`；写入受管启动进程的身份后才放行 exec。回滚同时识别放行前与 exec 后的同一个进程，控制器若在记录前中断，启动进程收到 EOF 后退出。默认关闭切网。受管安装的 [Rust 常驻接管](macos.md#rust-常驻接管) 需要单独的 `macos-resident` 构建与 root 启用文件，支持手动限时、手动常驻和开机就绪等待。验收开关与正式开关不能混用。 Rust 也不以 root 执行普通用户可置换的 Homebrew 二进制；应提供通过校验的 root 所有产物，不回退到 PATH。驻留中检查 native DNS、出口、Tailnet 路由和系统代理开关；检测到唤醒就重新读回当前会话，状态不符则回滚，不启动新会话。自动重试只恢复原固定快照，未恢复就阻止下一次接管。真实启动只从系统 boot ID 领取一次，并在尝试前持久化，普通进程重启和唤醒都不会重复接管。开机接管有单独关闭的开关，安装保护不变。离线测试不能证明特定部署的开机、唤醒或驻留表现。 显式测试 `builtin_json_is_accepted_by_mihomo_in_a_network_denied_sandbox` 可用人工提供的二进制与离线地理数据检查渲染结果，不修改系统网络。默认构建的 `takeover.start` 通过只读检查后仍返回 `prepare_unavailable`，不清除 exit node。`active`、`starting`、`needs_rollback` 先走这份二进制里的回滚，回滚不是 `rollback_restored` 就留在 `needs_rollback`，并拒绝下一次 `takeover.start`。198.18 还在则 `rollback_blocked_dirty_dns`，不改 exit node。全局解析器集合对不上则 `rollback_incomplete`。新快照还比较解析器域名到服务器的映射；即使 IP 集合相同，域名映射互换也不能算恢复。旧快照保持原判定，仍需用实网查询验证。`guarantees_restore_if_watchdog_dies` 和 `guarantees_restore_if_watchdog_and_sampler_die` 仍是 false。回滚仅在进程仍为 root，启动时间、完整命令和受管工作目录均匹配，且是独立会话组首进程时尝试 TERM。身份不明或进程未退出则不报告已恢复。Supervisor 回滚只用该次会话记下的快照，不使用后来创建的快照或全局 pin。手动停止的结果在回包前写入会话文件；若 Tailscale 偏好或服务 DNS 的回读不一致，或快照中存在的 IPv4 默认路由或 Tailnet 路由在回读时缺失，则不能报告已恢复。路由回读不要求旧 utun 编号，也不替代真实连通性验证。完整的切网顺序仍是 `sudo nmd macos takeover`：shell 在 euid 0 时不执行检出产物，所以这条仍进入 Python。独立 `nmd macos rollback` 直接走受信安装，不触发旧 Python 入口。Python 至少再留一个发布周期，这个变更不删除它，也不改 `nmd.ps1`。

睡眠唤醒和同秒重复回退仍未核实。单元测试里的第二次回退不是真机上的同秒竞态。

Rust 守护重启时，先读取已有会话，再用固定快照恢复遗留的 `starting`、`active` 或 `needs_rollback`。恢复未完成仍是 `needs_rollback`；重启恢复保留已有的停用原因，已到期的试运行记录为 `rollback_after`，不会把旧期限带入下一次接管。会话文件不可信或解析失败时停在恢复入口，不把它当成空闲。

替换 Python 守护前，仍要证明：同一开机内的 KeepAlive 重启不重复接管；真正新开机只在 `on_boot` 启用且旧会话已安全恢复时启动；每次启动先完成快照、预检和独立回滚保护再变更网络；正常停止、异常退出、睡醒漂移和回滚失败都能验证路由、DNS、代理及 Tailscale 的实际结果。先用合成状态和注入的系统操作比对，再在可通过本机控制台恢复的独立 Mac 上验收。通过前保持 `on_boot=true` 的安装保护，不替换现有守护。

### 阶段 6 — 去掉默认的 Python 路径

`nmd.ps1` 改为启动 `nmd.exe`。入口脚本可以收成一行 exec。确认没有单元、plist、桌面壳或文档示例还调用 `scripts/*.py` 之后，再删除对应 Python。`native_desktop` 是否改为 true，跟 JSON 消费者和桌面壳一起改，不在删除 Python 时顺手翻转。

阶段 6 本变更只拿掉默认入口上的 Python。`native_desktop` 仍是 false。没有删除 `scripts/*.py`：下面每一份都还有调用方。VPS 的 `/usr/local/bin/nmd` 和 `local-setup.sh` 的网络变更不在本阶段。

已经切换的默认路径：

- Unix 入口用 `nmd_may_exec_checkout_binary` 在执行前复查身份、路径和权限。未知 UID 直接失败。root 不能运行用户检出里的二进制。
- Windows 入口仍用 `Find-NmdPython` 检查并绑定解释器。已启动的用户面板无需 Python 桥接，也不通过解释器访问 macOS 守护。
- Unix 委托仍是原来的 `python3 -c` 然后 `os.execv(sys.executable, …)`。不改成直接 `exec python3 scripts/manager.py`，以免 uv 的符号链接和接管重入不一致。二进制在 Windows 上仍等待子进程并传回退出码。Windows 文本输出仍是 CRLF，Unix 仍是 LF。

仍由 Python 执行，所以这些文件留着：

| 模块 | 还在被谁调用 |
| --- | --- |
| `scripts/manager.py` | Windows 安装与任务、历史检出、macOS 前台、旧版入口和对照测试 |
| `scripts/observability.py` | Windows 计划任务 `monitor run`；安装范围仍要求这份文件存在 |
| `scripts/nmd_monitor.py` | 安装范围仍要求这份文件存在；委托和测试 |
| `scripts/install_scope.py` | 委托到 `manager.py` 的安装命令；系统前门检查的 Python 实现与 Rust 并列保留 |
| `scripts/nmd_platform.py` | `manager.py` 与能力 JSON 的对照测试 |
| `scripts/nmd_windows.py` | Windows 安装入口、计划任务文本 |
| `scripts/nmd_onboard.py` | 兼容入口的引导命令和测试 |
| `scripts/nmd_daemon.py` | 旧 plist、旧控制器和恢复兼容测试 |
| `scripts/macos_takeover.py` | `sudo nmd macos takeover`、`rollback`、`accept`；非 root 的 sudo 重入；已安装二进制回滚不能恢复时的操作步骤 |
| `scripts/macos_prepare.py` | 前台接管和旧控制器的配置与快照 |
| `scripts/macos_preflight.py` | 兼容入口、守护生命周期、安装与前台接管的预检和测试 |
| `scripts/macos_geodata.py` | 兼容入口、重载、守护和前台接管时的准备和测试 |
| `scripts/macos_coexist.py` | prepare、takeover、daemon 导入 |
| `scripts/macos_readonly.py` | 阶段 6 曾由二进制桥接调用。阶段 12 的原生采集已切换，显式观察、兼容入口和测试仍使用它 |
| `scripts/egress_sources.py` | 旧管理器和测试。Linux 部署入口只用 Rust。 |
| `scripts/egress_diagnose.py` | 旧 Python 面板和测试 |
| `scripts/egress_bench.py` | `egress_sources.py` |
| `scripts/check_architecture.py` | CI 与仓库约束 |
| `scripts/macos_boot_acceptance.py` | 隔离开机验收控制器和回归测试 |

文档里的 `python3 scripts/macos_*.py` 示例仍指向这些文件，所以不能在同一变更里删掉。systemd 示例单元和桌面壳已经不把 `scripts/*.py` 当命令。新安装的 plist 指向已安装二进制。Windows 计划任务和 `nmd-entry.ps1` 仍调用 Python，因为安装不会 `cargo build`，安装树里不一定有 `nmd.exe`。把这两处改成二进制要和「安装产物里放一份审查过的 `nmd.exe`」同一次做，否则已安装的 `nmd` 和采集任务会断。

源码版本与运行产物分开：`nmd version` 仍按原契约打印检出的 Git 提交。用 `nmd version --build` 查看所选执行路径：Rust 打印 `NMD_BUILD_REVISION=<提交>;`，Python 回退打印 `NMD_BUILD_REVISION=python;`。同一提交的未提交源码改动不包含在该身份中；开发时仍需在改完后重建。它不是产物签名或特权信任凭证。macOS 已安装守护的升级与旧 plist 迁移见 [macOS 安装步骤](macos.md#4-安装并加载)。

macOS 特权接管与回退按阶段 5 再留至少一个发布周期。本阶段不删除 `macos_takeover.py`，不把 `sudo nmd` 指到检出产物，也不把 `prepare_unavailable`、exit 列表或非 root 提权改成没有 Python 退路的实现。

### 不在上述阶段里的壳

VPS 的 `/usr/local/bin/nmd` 保留独立职责。Linux 的 `local-setup.sh` 属于阶段 10，普通用户可复用通过前门校验的 Rust 产物，root 禁止执行用户检出产物。

## 第一阶段刻意允许的差异

以下记录阶段 1 的过渡行为。新版 Linux 和 macOS 检出以[当前运行形态](#当前运行形态)为准。

1. 非 root 且检出里有合格构建产物时，`nmd` exec 该产物，而不是直接 exec `python3`。产物再按上面的规则委托 Python。调用方的 pid 在委托之后仍是解释器。
2. 恰好 `machine capabilities` 两个参数时，由 Rust 写出 JSON，不调用 Python。正文等于 `nmd_platform.capabilities()` 经 `json.dumps(..., ensure_ascii=False, indent=2, allow_nan=False)` 再 `print`。Unix 上 `print` 保持 LF，二进制也写 LF，按字节比较。Windows 上现有产品是 `nmd.ps1` 调用的 Python，文本模式 `print` 把每个 LF 写成 CRLF；这个二进制在 Windows 上同样写 CRLF。仓库里的 `nmd` 脚本仍是 LF。Windows 检出若因 `core.autocrlf` 变成 CRLF，只在 Windows 的测试比较里把 CRLF 折回 LF，不因此接受 Unix 输出里的 CR。
3. euid 0 不执行构建产物。`sudo nmd macos takeover|rollback|accept` 和今天一样进入 Python。不要 `sudo apps/nmd/target/*/nmd`。
4. 符号链接、组可写、他人可写的产物被忽略，接着找下一份，否则回退到 Python。现在只在构建提交匹配当前检出时比较 `release` 和 `debug` 的优先级。更新源码后重新构建；若只有旧或未知产物，入口会提示并回退。
5. 没有产物时，入口就是原来的 Python 小程序。
6. 委托时找不到 `python3`，退出码 127，stderr 以 `ERROR: ` 开头。这和 Bash `exec python3` 找不到程序时的 127 同一约定。
7. Windows 产品入口不变。二进制在 Windows 上用等待子进程代替 `exec`，因为系统没有 `exec`。阶段 1 不把 `nmd.ps1` 指到 `nmd.exe`。

## macOS 特权接管与回退的风险

阶段 1 的做法是不把这条路径放进 Rust。下面这些是后面阶段仍要守的约束，避免前门的接法把它们提前碰坏。

进程形象。接管的重入执行的是 `sudo -- <python> <macos_takeover.py> <args>`，python 来自 `_trusted_interpreter()`，不是 `PATH` 里的名字。阶段 1 的委托仍走 `python3 -c` 然后 `execv(sys.executable)`，所以 `manager.py` 看到的 `sys.executable` 和今天一致。若改成 Rust 直接 `exec python3 scripts/manager.py`，uv 的符号链接会和已修过的重入检查不一致。

pid 和信号。前台接管的回滚在进程的 `finally` 里。桌面壳只回收它 spawn 的那个子进程。Rust 若 `spawn` Python 而不是替换自己，父进程会变成一个不执行回滚的 Rust 进程，子进程才是 Python。阶段 1 在 Unix 上使用 `exec`。当前 Linux 测试检查额外参数和其他平台命令不会触发解释器。

root 和构建目录。`target/` 在用户可写的检出里，不是安装时审过的根属主文件。`sudo nmd` 若 exec 这份产物，就等于 root 运行用户目录里的二进制。阶段 1 用 `/usr/bin/id -u` 判断，不用 `PATH` 里的 `id`。只有非 0 uid 才 exec 产物。二进制内部再次拒绝 euid 0 的原生分支，避免有人直接运行产物时把 `macos takeover` 当成已实现的命令。这不能防住「被人换掉的二进制故意不理这个判断」，所以 shell 入口在 root 下根本不 exec 它。

plist 是安装时的快照。阶段 1 不改这些字符串，不 `bootout`，不 `kickstart`：当时 `root_plist_text` / `user_plist_text` 把解释器、`nmd_daemon.py`、`--config` 和 `--state-dir` 写进 `ProgramArguments`。阶段 5 把新安装改成已安装二进制，并同时改预检：旧的五参数 Python 形状仍然算本采集器，新的八参数形状只有在第一项正好是 `/Library/Application Support/nmd/nmd` 时才算。`target/debug` 和 `target/release` 是 `wrong_instance`。正在运行的参数仍要和这份 plist 的 `ProgramArguments` 逐项相等。

回滚的失败模式不能在半次移植里变松。`198.18` 还在就不改 exit node。快照里的解析器集合对不上则 `rollback_incomplete`，daemon 留在 `needs_rollback` 并拒绝下一次 `takeover.start`。watchdog 和 sentinel 同时死亡时，`guarantees_restore_if_watchdog_dies` 与 `guarantees_restore_if_watchdog_and_sampler_die` 仍是 false。阶段 5 之前不要用 Rust 重写这条状态机，也不要在 Rust 里「先停掉 Python supervisor 再试」。

同秒两次回退、睡眠唤醒、以及常驻路径在真机上的正式验收，文档里仍是未核实。迁移不能把这些写成已由单元测试覆盖。

## 每阶段如何验证

以下为阶段 1–6 的历史验证记录。当前验收见[产品迁移](#产品迁移)和[仓库验证要求](../AGENTS.md#当前验证要求)。

阶段 1（当时的 CI 作业 `nmd-cli`，以及原有的 Python 作业）：

- `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`，目录 `apps/nmd`。
- `python3 -m unittest discover -s tests -p 'test_*.py'`。
- `python3 scripts/check_architecture.py`。
- `bash -n nmd`。
- 有 debug 产物时，`./nmd machine capabilities` 的标准输出与 `nmd_platform.capabilities()` 的 JSON 一致，且不会执行 `PATH` 里的 `python3`。`./nmd typo` 仍得到原来的退出码和「未知命令」或平台拒绝。
- 原有 `desktop-shell` 作业继续覆盖 `apps/desktop/src-tauri`。阶段 1 不改那个 crate。

阶段 2：为每个新原生命令保存 Python 黄金输出（按平台分文件），Rust 输出必须相同。多出来的参数必须仍落到 Python，退出码相同。

阶段 3：现有 `tests/test_observability.py`、`tests/test_monitor.py` 和 `web/tests/dashboard.spec.cjs` 对 Rust 面板再跑一遍。systemd 单元文本的测试在切换 `ExecStart` 的同一个变更里更新。切换前的单元文本测试保持旧字符串。

阶段 4：`tests/test_lifecycle.py`、`tests/test_scope_lifecycle.py`、`apps/nmd/tests/local_setup.rs` 仍用记录下来的命令，不调用真实 systemctl、Tailscale 或 sudo。

阶段 5：`tests/test_macos_takeover.py`、`tests/test_nmd_daemon.py`、`tests/test_macos_preflight.py`、`tests/test_macos_prepare.py` 在合成夹具上通过。另外用审查过的 plist 文本对比，确认 `ProgramArguments` 指向安装后的二进制。不在 CI 里对真实网络接口做接管。真机步骤仍由操作者按 `docs/macos-mihomo-tailscale.md` 做，不由打开这个变更的人在自己的机器上执行。

阶段 6：`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（`apps/nmd`），以及 `python3 -m unittest discover -s tests -p 'test_*.py'`、`python3 scripts/check_architecture.py`。仓库搜索确认桌面壳、systemd 示例和源码 `nmd.ps1` 的默认路径不再把 `scripts/*.py` 当命令；Windows 计划任务、`nmd-entry.ps1`、`install.sh`、`install.ps1`、`local-setup.sh` 和 macOS 接管仍会，所以对应 Python 不删。`native_desktop` 仍是 false。架构检查不靠提高 `scripts/architecture_baseline.json` 来放过新的违规。

### Native macOS authority cleanup

The installed native controller coordinates recovery through
`controller.lock` and `controller-authority.lock` in its root-owned
installation directory. The latter serializes the authority record, including
an independent watcher's release after the controller has died. Do not
remove either lock inode or the authority record manually. Successful native
rollback, confirmed abandoned start, and successful upgrade recovery
release the corresponding authority before reporting completion. An
independent installed rollback with a pending authority uses its pinned
generation, not a possibly changed global pin; another state cannot execute
that rollback while the authority is pending.

Keep the private state directory and snapshot until the authority has been
released. If interrupted between the terminal receipt and authority release,
repeat recovery for the original state before cleaning it up. Missing or
replaced evidence blocks a new takeover rather than discarding an unresolved
generation. The current install/uninstall paths do not remove the authority
files, but binary update and legacy-controller coexistence must still be
validated before enabling native foreground execution. These are isolated
native tests, not a live upgrade or network acceptance.

### Foreground resource preparation (isolated implementation)

The normal CLI still does not route to native foreground. The installed
trusted binary has explicit internal `macos foreground-check` and
`macos foreground-stage` preparation entry points; neither takes over
the network or starts LaunchDaemon. It uses the existing trusted JSON
loader and native profile envelope, preserves the user-supplied input and
profile paths, and refuses the placeholder endpoint and untrusted Mihomo.
The accepted native profile requires both GEOIP and GEOSITE. The unprivileged
preparation entry uses the existing checksummed geodata ensure. The
root-side staging function never downloads. It reads
bounded, format-checked user assets without following links or accepting
multi-linked, group/world-writable or foreign files. Case variants and
`geoip.db`/MMDB aliases are understood; ambiguous valid aliases are
rejected. The destination is private state-owned `geodata` and root
staging additionally requires root-owned, non-writable ancestors. This is
stricter than the Python foreground path, which can accept user-owned
state directories; it must not silently chown or overwrite those
directories. The stage entry validates the sudo UID/name against the account database,
requires the existing native cutover opt-in marker, controller lock and
authority admission, and permits creation only of a new
`foreground-<name>` leaf directly below the trusted installed directory.
Existing foreign/wide/symlink directories are rejected rather than
modified. User-owned legacy state remains unsupported by this internal route.

The isolated legacy-conflict helper rejects any root supervisor socket
inode, and refuses valid legacy watchdog/sentinel receipts with live or
unknown PIDs even after their deadline, as well as malformed or unsafe
receipts. It also checks the bounded process table for known legacy
`macos_takeover.py`/`macos_coexist.py` controller names, including other
state directories; renamed/custom legacy controllers and races remain
outside this discovery guarantee. The default native foreground cutover remains disabled. The isolated
manual acceptance build below requires administrative retirement in
addition to these discovery checks.


### Native foreground lifecycle (manual trial gate only)

The installed `macos foreground-run` dispatcher is compiled against
the same preparation gate, controller lock, durable authority, native
Live start/tick/finish, and independent watchdog/sentinel. Default,
resident and boot-trial builds reject execution with
`foreground_execution_unverified`. Only the separate manual
`isolated-cutover` build permits an explicitly authorized 120-second accept
trial. It is not a supported production route and does not change the
normal Python dispatch.

The blocking lifecycle has an explicit bounded rollback window and
handles SIGINT/SIGTERM as manual stop, preserves automatic health and
watcher failure reasons, and distinguishes deadline from failure. The
final legacy and signal checks run both before arming the session and
again under the guarded mutation gate; recovery uses the same snapshot
as resident Live. The same foreground start/tick/finish driver runs
against a disposable persisted session in offline tests: refused start,
manual stop before/after readiness, deadline, readiness timeout, health
failure, unsafe wake, earlier guard recovery and incomplete rollback.
A late controller must read its own ticket's outcome, not a newer
session. Incomplete restoration or nonempty recovery checks cannot
produce exit zero. The diagnostic receipt is explicitly
`macos_native_foreground`, not the Python acceptance receipt contract;
`active_observed` reports the controller's observation, not proof of
working networking, and `rollback_checks` reports redacted check codes.
Legacy receipt parity, complete legacy conflict exclusion and
real-machine tests remain production gates.

### Foreground acceptance evidence and remaining coexistence boundary

The isolated native acceptance decision module mirrors the legacy watcher:
deadline wins over parent disappearance, and a sentinel first checks the
watchdog's successful receipt, then watchdog death, then the absolute
deadline plus 45 seconds. A native receipt must match the pinned snapshot,
absolute deadline, watchdog PID and the native generation ticket.
Malformed, symlinked, multiply linked, stale or unsuccessful receipts
cannot establish successful restoration. The installed trial uses these
checks. A supplied `snapshot` must agree with the pin. The sentinel also
confirms durable session recovery before accepting a watchdog success.

A lifetime lock acquired only by the Python parent cannot establish
legacy/native mutual exclusion: SIGKILL releases that lock while Python
watchdog/sentinel children may still be restoring. Passing a shared lock
descriptor to the children would cover their lifetime, but not a crash
of all three processes or a failed restore. A durable legacy recovery
generation with explicit release on the exact successful receipt would
be needed. Requiring the installed native lock infrastructure from
standalone legacy accept would also change its no-install contract.
The current migration therefore keeps both public Python behavior and
the native execution gate unchanged until that shared authority is
designed and verified. Do not consider process-name discovery a proof
against a race or a renamed controller.

The native acceptance child entry is now compiled and selected only by
the gated foreground accept intent; resident and other native starts
retain the dual lease guards. Both detached child processes first
publish trusted ready records and acknowledge through separate pipes.
The controller validates both records against the staged ticket, snapshot,
deadline and actual child PIDs before committing mutation eligibility.
The watchdog restores on a lease failure or pipe closure. Pipe closure
alone reports `watchdog_controller_lost`. Reporting `parent_dead` requires
observed parent death, and the absolute deadline takes precedence. The sentinel observes exact
watchdog result/death/deadline+45s decisions, and both restore through the
same session lock and generation. Result writes are generation-checked
under that lock. Real isolated child tests cover watchdog death with a
stale receipt, a successful watchdog receipt preventing another
synthetic restore, and a stopped synthetic watchdog crossing the
45-second wall-clock grace boundary. The late watchdog is resumed and
must not perform a second restore; the clock is injected only in the
test child and no real network command is executed. The grace applies
to a watchdog that has not entered the serialized recovery; it does
not permit concurrent network mutations if a recovery holds the
session lock. Both guards report the restored `snapshot` on success.
Only a guard that invoked recovery under the generation lock records
`native_session_restore` in `steps`. A guard that observed a completed
controller recovery reports empty steps. Full legacy evidence compatibility
and public dispatch remain pending.


The explicit unprivileged `macos foreground-prepare` entry now validates
the same native input/profile/executable and destination naming
contract, invokes the existing verified geodata ensure, rechecks actual
assets, then runs the takeover preflight against the requested inputs,
profile, state directory, trusted Mihomo and geodata directory. No daemon
configuration or incumbent exemption applies. Failed acquisition blocks
handoff. A blocking preflight returns `macos_preflight` with `refused_action`
and exit 1 for failure or 3 for unknown. Only success emits
`foreground_handoff_ready` with the absolute `foreground-stage` arguments.
Preparation never elevates or changes the network. The installed entry
independently re-reads every path and validates the sudo caller.

#### Transition boundary before enabling native foreground execution

The unprivileged resource acquisition, installed staging, native
foreground lifecycle and guarded acceptance children are now compiled
and covered in isolation. A manual-only experimental execution gate
now permits a bounded trial on an independently recoverable Mac after
administrative retirement. Production transition must still close the
legacy recovery ownership boundary:

1. Stop new legacy accept/takeover requests, while keeping independent
   legacy rollback available for the previously pinned state. Do not
   merely lock the legacy parent: its children may still restore after
   the parent is killed.
2. Complete or explicitly resolve every legacy pending recovery in its
   original directory. Process discovery alone is not durable proof:
   the legacy controller writes its pin in `prepare_pinned_takeover`,
   and the standalone rollback result has no native generation ticket.
   User-owned legacy state must not be adopted or silently chowned.
3. Choose an exclusive transition policy: either extend legacy with a
   durable shared arbitration/generation record (including exact
   safe release and no-install acceptance), or administratively retire
   legacy mutation entry points after confirming no unresolved generation.
   The manual-only experimental route implements the latter as an
   explicit administrator attestation, not proof of retirement. Mixing
   both mutation routes with only process-name detection remains unsupported.
4. Verify trusted install location, required executable and state paths,
   pre-sudo acquisition and isolated root staging on the actual Mac.
   Then separately test manual stop, absolute deadline, health-failure
   recovery, controller/watchdog death, sentinel grace and interrupted
   rollback; verify the pinned original exit-node, route/DNS/proxy state
   and actual IPv4/IPv6 connectivity. Check that no launchd job/on-boot
   policy was changed by foreground accept. A synthetic receipt alone
   is insufficient evidence.
5. Verify native receipt compatibility with the acceptance evidence
   reader, and upgrade/uninstall/independent recovery with unresolved
   authority. Only after these conditions are independently approved should the
   production route change. Public Python routing and default mode
   remain unchanged until then.


#### Bounded foreground trial (operator-run, not a production upgrade)

Use only a separate local-console Mac/VM with an independent rescue path.
Before enabling anything, stop and verify rollback of every old controller
and guard, disable all legacy mutation entry points (including older
checkouts and custom state paths), keep independent legacy recovery
available but do not run it concurrently, and archive the **resolved**
legacy state directories intact. This includes both default user and root
`~/.local/state/nmd-monitor` and all custom/XDG paths. The gate refuses
recovery artifacts in the known defaults; absence of these artifacts cannot
prove the safety of arbitrary custom state. Do not archive unresolved state.

Leave system directory permissions unchanged. If both `/var/root/.local`
and its `state` subdirectory are root:wheel with mode 0770, the foreground
trial can check that `nmd-monitor` is absent without following links.
An existing entry, including an empty directory or a dangling symlink,
blocks this exception. An inconclusive lookup also blocks the trial.
The exception grants no access to legacy data and does not apply to
user paths, staging, writes or recovery.

Build using `cargo build --release --locked --features isolated-cutover
--manifest-path apps/nmd/Cargo.toml`; no resident or on-boot feature.
Follow the trusted stopped-install lifecycle described in the macOS
manual, then stop the system supervisor and verify its socket is absent.
Do not use a checkout binary under sudo or replace the installed binary
during the trial. Preserve the installed normal binary and configuration
for the return path. Keep `on_boot=false`. A successful installation alone
does not authorize foreground execution.

On the local console, after the administrator has confirmed the above
retirement and recovery, define paths (replace examples with verified
absolute inputs and geodata):

```sh
installed='/Library/Application Support/nmd/nmd'
dir='/Library/Application Support/nmd'
state="$dir/foreground-accept"
revision=$(git rev-parse HEAD)
uid=$(id -u)
# From the matching checkout, before enabling the trial:
./apps/nmd/target/release/nmd macos foreground-prepare accept --inputs /absolute/inputs.json \
  --state-dir "$state" --geodata-dir /absolute/geodata
```

Stop unless preparation exits 0 with `foreground_handoff_ready`.
Check the exact handoff arguments and actual installed build revision
(`strings "$installed" | grep -F "NMD_BUILD_REVISION=$revision;"`).
Recheck that the known legacy default paths are clear after stopping
the freshly installed supervisor; archive only confirmed resolved evidence.
Only on the isolated machine, an administrator creates the existing
manual-cutover marker and the additional exact 0600 root-owned marker:

```sh
marker=$(mktemp)
printf '%s\n' nmd-macos-manual-cutover > "$marker"
sudo /usr/bin/install -o root -g wheel -m 600 "$marker" "$dir/native-cutover.experimental" || exit 1
printf 'nmd-foreground-trial-v1\nrevision=%s\nuid=%s\nstate=foreground-accept\nlegacy_retired_and_restored=yes\n' "$revision" "$uid" > "$marker"
sudo /usr/bin/install -o root -g wheel -m 600 "$marker" "$dir/native-foreground.experimental" || exit 1
rm "$marker"
sudo -- "$installed" macos foreground-stage accept \
  --inputs /absolute/inputs.json --state-dir "$state" --geodata-dir /absolute/geodata
```

Only after staging succeeds and original route/DNS/proxy/Exit Node and
dual-stack connectivity have been captured, execute the same arguments with
`foreground-run` in place of `foreground-stage`. This fixed 120-second
trial uses two independent native guards. It rejects an absent, malformed,
linked, overly permissive, wrong-state/caller/revision marker, known legacy
state artifacts, a present supervisor socket, discovered legacy processes,
or a conflicting native generation. The new Python entry points and non-accept native start gate refuse
new mutations as long as the marker exists; recovery is not disabled.
Older code cannot be fenced by a marker it does not know.

Capture stdout and the original state artifacts, especially
`daemon-session.json`, `rollback-watch-ready.json`,
`rollback-sentinel-ready.json`, and the watchdog/sentinel result records.
Compare ticket, pin, deadline and process identity; require exact restored
snapshot and original connectivity after manual stop, deadline and fault
tests. Never count a manual or timed restore as automatic failure recovery.
The independent [native foreground evidence reader](macos-resident-evidence.md#原生前台双守卫独立证据) can compare the pinned generation, detached guard identities and actual restore actor from private operator exports, with separate before/after route and dual-stack observations. It does not replace the legacy acceptance verifier or real-machine checks.

If interrupted or uncertain, do not remove either marker, state, or
installed binary. With the local console, use the independent trusted
installed rollback entry (`sudo -- "$installed" macos rollback --state-dir
"$state"`) and confirm `rollback_restored`, original network state and
actual IPv4/IPv6 connectivity; unresolved restore requires intervention.
When all guardians have stopped and exact restoration and terminal native
authority release are confirmed, archive the trial evidence, remove the two
trial markers, and return to the regular installed build/configuration.
The controller-authority.json record must be absent (retain its separate
lock file); a remaining record or missing/ambiguous session is not proof
of release.
Do not resume legacy mutation until this sequence is complete. This manual
trial is not proof of unattended upgrade/uninstall or default cutover
readiness.
