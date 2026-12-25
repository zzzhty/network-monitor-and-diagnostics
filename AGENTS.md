# 仓库约束

## 实现方向

- 在 `apps/nmd` 用 Rust 实现 CLI、采集、面板后端和平台管理。CLI 与面板共用配置校验、权限检查、状态读写和恢复逻辑。平台差异放在对应模块，Bash 与 PowerShell 保留启动、安装和系统工具调用。新增测试跟随被测模块，Rust 行为优先用 Rust 测试覆盖。
- Tauri 2 桌面壳在 `apps/desktop/src-tauri`。面板在 `web/src/`，新增组件沿用 Svelte 5 和 TypeScript，`web/app.js` 是随仓库交付的构建产物。保留同源回环 API 和静态资源白名单。Tauri 只嵌入独立错误页，桌面壳不直接读取凭据或写入业务状态。
- 按[应用架构与迁移范围](docs/rust-single-binary.md#应用架构与迁移范围)推进。Linux 已完成部署，不再支持旧 Python-only Unix 安装入口；优先处理 [macOS 前台接管与恢复验收](docs/rust-single-binary.md#阶段-12-macos-执行顺序)，Windows 后续推进。不要新增产品对 Python 的依赖，包括内嵌脚本、子进程和失败时的回退。
- 测试、夹具、架构检查、构建校验、CI 和独立验收工具可继续使用 Python。按实际调用路径划分职责，应用启动或恢复必经的脚本也属于产品。
- 迁移时保持 CLI、JSON、私有状态、权限和故障恢复行为兼容。替换调用方后，在无 Python 环境验证正常路径和失败路径，检查实际结果和子进程。采集器显示 `fresh` 不能证明探针成功。
- 保留 macOS、Windows 仍有调用方或承担回退职责的旧实现；Linux 原生发布产物、状态续写和权限/失败恢复不属于旧 Python 兼容。root 不得执行用户检出目录里的构建产物。

## 当前验证要求

保留现行检查。如需替换，先用通过和拒绝用例证明等价，再同步更新本文件、[CI 工作流](.github/workflows/offline-tests.yml)和使用说明。不得放宽[架构基线](scripts/architecture_baseline.json)或跳过平台来消除失败。

- 改完代码后，在仓库根目录运行 `python3 scripts/check_architecture.py`。Windows CI 使用 `python scripts/check_architecture.py`。有错误时退出码为 1，修复后再结束。
- 改动 Rust 时，在受影响的 crate 目录运行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings` 和 `cargo test --locked`。修改图标工具或故障演练时，另跑 `cargo test --locked --examples`，只运行离线用例。涉及 macOS 常驻接管时，核对 CI 的 `nmd-cli` 特性组合与授权边界测试。
- 修改面板逻辑时，按[构建面板](docs/desktop.md#构建面板)从锁文件安装开发依赖，在 `web/` 执行 `npm run check`、`npm run build` 和 `npm test`，再用 Rust 服务验证实际产物。运行面板无需 Node.js。
- Linux 回归前先构建当前检出的 CLI。更改启动、安装或升级流程时，在干净的目标提交执行 `./scripts/build-nmd.sh` 和 `./tests/linux-release.sh`。发布构建仍需校验保留的 Python 脚本，目标机器只消费同提交已验证的 Rust 产物。
- 安装包下载、本机配置与服务动作的离线回归在 `apps/nmd/tests/local_setup.rs`，由 `cargo test --locked` 执行。其余旧行为回归命令为 `python3 -m unittest discover -s tests -p 'test_*.py'`。实网故障演练与离线测试分开，离线测试使用隔离状态、回环服务或替身。

## 架构约束

具体判定和必备文案见[检查脚本](scripts/check_architecture.py)和[回归用例](tests/test_architecture_check.py)。

- `theme-contrast` 保持亮暗两种主题的 WCAG AA 对比度。正文和导航序号至少 4.5:1，大字至少 3:1。保留[浏览器测试](web/tests/dashboard.spec.cjs)对页脚、弱化文字和未选中导航的计算样式检查。
- `macos-test-list` 和 `windows-job` 保持三端覆盖。Linux 自动发现测试。新增 `tests/test_*.py` 时同步加入 macOS 测试名单，已覆盖的模块移出 `macos_test_omit`。`windows-tests` 在 `windows-latest` 运行 `test_windows`，macOS 也覆盖该模块。
- `windows-python` 要求 `install.ps1` 和 `nmd.ps1` 共用 `scripts/nmd_windows.ps1`。三者均不得执行 `uv venv`。保留对不安全解释器跳板的拒绝和 `python -m venv --without-pip` 提示。安装本身不创建虚拟环境。
- `platform-docs` 保持 README、macOS 和 Windows 指南指向[平台分工](docs/platforms.md)，保留与 Clash Verge Rev 共用时的 monitor/diagnostics 定位、客户端选型状态、配置校验规划和各平台后台机制。
