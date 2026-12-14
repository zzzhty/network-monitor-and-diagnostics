#!/usr/bin/env bash
# Bootstrap only. All installed lifecycle operations belong to nmd.
set -euo pipefail
repository=${NMD_REPOSITORY:-https://github.com/zzzhty/network-monitor-and-diagnostics.git}
script_dir=
if [[ -f ${BASH_SOURCE[0]:-} ]]; then
  script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
fi
if [[ $OSTYPE == linux* && -n $script_dir && -f $script_dir/apps/nmd/Cargo.toml ]]; then
  umask go-w
  if (( EUID == 0 )); then
    source "$script_dir/scripts/nmd-admin.sh"
    if binary=$(nmd_admin_binary); then exec "$binary" bootstrap "$@"; fi
    echo '需要管理员部署 /usr/local/libexec/nmd。' >&2
    exit 1
  fi
  exec "$script_dir/nmd" bootstrap "$@"
fi
if [[ $OSTYPE == darwin* && -n $script_dir && -f $script_dir/apps/nmd/Cargo.toml ]]; then
  if (( EUID == 0 )); then echo '个人安装请去掉 sudo。' >&2; exit 1; fi
  exec "$script_dir/nmd" bootstrap "$@"
fi
if [[ -n $script_dir && ( -e $script_dir/apps/nmd || -e $script_dir/scripts/nmd-admin.sh ) ]]; then
  echo '缺少当前平台所需的 Rust 安装入口，请检查检出目录。' >&2
  exit 1
fi
if [[ -n $script_dir && -f $script_dir/scripts/manager.py && $EUID != 0 ]]; then
  exec python3 "$script_dir/scripts/manager.py" bootstrap "$@"
fi
# Streamed private-repository installs use existing Git credentials, never tokens
# in URLs. NMD_REPOSITORY may select an authenticated SSH remote instead.
bootstrap_dir=$(mktemp -d)
trap 'rm -rf -- "$bootstrap_dir"' EXIT
git clone --depth 1 --branch main -- "$repository" "$bootstrap_dir/repo"
if [[ $OSTYPE == darwin* && -f "$bootstrap_dir/repo/apps/nmd/Cargo.toml" ]]; then
  if (( EUID == 0 )); then echo '个人安装请去掉 sudo。' >&2; exit 1; fi
  if [[ -z ${NMD_MACOS_BINARY:-} ]]; then
    echo '流式安装需要指定与 main 匹配的 NMD_MACOS_BINARY，或从已构建的检出执行 ./install.sh。' >&2
    exit 1
  fi
  source "$bootstrap_dir/repo/nmd"
  if [[ $NMD_MACOS_BINARY != /* ]] || ! nmd_acceptable_front_door "$NMD_MACOS_BINARY"; then
    echo 'NMD_MACOS_BINARY 必须指向可信、权限安全的绝对路径。' >&2
    exit 1
  fi
  dest="$bootstrap_dir/repo/apps/nmd/target/release"
  mkdir -p "$dest"
  /usr/bin/install -m 700 "$NMD_MACOS_BINARY" "$dest/nmd"
  if ! nmd_binary_matches_revision "$dest/nmd" "$(nmd_checkout_revision "$bootstrap_dir/repo")"; then
    echo '发布版本与安装源不匹配，未安装。' >&2
    exit 1
  fi
  bootstrap=("$bootstrap_dir/repo/nmd")
elif [[ $OSTYPE == linux* && -f "$bootstrap_dir/repo/apps/nmd/Cargo.toml" ]]; then
  if (( EUID == 0 )); then echo '请使用管理员安装的 Rust 管理器。' >&2; exit 1; fi
  # A streamed installation has no adjacent release. Accept an explicitly
  # supplied build, and let the normal launcher check its revision.
  if [[ -n ${NMD_LINUX_BINARY:-} ]]; then
    source "$bootstrap_dir/repo/nmd"
    if [[ $NMD_LINUX_BINARY != /* ]] || ! nmd_acceptable_front_door "$NMD_LINUX_BINARY"; then
      echo 'NMD_LINUX_BINARY 必须指向可信、权限安全的绝对路径。' >&2
      exit 1
    fi
    install -Dm700 "$NMD_LINUX_BINARY" "$bootstrap_dir/repo/apps/nmd/target/release/nmd"
  else
    echo '流式安装需要指定与 main 匹配的 NMD_LINUX_BINARY，或从已构建的检出执行 ./install.sh。' >&2
    exit 1
  fi
  bootstrap=("$bootstrap_dir/repo/nmd")
elif [[ $EUID != 0 && ! -e "$bootstrap_dir/repo/apps/nmd" && ! -e "$bootstrap_dir/repo/scripts/nmd-admin.sh" && -f "$bootstrap_dir/repo/scripts/manager.py" ]]; then
  bootstrap=(python3 "$bootstrap_dir/repo/scripts/manager.py")
else
  echo '安装源缺少当前平台所需的 Rust 入口。' >&2
  exit 1
fi
if [[ -t 1 && -r /dev/tty ]]; then
  "${bootstrap[@]}" bootstrap "$@" </dev/tty
else
  "${bootstrap[@]}" bootstrap "$@" </dev/null
fi
