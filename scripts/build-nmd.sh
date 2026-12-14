#!/usr/bin/env bash
# Build the Linux or macOS checkout CLI without changing the caller's permissions.
set -euo pipefail
umask go-w
root=$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
source ./nmd

profile=release
flags=(--release)
if [[ ( $OSTYPE != linux* && $OSTYPE != darwin* ) || $# -gt 1 || ($# == 1 && $1 != --debug && ( $OSTYPE != darwin* || $1 != --macos-resident )) ]]; then
  echo '用法（Linux/macOS）: ./scripts/build-nmd.sh [--debug]，macOS 也可单独指定 --macos-resident' >&2
  exit 2
fi
if [[ ${1-} == --macos-resident ]]; then
  flags+=(--features macos-resident)
elif [[ $# == 1 ]]; then
  profile=debug
  flags=()
fi

# Cargo can reuse a group-writable executable from a previous build. Never
# chmod or run that inode. Publish a fresh build only after the launcher checks.
for dir in apps apps/nmd apps/nmd/target "apps/nmd/target/$profile"; do
  if [[ -L $dir ]]; then
    echo "ERROR: 构建目录不能是符号链接: $dir" >&2
    exit 1
  fi
done
dest="apps/nmd/target/$profile"
mkdir -p "$dest"
stage=$(mktemp -d "$dest/.build-XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
# Only a clean, syntax-checked release can be carried to another checkout.
# Local debug builds and development worktrees remain usable without Python.
unset NMD_VALIDATED_REVISION
if [[ $profile == release && -f apps/nmd/Cargo.toml ]] &&
   changes=$(git status --porcelain --untracked-files=normal) && [[ -z $changes ]]; then
  revision=$(nmd_checkout_revision "$root")
  if ! compgen -G "scripts/*.py" >/dev/null; then
    export NMD_VALIDATED_REVISION="$revision"
  elif command -v python3 >/dev/null; then
    python3 -I -c 'from pathlib import Path
for path in Path("scripts").glob("*.py"):
    compile(path.read_text(), str(path), "exec")'
    export NMD_VALIDATED_REVISION="$revision"
  else
    echo '未运行过渡期脚本语法检查。本次仅构建本地 CLI，安装和更新请使用已验证的发布产物。' >&2
  fi
fi
cargo build --manifest-path apps/nmd/Cargo.toml --locked ${flags[@]+"${flags[@]}"} --target-dir "$stage"
binary="$stage/$profile/nmd"
revision=$(nmd_checkout_revision "$root" || true)
if ! nmd_acceptable_front_door "$binary" || ! nmd_binary_matches_revision "$binary" "$revision"; then
  echo 'ERROR: 新产物未通过权限或提交校验，原有入口未变。' >&2
  exit 1
fi
if [[ -n ${NMD_VALIDATED_REVISION:-} ]] &&
   [[ $revision != "$NMD_VALIDATED_REVISION" || -n $(git status --porcelain --untracked-files=normal) ]]; then
  echo 'ERROR: 构建期间检出发生变化，未发布。' >&2
  exit 1
fi
if [[ $OSTYPE == darwin* ]]; then
  # BSD mv has no -T. Do not descend into a directory or a link to one.
  if [[ -d $dest/nmd ]]; then
    echo 'ERROR: 目标入口是目录，未发布。' >&2
    exit 1
  fi
  mv -fh "$binary" "$dest/nmd"
else
  mv -fT -- "$binary" "$dest/nmd"
fi
printf '%s\n' "已构建 $dest/nmd ($revision)"
