#!/usr/bin/env bash
# Build the Linux checkout CLI without changing the caller's permissions.
set -euo pipefail
umask go-w
root=$(cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
source ./nmd

profile=release
flags=(--release)
if [[ $OSTYPE != linux* || $# -gt 1 || ($# == 1 && $1 != --debug) ]]; then
  echo '用法（Linux）: ./scripts/build-nmd.sh [--debug]' >&2
  exit 2
fi
if [[ $# == 1 ]]; then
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
cargo build --manifest-path apps/nmd/Cargo.toml --locked "${flags[@]}" --target-dir "$stage"
binary="$stage/$profile/nmd"
revision=$(nmd_checkout_revision "$root" || true)
if ! nmd_acceptable_front_door "$binary" || ! nmd_binary_matches_revision "$binary" "$revision"; then
  echo 'ERROR: 新产物未通过权限或提交校验，原有入口未变。' >&2
  exit 1
fi
mv -fT -- "$binary" "$dest/nmd"
printf '%s\n' "已构建 $dest/nmd ($revision)"
