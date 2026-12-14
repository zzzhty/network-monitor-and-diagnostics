#!/usr/bin/env bash
# Run after scripts/build-nmd.sh on the clean macOS target revision.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $OSTYPE != darwin* || $EUID == 0 ]]; then
  echo '请以 macOS 普通用户运行。' >&2
  exit 1
fi
tmp=$(mktemp -d)
tmp=$(cd "$tmp" && pwd -P)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" XDG_STATE_HOME="$tmp/state"
export NMD_REPOSITORY="$tmp/origin.git" GIT_CONFIG_NOSYSTEM=1
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE NMD_PYTHON SUDO_USER
mkdir "$HOME" "$tmp/tools"
revision=$(git rev-parse --verify HEAD)
git init --quiet --bare -b main "$NMD_REPOSITORY"
git -C "$NMD_REPOSITORY" fetch --update-shallow -q "$PWD" "$revision:refs/heads/main"
cat > "$tmp/tools/blocked" <<'TRAP'
#!/bin/sh
echo "$0" >> "$HOME/unexpected-command"
exit 99
TRAP
chmod 700 "$tmp/tools/blocked"
for tool in python python3 sudo launchctl cargo; do
  ln -s blocked "$tmp/tools/$tool"
done
export PATH="$tmp/tools:/usr/bin:/bin"
root="$HOME/个人 安装"
cli="$HOME/bin/nmd"
release="$root/apps/nmd/target/release/nmd"
options=(--no-path --home "$root" --bin-dir "$HOME/bin")
expect_error() {
  local reason=$1
  shift
  if "$@" >"$tmp/error" 2>&1 || ! grep -Fq "$reason" "$tmp/error"; then
    cat "$tmp/error" >&2
    echo "未得到预期错误 $reason" >&2
    exit 1
  fi
}
expect_error 'macOS 仅支持个人范围' ./install.sh "${options[@]}"
expect_error 'macOS 仅支持个人范围' ./install.sh --system --manager-only "${options[@]}"
[[ ! -e $root && ! -e $cli ]]
unset NMD_MACOS_BINARY
expect_error NMD_MACOS_BINARY /bin/bash -s -- --manager-only "${options[@]}" < install.sh
[[ ! -e $root && ! -e $cli ]]
NMD_MACOS_BINARY="$PWD/apps/nmd/target/release/nmd" /bin/bash -s -- --manager-only --no-path --home "$HOME/stream" --bin-dir "$HOME/stream-bin" < install.sh
[[ $("$HOME/stream-bin/nmd" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
umask 0002
./install.sh --manager-only "${options[@]}"
[[ $("$cli" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
[[ $(git -C "$root" config nmd.pendingApply) == true ]]
"$cli" update
"$cli" apply
expect_error daemon_config_missing "$cli" macos daemon install
printf '%s\n' '{"server":"100.64.1.5","port":1080}' > "$HOME/inputs.json"
chmod 600 "$HOME/inputs.json"
"$cli" macos daemon init --inputs "$HOME/inputs.json" >/dev/null
"$cli" macos daemon on-boot on >/dev/null
expect_error rust_daemon_on_boot_unsupported "$cli" macos daemon install
[[ ! -e "$HOME/Library/LaunchAgents/io.github.zzzhty.nmd-daemon.plist" ]]
[[ $(git -C "$root" config nmd.appliedRevision) == "$revision" ]]
[[ $(git -C "$root" config nmd.pendingApply) == false ]]
git -C "$root" config nmd.daemonReceipt '{}'
expect_error '常驻守护收据无法读取' "$cli" refresh
[[ $(git -C "$root" config nmd.pendingApply) == true ]]
git -C "$root" config --unset nmd.daemonReceipt
"$cli" refresh
# A linked destination must never be used as the publication target.
mv "$release" "$tmp/previous"
expect_error 'build-nmd.sh' "$cli" version
printf 'stale entry\n' > "$release"
chmod 700 "$release"
expect_error 'build-nmd.sh' "$cli" version
unlink "$release"
ln -s "$tmp/previous" "$release"
expect_error 'build-nmd.sh' "$cli" version
expect_error '拒绝覆盖' ./nmd update --home "$root"
[[ -L $release && -x $tmp/previous ]]
unlink "$release"
./nmd update --home "$root"
[[ $("$cli" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
[[ $(git -C "$root" config nmd.pendingApply) == false ]]
if git rev-parse --verify -q HEAD^ >/dev/null; then
  # Model an older installation and an interrupted fast-forward.
  old=$(git rev-parse HEAD^)
  git -C "$root" switch -q -C main "$old"
  printf 'previous entry\n' > "$release"
  cat > "$tmp/tools/git" <<'GIT'
#!/bin/sh
if [ "$3" = merge ]; then exit 42; fi
exec /usr/bin/git "$@"
GIT
  chmod 700 "$tmp/tools/git"
  if ./nmd update --home "$root"; then exit 1; else [[ $? == 42 ]]; fi
  [[ $(cat "$release") == 'previous entry' ]]
  [[ $(git -C "$root" rev-parse HEAD) == "$old" ]]
  [[ $(git -C "$root" config nmd.pendingApply) == false ]]
  unlink "$tmp/tools/git"
  ./nmd update --home "$root"
  [[ $("$cli" version --build) == "NMD_BUILD_REVISION=$revision;" ]]
  [[ $(git -C "$root" config nmd.pendingApply) == true ]]
fi
[[ ! -e "$HOME/unexpected-command" ]]
