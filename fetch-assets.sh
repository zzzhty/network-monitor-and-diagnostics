#!/usr/bin/env bash
# 下载被 .gitignore 排除的二进制资产 (mihomo deb + geodata)
# 如需代理下载，请由操作者显式设置 HTTPS_PROXY；仓库不预设个人出口。
# mihomo 默认取 GitHub Releases 的 latest（非预发布）。仓库不写死版本号。
# 一次下载可设置 NMD_MIHOMO_VERSION=vX.Y.Z。地理数据仍用 meta-rules-dat 的 latest。
set -euo pipefail
cd "$(dirname "$0")"

mihomo_release_tag() {
  local body tag
  if [[ -n ${NMD_MIHOMO_VERSION:-} ]]; then
    tag=$NMD_MIHOMO_VERSION
  else
    body=$(curl --connect-timeout 10 --max-time 30 -fsSL \
      https://api.github.com/repos/MetaCubeX/mihomo/releases/latest) || return 1
    tag=
    while IFS= read -r line; do
      if [[ $line =~ \"tag_name\"[[:space:]]*:[[:space:]]*\"(v[0-9][^\"]*)\" ]]; then
        tag=${BASH_REMATCH[1]}
        break
      fi
    done <<<"$body"
  fi
  [[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    echo '无法确认 mihomo 版本；默认使用 GitHub latest，或设置 NMD_MIHOMO_VERSION=vX.Y.Z' >&2
    return 1
  }
  printf '%s\n' "$tag"
}

case "$(uname -m)" in
  x86_64) ARCH=amd64 ;;
  aarch64) ARCH=arm64 ;;
  *) echo '仅支持 Linux amd64 / arm64' >&2; exit 1 ;;
esac
stage=$(mktemp -d .assets.XXXXXX)
trap 'rm -rf -- "$stage"' EXIT
VER=$(mihomo_release_tag)
if [[ -n ${NMD_MIHOMO_VERSION:-} ]]; then
  echo ">> mihomo $VER (NMD_MIHOMO_VERSION)"
else
  echo ">> mihomo $VER (GitHub latest)"
fi
curl -fsSL --connect-timeout 10 --max-time 180 --retry 3 -o "$stage/mihomo.deb" "https://github.com/MetaCubeX/mihomo/releases/download/$VER/mihomo-linux-$ARCH-$VER.deb"
echo ">> geodata (latest)"
curl -fsSL --connect-timeout 10 --max-time 180 --retry 3 -o "$stage/geoip.metadb" https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/geoip.metadb
curl -fsSL --connect-timeout 10 --max-time 180 --retry 3 -o "$stage/GeoSite.dat" https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/geosite.dat
mv -f "$stage/mihomo.deb" "$stage/geoip.metadb" "$stage/GeoSite.dat" .
ls -lh mihomo.deb geoip.metadb GeoSite.dat
echo "== 完成 =="
