# 把 NMD 收成一个 Rust 二进制

这份说明先固定运行形态和迁移顺序，再约束第一阶段可以改什么。产品今天靠执行明文 Python 脚本工作。目标是一份可执行文件拥有 CLI、采集、面板和（最后）macOS 接管的程序逻辑。一次改完 `scripts/` 里大约两万行 Python 不安全，所以按阶段替换，没被替换的 Python 留在树上。

数字按 `ffe6c8a` 的 `wc -l`：`scripts/*.py` 19916 行，仓库里全部 Python（含测试）大约 4 万行。体积集中在 `scripts/macos_takeover.py`（3129）、`scripts/nmd_daemon.py`（2239）、`scripts/manager.py`（1837）、`scripts/macos_preflight.py`（1650）、`scripts/macos_prepare.py`（1442）。

## 当前运行形态

源码树里的 `nmd` 是 Bash 入口，不是业务逻辑。它 `exec python3 -c`，用 Python 做可移植的 `realpath`，再 `os.execv(sys.executable, …)` 换成 `scripts/manager.py`。第二次 exec 用的是解释器自己的 `sys.executable`，这样 uv 的两跳符号链接后面仍是真正的解释器。标准输入、输出、环境和调用参数原样交给 Python。进程被替换，所以调用方看到的 pid 就是最后那个 Python。

`scripts/manager.py` 按平台分发命令。Linux 上它还调用 `local-setup.sh` 做 mihomo、DNS 和 systemd 的变更。诊断命令进 `scripts/observability.py`。采集循环在 `scripts/nmd_monitor.py`。

常驻进程不经过这个 Bash 入口，安装时把解释器和脚本路径写死：

| 角色 | 谁把它拉起来 | 实际执行的文件 |
| --- | --- | --- |
| 源码 CLI | 用户执行 `nmd` | Bash → `python3` → `scripts/manager.py` |
| Windows CLI | `nmd.cmd` → `nmd.ps1` | `Find-NmdPython` 选中的 `python.exe` + `scripts/manager.py` |
| Linux 采集器 | systemd 用户或系统单元 | 安装根目录的 `nmd` shell 前门 + `monitor run`（`scripts/install_scope.py` 写入 `ExecStart`）。非 root 时前门 exec 合格产物，否则仍 exec Python。 |
| macOS root supervisor | launchd `KeepAlive`，`/Library/LaunchDaemons` | 新安装的 `ProgramArguments` 指向 root 拥有的 `/Library/Application Support/nmd/nmd`，参数是 `macos daemon supervise`。不指向检出里的 `target/debug` 或 `target/release`。`--home` 仍是安装树。旧 plist 在重新 `daemon install` 之前仍是当时的解释器 + `scripts/nmd_daemon.py`。 |
| macOS 用户采集器 | 用户 LaunchAgent | 同一个已安装二进制 + `macos daemon run-user`。预检仍接受旧的五参数 Python 形状。 |
| 本地面板 | `nmd gui`，或上面的 daemon 持有的回环 HTTP | `scripts/observability.py` 提供 `web/` |
| 桌面壳 | 可选的 Tauri 程序 `nmd-desktop` | 只打开窗口并 spawn `nmd gui --port <port>`。逻辑仍在 Python |
| VPS 上的 `nmd` | `vps-setup.sh` 复制到 `/usr/local/bin/nmd` | 独立的 shell，只有 `mihomo-update` 和 `geo-update`。家里的 `nmd` 不调用它 |

桌面壳在 `apps/desktop/src-tauri`，包名 `nmd-desktop`。它已经是 Rust，但它是 WebKit/GTK 窗口，不是产品逻辑的二进制。面板资源是 `web/` 下的静态文件，由 Python 进程提供。

