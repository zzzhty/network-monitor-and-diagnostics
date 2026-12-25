# 桌面壳（Tauri 2）

`apps/desktop/src-tauri` 管理窗口、托盘、系统通知和自己启动的面板进程。
桌面窗口与浏览器加载同一份 `web/` 页面，所有业务写操作都走回环 HTTP API。
Linux 业务逻辑与桌面壳管理由 Rust 提供。图形部署使用 pkexec，特权检查需要[管理员程序](../runbook.md#linux-管理员程序)。macOS 管理安装中的 `nmd desktop` 全部子命令可由匹配当前提交的 Rust 产物执行。管理器的安装和跨版本更新可使用[已校验的发布版](macos.md#1-管理安装)。当前 Linux 和 macOS 布局缺少匹配产物时会报错。旧 Python-only Unix 安装入口已退役；macOS 前台接管及 Windows 尚未迁移的运行路径仍需 Python。前端组件化与依赖升级见
[桌面与面板目标架构](rust-single-binary.md#桌面与面板目标架构)。

## 壳做什么、不做什么

| 壳行为 | 边界 |
|---|---|
| 窗口加载 `http://127.0.0.1:<port>/` | 不重实现任何来源/出口逻辑 |
| 启动时复用已有的 dashboard；没有才 spawn `nmd gui`（固定 argv、无 shell、stdin 关闭）。复用同时探测 8765 起的 32 个回环端口，取最小的 `nmd-observability`。握手有独立短超时，一个不响应的端口不会按端口个数把启动时间累加起来 | 绝不杀非自己启动的服务 |
| 托盘：显示/隐藏、退出；tooltip 显示当前出口显示名（10s 只读轮询 `/api/sources`） | 不绕过 Host/Origin/键集等任何后端防护 |
| 系统通知：`auto_events` 的新事件（去重、启动静默窗，10s 只读轮询 `/api/snapshot`） | 桌面壳的构建与安装由 `nmd desktop install` 显式执行 |
| 退出（含 SIGTERM/SIGINT）时只回收自己启动的子进程 | 不新增写端点 |

复用扫描在较低端口已经确认为本面板后，不再等待较高端口结束。每个探测还有总时限：对方持续送数据也不能把这一次读拖过该时限。
启动失败会打开随程序提供的本地错误页，窗口标题显示固定错误类别，提供重试与退出；
此页不加载远端内容，重试仅再次尝试本地 dashboard，不启用监控或网络接管。
CLI 优先从桌面二进制同目录查找（支持自定义 `binDir`），再查 PATH 和
`~/.local/bin/nmd`。

轮询失败不会轰炸：dashboard 不在时托盘保持「出口未知」，连续 6 个周期无响应
才会尝试重启自己 spawn 的子进程；外部启动的服务永远不受影响。
重试/重启在 spawn 时就把子进程登记到共享归属槽；退出先取消启动，再持同一把锁
回收子进程，不等待 readiness 返回，也不会在退出后接受迟到的 readiness 成功。

## 构建面板

日常使用直接加载仓库随附的 `web/app.js`，无需安装 Node.js。更新面板时编辑 [web/src](../web/src)，在仓库根目录运行下列命令并一并提交构建产物。Tauri 2.13.1 仅嵌入 `desktop-error.html`，主窗口与浏览器由回环服务提供相同的静态文件。

```bash
cd web
npm ci
npm run check
npm run build
npm test
```

浏览器测试使用 Playwright 的 Chromium。已安装 Chrome 的 Linux 主机也可运行 `CHROMIUM_PATH=/usr/bin/google-chrome npm test`。更改接口或页面后，另用 `./nmd gui --dry-run` 检查 Rust 服务实际返回的页面、模拟提示、主题、探针与事件。使用空白的临时用户目录，避免带入真实来源。

## 运行

Linux 前置：`libwebkit2gtk-4.1-dev`、`libayatana-appindicator3-dev`（托盘）与 GTK3 开发
文件；Rust stable 与已安装的 `nmd` 命令。macOS 前置：Xcode Command Line Tools 与
Rust stable。

```bash
cd apps/desktop/src-tauri
cargo run --release
```

Windows 壳代码纳入 `desktop-shell` 的三平台 CI 矩阵。本机桌面壳安装支持 Linux 与 macOS，
Windows 的 CLI 和浏览器面板见 [Windows 使用说明](windows.md)。macOS 的普通面板支持监控配置编辑，
常驻守护的用户进程还提供守护状态、停止接管和保存下次出口。使用方式见 [macOS 使用说明](macos.md)。

## 安装与自启（用户级）

管理安装内一条命令完成构建与安装（无 root、无系统包；构建需要 Rust 工具链）：

### Linux

```bash
nmd desktop install            # cargo build --release --locked → ~/.local
nmd desktop autostart on       # 写 ~/.config/autostart/nmd-desktop.desktop（默认关）
nmd desktop status
nmd desktop uninstall          # 移除二进制、图标、桌面入口与自启条目
```

- 二进制装到已记录的 `binDir`（默认 `~/.local/bin/nmd-desktop`），图标与桌面入口
  写入 XDG data 目录；全部文件可检查、可手动删除
- `autostart` 是 XDG 自启条目，默认关闭，显式开启；`uninstall` 一并清除
- 四个实际安装路径和各产物的大小/摘要保存在安装目录 `.git/config` 的
  `nmd.desktopReceipt` 中；之后 XDG 或 `binDir` 环境变化不会重定向重装、自启与卸载。
  归属校验仅涉及这四个文件，不扫描源码、构建缓存、来源配置或用户数据。
- 未知同名文件、被修改的产物、硬链接、符号链接及链接父目录均拒绝覆盖/删除；
  卸载先检查全部路径，冲突时保留已有安装。只删除凭据内且内容仍匹配的文件。
- 旧版本只有 `desktopInstalled=true` 的布尔记录，不能证明文件归属：不会自动认领或删除。
  遇到 `desktop_file_not_owned` 时，先自行确认并备份/移走旧文件或外来文件，再显式重装。
  未安装且目标不存在时，卸载与关闭自启可重复执行，不触碰其他数据。
- 升级桌面壳要再跑一次 `nmd desktop install`。`nmd update` 只快进检出的代码，不运行 cargo，也不替换已经装好的桌面文件；采集器重载同样不重装桌面壳
- 与 `cargo run` 的关系：同一份源码，install 只是构建后复制；日常调试用
  `cargo run`，日常使用走安装入口

### macOS

首次需先建立管理安装（个人范围，不部署网络与采集服务），之后同样一条命令：

```bash
./install.sh --manager-only    # 等价 nmd bootstrap --manager-only；macOS 强制该模式
nmd desktop install            # cargo build --release --locked → ~/Applications/NMD.app
nmd desktop autostart on       # 写 ~/Library/LaunchAgents/io.github.zzzhty.nmd-desktop.plist（默认关）
nmd desktop status
nmd desktop uninstall          # 预检通过后移除整个 NMD.app 与自启 plist
```

常驻守护不是桌面壳的下一步。新机器上的入口是 `nmd onboard`（交互终端逐项填写并确认；不安装 Tailscale；mihomo 只在用户可写目录放入），其后的预检、`install` 和 `on-boot` 写在 [macos.md](macos.md) 的「新机器：实验性常驻守护」。没有一份真实地址的配置时，不要直接 `nmd macos daemon install`。

- `NMD.app` 是壳二进制加 `Info.plist` 的最小应用包；标识、版本与名称读自
  `tauri.conf.json`（单一事实来源）。不启用 Tauri bundler、不引入 tauri-cli/node
  依赖。本机安装由 `cargo build` 生成产物并组装应用包，流程不调用签名、公证或 DMG 打包工具
- `autostart` 是 LaunchAgents 登录条目（`RunAtLoad`）：launchd 在下次登录时装载，
  命令本身不立即启动壳、不执行 launchctl，关闭即删文件，语义与 XDG 自启一致
- Rust 继续读写旧版的 `nmd.desktopReceipt` v1 收据。改写或删除前检查用户目录下的应用包和登录项路径，拒绝把其他位置的文件当作安装产物。
- 三个安装路径之外，应用图标 `Contents/Resources/AppIcon.icns` 同样入凭据
  （共四个产物：应用内二进制、`Info.plist`、图标、自启 plist），规则与 Linux 一致；
  无归属记录的 `NMD.app` 目录、被修改的产物、符号链接及链接父目录均拒绝
  覆盖/删除。平台不匹配的凭据（如 Linux 凭据）直接判无效，不会认领对方文件
- 用户能看见的名称来自 `tauri.conf.json` 的 `productName`（现为 `NMD`）：安装器把它写入
  `CFBundleName` 和 `CFBundleDisplayName`，应用目录是 `~/Applications/NMD.app`。窗口标题在壳程序里
  已经是 `NMD`。命令行仍是 `nmd`，包内可执行文件仍是 `nmd-desktop`，bundle id 仍是
  `io.github.zzzhty.nmd-desktop`，这些内部标识不随显示名改动
- `productName` 在 2026-11-09 改为 `NMD` 之后，更早装上的 `~/Applications/nmd.app` 不会自己变。
  `nmd update` 和采集器重载都不重装桌面壳，所以菜单名会一直是当时 plist 里的 `nmd`，直到再次执行
  `nmd desktop install`（无 sudo，会 `cargo build --release --locked`）。装好后要自己退出再打开，
  正在运行的进程不会被这条命令结束
- 再次安装时，若凭据里的应用包和当前产品名只差大小写，安装器只改这一个目录的存储大小写，并改写凭据路径
  和已归属的登录项里的程序路径。登录项按 plist 解析：家目录里的 `&`、`<`、`>` 和引号写在 XML 转义里，替换仍对准解析后的路径。只改等于旧程序路径的那一项参数，其他键保持原样，也不会因此新建登录项或把 `RunAtLoad` 打开。默认大小写不敏感的 APFS 上，`nmd.app` 和 `NMD.app` 是同一个 inode，
  不能用「`NMD.app` 已存在」判断已经改好，也不会把旧路径当成另一个应用删除。目录里凭据没有跟踪的文件留在原地。
  若目标名字已经是另一个 inode，安装停止，两份目录都不删
- 重设计图标时，在仓库根目录执行 `cargo run --locked --manifest-path apps/nmd/Cargo.toml --example build_icons -- MASTER.png`。
  [Rust 工具](../apps/nmd/examples/build_icons.rs)从近黑背景的 1024×1024 原图裁出图块，加圆角后写入
  `apps/desktop/src-tauri/icons/` 下的 `icon-1024.png`、`icon.icns`（32–1024px）、
  `icon.png`（32px）、`icon.ico`（16–256px）及 `web/logo.png`（96px）。检查后整套提交。
  `cargo test --locked --manifest-path apps/nmd/Cargo.toml --example build_icons` 只用合成样本，不改图标。
- 壳查找 CLI 的顺序不变（同目录 → PATH → `~/.local/bin/nmd`）；macOS 管理安装的
  默认 `binDir` 仍为 `~/.local/bin`

## 与 `nmd gui` 的关系

两者可独立使用：`nmd gui` 单独跑时壳复用它；壳退出不影响外部启动的服务。
常驻采集器（systemd user unit）与壳完全无关，关闭壳不停止监控。

macOS 常驻守护的用户 daemon 提供回环面板。它监听在 8765–8796 且被识别为 NMD 面板时，
桌面壳按同一复用规则连接；有多个面板时取最小端口。壳退出不影响 daemon 与采集。

## 测试与 CI

首次成功读取空事件列表也会建立通知游标，随后出现的新事件正常通知；
启动时已有事件保持静默，列表清理或乱序不使游标回退。

Rust 侧单元测试只覆盖壳自身逻辑（回环 HTTP 探测、端口/能力判定、事件去重、
子进程回收），全部使用 loopback mock，不启动真实 GUI；CI 在 `desktop-shell`
job 中执行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、
`cargo test --locked`。

浏览器 fixture 还渲染无脚本的本地错误页，纯 Rust 测试验证 URL 白名单和自定义安装路径。
这些检查不启动真实 Tauri 窗口，也不证明操作系统托盘/通知权限可用。
