#!/usr/bin/env bash
# Exercise the release carrier and the installed launcher without user services,
# a network remote, real credentials, or the developer's HOME.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $OSTYPE != linux* || $EUID == 0 ]]; then
  echo '需要以普通用户在 Linux 上测试。' >&2
  exit 1
fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" XDG_STATE_HOME="$tmp/state"
export NMD_REPOSITORY="$tmp/origin.git" GIT_CONFIG_NOSYSTEM=1
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE NMD_PYTHON
mkdir "$HOME" "$tmp/tools"
revision=$(git rev-parse --verify HEAD)
git init --quiet --bare -b main "$NMD_REPOSITORY"
git -C "$NMD_REPOSITORY" fetch --update-shallow -q "$PWD" "$revision:refs/heads/main"
cat > "$tmp/tools/python3" <<'TRAP'
#!/bin/sh
touch "$HOME/interpreter-called"
exit 99
TRAP
chmod 700 "$tmp/tools/python3"
ln -s python3 "$tmp/tools/python"
export PATH="$tmp/tools:/usr/bin:/bin"
umask 0002
root="$HOME/个人 安装"
cli="$HOME/bin/nmd"
./install.sh --manager-only --no-path --home "$root" --bin-dir "$HOME/bin"
[[ $("$cli" version) == "$revision" ]]
"$cli" update --check
"$cli" monitor config-check --config "$root/examples/monitor-local.json"
"$cli" desktop status
"$cli" channel auto enable --help
if "$cli" version invalid; then exit 1; fi
# A failed or interrupted publication cannot fall through to the old manager.
release="$root/apps/nmd/target/release/nmd"
chmod g+w "$release"
if "$cli" version --build; then exit 1; fi
./nmd update --home "$root"
[[ $("$cli" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
# Streamed installs now require a validated Rust artifact too.
stream_root="$HOME/流式 安装"
NMD_LINUX_BINARY="$PWD/apps/nmd/target/release/nmd" bash -s -- \
  --manager-only --no-path --home "$stream_root" --bin-dir "$HOME/stream-bin" < install.sh
[[ $("$HOME/stream-bin/nmd" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
[[ ! -e "$HOME/interpreter-called" ]]