macOS 单次接管是 `sudo nmd macos takeover|rollback|accept`。非 root 时 `scripts/macos_takeover.py` 用绝对路径 `/usr/bin/sudo -- <trusted python> <script> …` 把进程换成 root。解释器要沿有限跳数的、属主可信的符号链接找到普通文件（uv 的布局）。root supervisor 和用户采集器的 plist 在 `daemon install` 时写好，之后不跟着 `PATH` 走。

## 「单二进制」指什么

单二进制指一份名为 `nmd` 的可执行文件，里面是现在散落在 Python 模块里的程序逻辑：命令分发、只读诊断、采集循环、回环面板、以及最后才搬的 macOS supervisor / takeover / rollback。安装好的机器执行这份文件，不再执行 `scripts/*.py`。

下面这些不算进这一份文件，也不挡「不再执行明文 Python」：

- 桌面壳继续是单独的 `nmd-desktop`。它链接系统 WebView，和 CLI 放进同一个二进制没有好处。它以后仍只 spawn `nmd gui`。
- `web/` 在逻辑搬完之前仍是安装树里的文件。要不要 `include_str!` 进二进制，放到 Python 已经删除之后再定。
- `local-setup.sh`、`install.sh`、`vps-setup.sh` 是 shell。VPS 上的 `/usr/local/bin/nmd` 继续是 `vps-setup.sh` 的副本，直到单独的一步替换它。家里的入口不能拿去覆盖 VPS 的命令。
- Windows 的 `nmd.cmd` / `nmd.ps1` 在二进制真正接住全部命令之前，继续负责挑 Python。智能应用控制要挡的是 uv 生成的 `python.exe` 跳板；Rust 构建的 `nmd.exe` 不是那条路径。脚本里不能出现命令行 `uv venv`。

「单二进制」不表示仓库里立刻没有 Python，也不表示 root 去执行 `target/debug` 里的构建产物。

## 必须保持不变的行为

没在下面「刻意允许的差异」里点名的行为都要保持，并用测试锁住旧结果：

- 命令行参数、退出码和标准输出、标准错误的分工。管理错误是退出码 1，stderr 以 `ERROR: ` 开头。Linux 上未知命令是退出码 2。macOS 预检仍是 0、1 或 3。子进程失败时把那个进程的退出码传出去。
- JSON 的 `schema_version`、键顺序、2 空格缩进、`ensure_ascii=False`。`nmd machine capabilities` 的 `component` 仍是 `nmd-observability`，`native_desktop` 仍是 false。这个字段描述的是诊断组件，不是「仓库里有没有 Tauri 壳」。
- 文件格式：`monitor.json`、`daemon.json`、来源注册表、SQLite 快照、launchd plist、systemd 单元、`.git/config` 里的 `nmd` 段、回滚 pin 和快照 JSON。
- 已有的安全判断：接管变更白名单、占位地址 `203.0.113.20`、符号链接和祖先目录检查、解释器符号链接的跳数和属主、组或其他人可写则拒绝、回滚时 `198.18` 仍在则 `rollback_blocked_dirty_dns`、Windows 安装不用 `uv venv` 并保留 `python -m venv --without-pip`。
- 平台分工不变。macOS 和 Windows 默认是 monitor 和 diagnostics。与 Clash Verge Rev 一起用时，流量仍由 Clash Verge Rev 管理。文档里的「具体软件调研中，待定」和「Clash Verge Rev 配置校验（规划）」留在原处。

委托给 Python 时必须 `exec`（Windows 没有 `exec` 时才等待子进程并传回退出码），不能在 Rust 父进程下面挂一个 Python 子进程。桌面壳、sudo 重入和前台接管都靠 pid 不变：调用方启动的那个进程要变成最后的解释器。

## 迁移阶段

每一阶段都保留上一阶段的测试，并加上该阶段新行为的测试。没被该阶段替换的 Python 不删。已安装的 launchd、systemd 和计划任务在对应阶段明确切换之前不改。

### 阶段 1 — 前门（本变更）

