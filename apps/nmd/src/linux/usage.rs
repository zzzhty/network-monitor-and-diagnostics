//! Linux subcommand usage, including the legacy option names.
pub(super) fn usage(topic: &str) -> Option<&'static str> {
    Some(match topic {
        "desktop" => {
            r#"用法: nmd desktop install|uninstall|status 或 nmd desktop autostart on|off
用户级桌面壳(Linux/macOS);构建需要 Rust 工具链。详见 docs/desktop.md。
"#
        }
        "monitor status" => {
            r#"usage: nmd monitor status [-h] [--state-dir STATE_DIR] [--dry-run]

options:
  -h, --help            show this help message and exit
  --state-dir STATE_DIR
  --dry-run             print a synthetic snapshot and exit; do not read the
                        host or a state directory
"#
        }
        "monitor run" => {
            r#"usage: nmd monitor run [-h] --config CONFIG [--state-dir STATE_DIR]
                       [--sources-dir SOURCES_DIR] [--once]

options:
  -h, --help            show this help message and exit
  --config CONFIG
  --state-dir STATE_DIR
  --sources-dir SOURCES_DIR
                        private egress registry; enables automatic failover
                        evaluation
  --once
"#
        }
        "monitor config-check" => {
            r#"usage: nmd monitor config-check [-h] --config CONFIG

options:
  -h, --help       show this help message and exit
  --config CONFIG
"#
        }
        "machine" => {
            r#"usage: nmd machine [-h] [--state-dir STATE_DIR] {capabilities,status}

positional arguments:
  {capabilities,status}

options:
  -h, --help            show this help message and exit
  --state-dir STATE_DIR
"#
        }
        "gui" => {
            r#"usage: nmd gui [-h] [--state-dir STATE_DIR] [--config CONFIG] [--port PORT]
               [--dry-run]

options:
  -h, --help            show this help message and exit
  --state-dir STATE_DIR
  --config CONFIG       monitor config file editable on the dashboard (macOS
                        and Windows)
  --port PORT
  --dry-run             serve a synthetic dashboard; no host collection or
                        private sources
"#
        }
        "update" => {
            r#"usage: nmd update [-h] [--home HOME] [--check]

options:
  -h, --help   show this help message and exit
  --home HOME  明确选择已有管理安装（旧版本迁移时由新版源码运行）
  --check
"#
        }
        "adopt" => {
            r#"usage: nmd adopt [-h] [--home HOME] (--user | --system)

options:
  -h, --help   show this help message and exit
  --home HOME
  --user
  --system
"#
        }
        "bootstrap" => {
            r#"usage: nmd bootstrap [-h] [--system] [--home HOME] [--repository REPOSITORY]
                     [--bin-dir BIN_DIR] [--manager-only] [--no-path]

克隆独立 NMD 安装；默认个人模式，系统模式需 --system

options:
  -h, --help            show this help message and exit
  --system
  --home HOME
  --repository REPOSITORY
  --bin-dir BIN_DIR
  --manager-only        仅安装管理命令，暂不部署系统
  --no-path             不修改 shell PATH 文件
"#
        }
        "onboard" => include_str!("../text/onboard_help.txt"),
        "source" => {
            r#"usage: nmd source [-h] [--sources-dir SOURCES_DIR]
                  {list,nodes,status,export,add,update,rename,remove,refresh,select,delay,bench,auto} ...

Private sources; explicit refresh/select, no background tasks

positional arguments:
  {list,nodes,status,export,add,update,rename,remove,refresh,select,delay,bench,auto}
    list                readable redacted view; --json for one-line JSON
    nodes               readable redacted view; --json for one-line JSON
    status              readable redacted view; --json for one-line JSON
    export              indented redacted JSON; --json for one line
    rename              change only the Channel display name
    bench               sequential latency and throughput of each cached node
                        through the running selector

options:
  -h, --help            show this help message and exit
  --sources-dir SOURCES_DIR
"#
        }
        "source list" => {
            r#"usage: nmd source list [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source nodes" => {
            r#"usage: nmd source nodes [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source status" => {
            r#"usage: nmd source status [-h] [--json] [--offline]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
  --offline
"#
        }
        "source export" => {
            r#"usage: nmd source export [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source add" => {
            r#"usage: nmd source add [-h] [--json] --file FILE id

positional arguments:
  id

options:
  -h, --help   show this help message and exit
  --json       print one-line redacted JSON
  --file FILE  owner-private JSON definition; never put URLs in argv
"#
        }
        "source update" => {
            r#"usage: nmd source update [-h] [--json] --file FILE id

positional arguments:
  id

options:
  -h, --help   show this help message and exit
  --json       print one-line redacted JSON
  --file FILE  owner-private JSON definition; never put URLs in argv
"#
        }
        "source rename" => {
            r#"usage: nmd source rename [-h] [--json] --name NAME id

positional arguments:
  id

options:
  -h, --help   show this help message and exit
  --json       print one-line redacted JSON
  --name NAME
"#
        }
        "source remove" => {
            r#"usage: nmd source remove [-h] [--json] id

positional arguments:
  id

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source refresh" => {
            r#"usage: nmd source refresh [-h] [--json] (--fixture FIXTURE | --confirm) id

positional arguments:
  id

options:
  -h, --help         show this help message and exit
  --json             print one-line redacted JSON
  --fixture FIXTURE  offline Clash YAML/JSON fixture
  --confirm          explicitly fetch the one private HTTPS URL
"#
        }
        "source select" => {
            r#"usage: nmd source select [-h] [--json] (--defer | --confirm) node

positional arguments:
  node

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
  --defer     save desired selection only; next explicit apply
  --confirm   change running loopback selector and read back
"#
        }
        "source delay" => {
            r#"usage: nmd source delay [-h] [--json] node

positional arguments:
  node        manual single-node latency check via loopback controller

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source bench" => {
            r#"usage: nmd source bench [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source auto" => {
            r#"usage: nmd source auto [-h] {enable,disable,set-candidates,resume,status} ...

positional arguments:
  {enable,disable,set-candidates,resume,status}
    enable              opt in to automatic failover between pinned nodes
                        ordered by preference
    set-candidates      replace the ordered candidate list of the existing
                        policy
    resume              clear the pause a manual selection caused
    status              readable policy view; --json for one-line JSON

options:
  -h, --help            show this help message and exit
"#
        }
        "source auto enable" => {
            r#"usage: nmd source auto enable [-h] [--json] (--node NODE | --nodes A,B,...)
                              [--fail-after FAIL_AFTER]
                              [--recover-after RECOVER_AFTER]
                              [--cooldown COOLDOWN]

options:
  -h, --help            show this help message and exit
  --json                print one-line redacted JSON
  --node NODE           candidate node, highest priority first; repeatable
  --nodes A,B,...       comma-separated candidate nodes, highest priority
                        first
  --fail-after FAIL_AFTER
  --recover-after RECOVER_AFTER
  --cooldown COOLDOWN
"#
        }
        "source auto disable" => {
            r#"usage: nmd source auto disable [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source auto set-candidates" => {
            r#"usage: nmd source auto set-candidates [-h] [--json] (--node NODE |
                                      --nodes A,B,...)

options:
  -h, --help       show this help message and exit
  --json           print one-line redacted JSON
  --node NODE
  --nodes A,B,...
"#
        }
        "source auto resume" => {
            r#"usage: nmd source auto resume [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        "source auto status" => {
            r#"usage: nmd source auto status [-h] [--json]

options:
  -h, --help  show this help message and exit
  --json      print one-line redacted JSON
"#
        }
        _ => return None,
    })
}