新 crate `apps/nmd`，二进制名 `nmd`，与 `nmd-desktop` 分开。非 root 的 `nmd` 在检出里已经有一份普通、可执行、组和他人不可写的构建产物时，改 exec 这份产物。查找顺序是 `apps/nmd/target/release/nmd`，然后是同目录的 `nmd.exe`，再是 `debug` 的同样两个名字。符号链接、组或其他人可写、不是普通文件，都跳过。

二进制只原生回答恰好两个参数的 `machine capabilities`。其余参数，包括 `machine capabilities --help` 和 `--state-dir`，以及全部 `macos`、`apply`、`monitor`、`gui`，都用和今天相同的 `python3 -c` 小程序 exec 回 `scripts/manager.py`。

euid 0 不走构建产物。`sudo nmd …` 仍是原来的 Python 小程序。检出里的二进制自己若发现 euid 是 0，也不走原生分支，直接委托。阶段 1 不改 plist。当时 root supervisor 的 plist 仍指向 Python 和 `nmd_daemon.py`。阶段 5 才把新安装的 `ProgramArguments` 改到已安装二进制。

没有构建产物时，入口和今天一样。`install.sh` 和 `nmd update` 不编译 Rust，所以还没在这棵检出里 cargo build 的机器行为不变。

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
- 切换 plist 的那一版仍带 Python 实现。Rust 回滚若不能把网络装回去，操作步骤仍是文档里的 Python `nmd macos rollback`。Python 至少再留一个发布周期，不在切换的同一个变更里删除。
- 不在本仓库的 CI 里对真实网卡、Tailscale 或 launchd 系统域做实验。睡眠唤醒和同秒重复回退仍按 `docs/macos-mihomo-tailscale.md` 的未核实项处理，不把它们写成已经通过。

阶段 5 本变更切换新安装的 plist，并保留 Python。已安装二进制只在它自己的路径是 `/Library/Application Support/nmd/nmd`、且属主为 root、不是符号链接、组和他人不可写时走原生路径。从它的父目录一直到 `/`，每一层也必须是真实目录、属主为 root、不是符号链接、组和其他人不可写；安装新建的目录按这个条件设好，已经存在但不满足的目录不改权限，安装和启动都拒绝。检出里的 `target/debug` 或 `target/release` 仍委托 Python；root 不执行那份文件，安装时只把它复制到已安装路径。`supervise` 和 `run-user` 留在这个进程里，这样 launchd 看到的参数和 plist 一致。非 root 的提权是 `exec` `/usr/bin/sudo -- <可信解释器> <脚本>`，不留下一个跳过 Python 回滚的 Rust 父进程。

已安装的用户 LaunchAgent 仍用可写的 `<state>-user` 兄弟目录采集，`monitor.json` 的修改时间变化后重启采集，并把守护状态、停止和出口保存接到同一条 UNIX 套接字和仍在树上的 Python 校验。已安装 supervisor 不开始新的接管。`takeover.start` 在 `direct` 阶段返回 `prepare_unavailable`，不清除 exit node。`active`、`starting`、`needs_rollback` 先走这份二进制里的回滚，回滚不是 `rollback_restored` 就留在 `needs_rollback`，并拒绝下一次 `takeover.start`。198.18 还在则 `rollback_blocked_dirty_dns`，不改 exit node。全局解析器集合对不上则 `rollback_incomplete`。`guarantees_restore_if_watchdog_dies` 和 `guarantees_restore_if_watchdog_and_sampler_die` 仍是 false。这份回滚不凭 pid 向 mihomo 发信号。完整的切网顺序仍是 `sudo nmd macos takeover`：shell 在 euid 0 时不执行检出产物，所以这条仍进入 Python。Rust 回滚若不能把网络装回去，文档里的操作步骤仍是 `sudo nmd macos rollback`。Python 至少再留一个发布周期，这个变更不删除它，也不改 `nmd.ps1`。

睡眠唤醒和同秒重复回退仍未核实。单元测试里的第二次回退不是真机上的同秒竞态。

### 阶段 6 — 去掉默认的 Python 路径

`nmd.ps1` 改为启动 `nmd.exe`。入口脚本可以收成一行 exec。确认没有单元、plist、桌面壳或文档示例还调用 `scripts/*.py` 之后，再删除对应 Python。`native_desktop` 是否改为 true，跟 JSON 消费者和桌面壳一起改，不在删除 Python 时顺手翻转。

### 不在上述阶段里的壳

VPS 的 `/usr/local/bin/nmd` 和 `local-setup.sh` 的网络变更单独排期。它们不是这次要停掉的 Python 明文执行路径。

## 第一阶段刻意允许的差异

这些差异是阶段 1 的合同，测试要锁住它们，而不是把它们收成「和以前每个字节相同」：

1. 非 root 且检出里有合格构建产物时，`nmd` exec 该产物，而不是直接 exec `python3`。产物再按上面的规则委托 Python。调用方的 pid 在委托之后仍是解释器。
2. 恰好 `machine capabilities` 两个参数时，由 Rust 写出 JSON，不调用 Python。正文等于 `nmd_platform.capabilities()` 经 `json.dumps(..., ensure_ascii=False, indent=2, allow_nan=False)` 再 `print`。Unix 上 `print` 保持 LF，二进制也写 LF，按字节比较。Windows 上现有产品是 `nmd.ps1` 调用的 Python，文本模式 `print` 把每个 LF 写成 CRLF；这个二进制在 Windows 上同样写 CRLF。仓库里的 `nmd` 脚本仍是 LF。Windows 检出若因 `core.autocrlf` 变成 CRLF，只在 Windows 的测试比较里把 CRLF 折回 LF，不因此接受 Unix 输出里的 CR。
3. euid 0 不执行构建产物。`sudo nmd macos takeover|rollback|accept` 和今天一样进入 Python。不要 `sudo apps/nmd/target/*/nmd`。
4. 符号链接、组可写、他人可写的产物被忽略，接着找下一份，否则回退到 Python。`release` 比 `debug` 优先。`nmd update` 不重新编译；检出里留下的旧 `release` 产物会盖住新的 `debug` 产物，更新代码之后要重新 `cargo build --release` 或删掉 `apps/nmd/target`。
5. 没有产物时，入口就是原来的 Python 小程序。
6. 委托时找不到 `python3`，退出码 127，stderr 以 `ERROR: ` 开头。这和 Bash `exec python3` 找不到程序时的 127 同一约定。
7. Windows 产品入口不变。二进制在 Windows 上用等待子进程代替 `exec`，因为系统没有 `exec`。阶段 1 不把 `nmd.ps1` 指到 `nmd.exe`。

## macOS 特权接管与回退的风险

阶段 1 的做法是不把这条路径放进 Rust。下面这些是后面阶段仍要守的约束，避免前门的接法把它们提前碰坏。

进程形象。接管的重入执行的是 `sudo -- <python> <macos_takeover.py> <args>`，python 来自 `_trusted_interpreter()`，不是 `PATH` 里的名字。阶段 1 的委托仍走 `python3 -c` 然后 `execv(sys.executable)`，所以 `manager.py` 看到的 `sys.executable` 和今天一致。若改成 Rust 直接 `exec python3 scripts/manager.py`，uv 的符号链接会和已修过的重入检查不一致。

pid 和信号。前台接管的回滚在进程的 `finally` 里。桌面壳只回收它 spawn 的那个子进程。Rust 若 `spawn` Python 而不是替换自己，父进程会变成一个不执行回滚的 Rust 进程，子进程才是 Python。阶段 1 在 Unix 上使用 `exec`。Linux 测试检查委托之后父进程的 `comm` 不是 `nmd`。

root 和构建目录。`target/` 在用户可写的检出里，不是安装时审过的根属主文件。`sudo nmd` 若 exec 这份产物，就等于 root 运行用户目录里的二进制。阶段 1 用 `/usr/bin/id -u` 判断，不用 `PATH` 里的 `id`。只有非 0 uid 才 exec 产物。二进制内部再次拒绝 euid 0 的原生分支，避免有人直接运行产物时把 `macos takeover` 当成已实现的命令。这不能防住「被人换掉的二进制故意不理这个判断」，所以 shell 入口在 root 下根本不 exec 它。

plist 是安装时的快照。阶段 1 不改这些字符串，不 `bootout`，不 `kickstart`：当时 `root_plist_text` / `user_plist_text` 把解释器、`nmd_daemon.py`、`--config` 和 `--state-dir` 写进 `ProgramArguments`。阶段 5 把新安装改成已安装二进制，并同时改预检：旧的五参数 Python 形状仍然算本采集器，新的八参数形状只有在第一项正好是 `/Library/Application Support/nmd/nmd` 时才算。`target/debug` 和 `target/release` 是 `wrong_instance`。正在运行的参数仍要和这份 plist 的 `ProgramArguments` 逐项相等。

回滚的失败模式不能在半次移植里变松。`198.18` 还在就不改 exit node。快照里的解析器集合对不上则 `rollback_incomplete`，daemon 留在 `needs_rollback` 并拒绝下一次 `takeover.start`。watchdog 和 sentinel 同时死亡时，`guarantees_restore_if_watchdog_dies` 与 `guarantees_restore_if_watchdog_and_sampler_die` 仍是 false。阶段 5 之前不要用 Rust 重写这条状态机，也不要在 Rust 里「先停掉 Python supervisor 再试」。

同秒两次回退、睡眠唤醒、以及常驻路径在真机上的正式验收，文档里仍是未核实。迁移不能把这些写成已由单元测试覆盖。

## 每阶段如何验证

阶段 1（本变更，CI 作业 `nmd-cli`，以及原有的 Python 作业）：

- `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`，目录 `apps/nmd`。
- `python3 -m unittest discover -s tests -p 'test_*.py'`。
- `python3 scripts/check_architecture.py`。
- `bash -n nmd`。
- 有 debug 产物时，`./nmd machine capabilities` 的标准输出与 `nmd_platform.capabilities()` 的 JSON 一致，且不会执行 `PATH` 里的 `python3`。`./nmd typo` 仍得到原来的退出码和「未知命令」或平台拒绝。
- 原有 `desktop-shell` 作业继续覆盖 `apps/desktop/src-tauri`。阶段 1 不改那个 crate。

阶段 2：为每个新原生命令保存 Python 黄金输出（按平台分文件），Rust 输出必须相同。多出来的参数必须仍落到 Python，退出码相同。

阶段 3：现有 `tests/test_observability.py`、`tests/test_monitor.py` 和 `web/tests/dashboard.spec.cjs` 对 Rust 面板再跑一遍。systemd 单元文本的测试在切换 `ExecStart` 的同一个变更里更新。切换前的单元文本测试保持旧字符串。

阶段 4：`tests/test_lifecycle.py`、`tests/test_scope_lifecycle.py`、`tests/test_manager.py` 仍用记录下来的命令，不调用真实 systemctl、Tailscale 或 sudo。

阶段 5：`tests/test_macos_takeover.py`、`tests/test_nmd_daemon.py`、`tests/test_macos_preflight.py`、`tests/test_macos_prepare.py` 在合成夹具上通过。另外用审查过的 plist 文本对比，确认 `ProgramArguments` 指向安装后的二进制。不在 CI 里对真实网络接口做接管。真机步骤仍由操作者按 `docs/macos-mihomo-tailscale.md` 做，不由打开这个变更的人在自己的机器上执行。

阶段 6：仓库搜索确认安装单元、plist、`nmd.ps1` 和桌面壳不再把 `scripts/*.py` 当命令执行之后，再删除对应文件。`python3 scripts/check_architecture.py` 保持通过，且不靠提高 `scripts/architecture_baseline.json` 来放过新的违规。
