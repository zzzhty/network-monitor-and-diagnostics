#!/usr/bin/env bash
# VPS-only installer. All downloads and config validation precede activation.
# mihomo 默认取 GitHub Releases 的 latest（非预发布）。仓库不写死版本号。
# 一次安装可设置 NMD_MIHOMO_VERSION=vX.Y.Z。下载的 mihomo 必须对上发布页里的 sha256，
# 核对通过后才停服务、更换二进制、再启动。
# 成功后本脚本位于 /usr/local/bin/vps-setup，并装上同名命令 /usr/local/bin/nmd。
# 已安装的机器用 nmd mihomo-update（结束时自动执行 geo-update）或 nmd geo-update。
set -euo pipefail
BINARY=/usr/local/bin/mihomo
SETUP_BIN=/usr/local/bin/vps-setup
NMD_BIN=/usr/local/bin/nmd
CONFIG_DIR=/etc/mihomo
UNIT=/etc/systemd/system/mihomo.service
WATCHDOG_SCRIPT=/usr/local/bin/nmd-vps-watchdog
WATCHDOG_SERVICE=/etc/systemd/system/nmd-vps-watchdog.service
WATCHDOG_TIMER=/etc/systemd/system/nmd-vps-watchdog.timer
WATCHDOG_STATE=/var/lib/nmd-vps-watchdog

wait_ready() {
  local attempt trace
  for attempt in {1..10}; do
    if systemctl is-active --quiet mihomo &&
       trace=$(curl --noproxy '' --proxy "socks5h://$TSIP:1080" \
         --connect-timeout 2 --max-time 5 -fsS https://www.cloudflare.com/cdn-cgi/trace) &&
       grep -qE '^ip=[0-9a-fA-F.:]+$' <<< "$trace"; then
      echo 'PASS SOCKS5 HTTPS 出口响应'
      return 0
    fi
    sleep 1
  done
  echo 'FAIL VPS 代理未就绪；未完成部署。' >&2
  return 1
}

main() (
  # The installed copy is also /usr/local/bin/nmd. Home nmd never calls this host.
  if [[ $(basename "$0") == nmd ]]; then
    nmd_command "$@"
    exit
  fi
  case ${1:-} in
    geo|geo-update) update_geo; exit ;;
    mihomo-update)
      update_vps_mihomo
      update_geo
      exit ;;
  esac
  if [[ -n ${1:-} ]]; then
    echo '用法: vps-setup    或    nmd mihomo-update | nmd geo-update' >&2
    exit 2
  fi
  local stage was_active=0 was_enabled=0 was_watchdog=0 activated=0
  stage=$(mktemp -d)
  cleanup() {
    local result=$? rollback_failed=0 entry target
    trap - EXIT
    if (( result != 0 && activated )); then
      # Restore only installer-owned artifacts and their prior service state.
      for entry in binary config unit setup nmd watchdog watchdog-service watchdog-timer; do
        case $entry in
          binary) target=$BINARY;; config) target=$CONFIG_DIR/config.yaml;; unit) target=$UNIT;;
          setup) target=$SETUP_BIN;; nmd) target=$NMD_BIN;;
          watchdog) target=$WATCHDOG_SCRIPT;; watchdog-service) target=$WATCHDOG_SERVICE;; watchdog-timer) target=$WATCHDOG_TIMER;;
        esac
        if [[ -f $stage/old-$entry ]]; then
          if cp -p "$stage/old-$entry" "$target.restore"; then
            mv -f "$target.restore" "$target" || rollback_failed=1
          else rollback_failed=1; fi
        else
          rm -f "$target" || rollback_failed=1
        fi
      done
      systemctl daemon-reload || rollback_failed=1
      if (( was_enabled )); then systemctl enable mihomo || rollback_failed=1
      else systemctl disable mihomo || rollback_failed=1; fi
      if (( was_active )); then systemctl restart mihomo || rollback_failed=1
      else systemctl stop mihomo || rollback_failed=1; fi
      if (( was_watchdog )); then systemctl enable nmd-vps-watchdog.timer && systemctl restart nmd-vps-watchdog.timer || rollback_failed=1
      else systemctl disable --now nmd-vps-watchdog.timer || rollback_failed=1; fi
      echo '部署失败；已尝试恢复原文件和服务状态，请检查日志。' >&2
    fi
    if (( rollback_failed )); then
      # Same bash 3.2 rule as local-setup.sh: U+FF0C is EF BC 8C, so an
      # unbraced $stage would be looked up as stage plus the lead byte.
      echo "恢复未完成；原文件备份保留在 ${stage}，请先恢复后再删除。" >&2
      result=1
    else
      rm -rf -- "$stage"
    fi
    exit "$result"
  }
  trap cleanup EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM
  # Do not replace masked units or follow operator-managed artifact symlinks.
  local target
  for target in "$BINARY" "$SETUP_BIN" "$NMD_BIN" "$CONFIG_DIR/config.yaml" "$UNIT" "$WATCHDOG_SCRIPT" "$WATCHDOG_SERVICE" "$WATCHDOG_TIMER"; do
    if [[ -L $target || ( -e $target && ! -f $target ) ]]; then
      echo "拒绝替换非普通文件: $target" >&2
      exit 1
    fi
  done
  case "$(uname -m)" in
    x86_64) A=amd64 ;;
    aarch64) A=arm64 ;;
    *) echo "不支持的架构: $(uname -m)" >&2; exit 1 ;;
  esac
  LVL=
  if [[ $A == amd64 ]] && grep -qm1 avx2 /proc/cpuinfo; then LVL=-v3; fi
  body=$(mihomo_release_body)
  VER=$(mihomo_tag_from_body "$body")
  name="mihomo-linux-${A}${LVL}-${VER}.gz"
  digest=$(mihomo_digest_for "$body" "$name")
  URL="https://github.com/MetaCubeX/mihomo/releases/download/${VER}/${name}"
  curl --connect-timeout 10 --max-time 120 -fsSL -o "$stage/mihomo.gz" "$URL"
  check_sha256 "$digest" "$stage/mihomo.gz" || exit 1
  gunzip "$stage/mihomo.gz"
  chmod 755 "$stage/mihomo"
  TSIP=$(tailscale ip -4 | head -1)
  [[ $TSIP =~ ^100\.[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo '无有效 Tailscale IPv4' >&2; exit 1; }
  mkdir "$stage/config"
  cat > "$stage/config/config.yaml" <<EOF
mixed-port: 1080
bind-address: $TSIP
allow-lan: true
ipv6: true
log-level: warning
rules:
  - MATCH,DIRECT
EOF
  "$stage/mihomo" -t -d "$stage/config"
  cat > "$stage/unit" <<EOF
[Unit]
Description=mihomo tailnet proxy egress
After=tailscaled.service network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=$BINARY -d $CONFIG_DIR
Restart=always
RestartSec=5
LimitNOFILE=65535

[Install]
WantedBy=multi-user.target
EOF
  # mihomo intermittently stalls without exiting (observed 2026-11-01: 62
  # minutes unresponsive, zero log lines, Restart=always useless). A local
  # watchdog restarts it after consecutive failed egress checks; the direct
  # control fetch keeps a VPS-side internet outage from counting as a stall.
  cat > "$stage/watchdog" <<EOF
#!/usr/bin/env bash
# Restart mihomo when its SOCKS5 egress stops answering while the process
# keeps running. Strikes reset on the first success; direct-egress failure
# skips the round entirely (not a mihomo fault).
set -euo pipefail
TSIP=\$(tailscale ip -4 | head -1)
URL=https://www.gstatic.com/generate_204
STATE=$WATCHDOG_STATE
STRIKES=3
mkdir -p "\$STATE"
log() { echo "\$(date -u +%FT%TZ) \$*" >>"\$STATE/last-check"; }
curl --noproxy '' --connect-timeout 3 --max-time 8 -fsS -o /dev/null "\$URL" || { log 'skip: direct egress down'; exit 0; }
if curl --noproxy '' --proxy "socks5h://\$TSIP:1080" --connect-timeout 3 --max-time 8 -fsS -o /dev/null "\$URL"; then
  log ok; rm -f "\$STATE/strikes"; exit 0
fi
n=\$(( \$(cat "\$STATE/strikes" 2>/dev/null || echo 0) + 1 ))
echo "\$n" >"\$STATE/strikes"
log "fail strike \$n/\$STRIKES"
if (( n >= STRIKES )); then
  echo "\$(date -u +%FT%TZ) restarting mihomo after \$n strikes" | systemd-cat -t nmd-vps-watchdog -p warning
  rm -f "\$STATE/strikes"
  systemctl restart mihomo
fi
EOF
  cat > "$stage/watchdog-service" <<EOF
[Unit]
Description=NMD VPS mihomo stall watchdog
After=mihomo.service

[Service]
Type=oneshot
ExecStart=$WATCHDOG_SCRIPT
EOF
  cat > "$stage/watchdog-timer" <<EOF
[Unit]
Description=Run the NMD VPS mihomo stall watchdog every minute

[Timer]
OnBootSec=2min
OnUnitActiveSec=1min

[Install]
WantedBy=timers.target
EOF
  systemctl is-active --quiet mihomo && was_active=1
  systemctl is-enabled --quiet mihomo && was_enabled=1
  systemctl is-enabled --quiet nmd-vps-watchdog.timer && was_watchdog=1
  [[ ! -f $BINARY ]] || cp -p "$BINARY" "$stage/old-binary"
  [[ ! -f $SETUP_BIN ]] || cp -p "$SETUP_BIN" "$stage/old-setup"
  [[ ! -f $NMD_BIN ]] || cp -p "$NMD_BIN" "$stage/old-nmd"
  [[ ! -f $CONFIG_DIR/config.yaml ]] || cp -p "$CONFIG_DIR/config.yaml" "$stage/old-config"
  [[ ! -f $UNIT ]] || cp -p "$UNIT" "$stage/old-unit"
  [[ ! -f $WATCHDOG_SCRIPT ]] || cp -p "$WATCHDOG_SCRIPT" "$stage/old-watchdog"
  [[ ! -f $WATCHDOG_SERVICE ]] || cp -p "$WATCHDOG_SERVICE" "$stage/old-watchdog-service"
  [[ ! -f $WATCHDOG_TIMER ]] || cp -p "$WATCHDOG_TIMER" "$stage/old-watchdog-timer"
  activated=1
  # Hash and config validation already passed. Stop before replacing the binary.
  if (( was_active )); then systemctl stop mihomo; fi
  install -d "$(dirname "$BINARY")" "$CONFIG_DIR" "$(dirname "$UNIT")" "$(dirname "$WATCHDOG_SCRIPT")" "$(dirname "$SETUP_BIN")" "$(dirname "$NMD_BIN")" "$WATCHDOG_STATE"
  # Rename avoids writing through a running executable (ETXTBSY).
  install -m755 "$stage/mihomo" "$BINARY.new"
  mv -f "$BINARY.new" "$BINARY"
  cp -p "${BASH_SOURCE[0]}" "$stage/self"
  install -m755 "$stage/self" "$SETUP_BIN.new"
  mv -f "$SETUP_BIN.new" "$SETUP_BIN"
  install -m755 "$stage/self" "$NMD_BIN.new"
  mv -f "$NMD_BIN.new" "$NMD_BIN"
  install -m644 "$stage/config/config.yaml" "$CONFIG_DIR/config.yaml"
  install -m644 "$stage/unit" "$UNIT"
  install -m755 "$stage/watchdog" "$WATCHDOG_SCRIPT"
  install -m644 "$stage/watchdog-service" "$WATCHDOG_SERVICE"
  install -m644 "$stage/watchdog-timer" "$WATCHDOG_TIMER"
  systemctl daemon-reload
  systemctl enable mihomo nmd-vps-watchdog.timer
  systemctl restart mihomo
  systemctl restart nmd-vps-watchdog.timer
  wait_ready
  activated=0
  if [[ -n ${NMD_MIHOMO_VERSION:-} ]]; then
    echo "== VPS 侧完成 ✓ ($VER, NMD_MIHOMO_VERSION) =="
  else
    echo "== VPS 侧完成 ✓ ($VER, GitHub latest) =="
  fi
)

mihomo_release_body() {
  local url
  if [[ -n ${NMD_MIHOMO_VERSION:-} ]]; then
    [[ $NMD_MIHOMO_VERSION =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
      echo '无法确认 mihomo 版本；默认使用 GitHub latest，或设置 NMD_MIHOMO_VERSION=vX.Y.Z' >&2
      return 1
    }
    url="https://api.github.com/repos/MetaCubeX/mihomo/releases/tags/${NMD_MIHOMO_VERSION}"
  else
    url=https://api.github.com/repos/MetaCubeX/mihomo/releases/latest
  fi
  curl --connect-timeout 10 --max-time 30 -fsSL "$url"
}

mihomo_tag_from_body() {
  local body=$1 tag=
  if [[ -n ${NMD_MIHOMO_VERSION:-} ]]; then
    tag=$NMD_MIHOMO_VERSION
  else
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

mihomo_digest_for() {
  local body=$1 name=$2 chunk digest
  if [[ $body == *"\"name\": \"${name}\""* ]]; then
    chunk=${body#*"\"name\": \"${name}\""}
  elif [[ $body == *"\"name\":\"${name}\""* ]]; then
    chunk=${body#*"\"name\":\"${name}\""}
  else
    echo "发布页没有资产 ${name}" >&2
    return 1
  fi
  if [[ $chunk == *'"digest": "sha256:'* ]]; then
    digest=${chunk#*'"digest": "sha256:'}
  elif [[ $chunk == *'"digest":"sha256:'* ]]; then
    digest=${chunk#*'"digest":"sha256:'}
  else
    echo "发布页没有 ${name} 的 sha256" >&2
    return 1
  fi
  digest=${digest:0:64}
  [[ $digest =~ ^[0-9a-f]{64}$ ]] || { echo "发布页没有 ${name} 的 sha256" >&2; return 1; }
  printf '%s\n' "$digest"
}

check_sha256() {
  local digest=$1 file=$2
  command -v sha256sum >/dev/null || { echo '缺少 sha256sum' >&2; return 1; }
  [[ $digest =~ ^[0-9a-f]{64}$ ]] || { echo 'sha256 无效' >&2; return 1; }
  ( cd "$(dirname "$file")" && echo "$digest  $(basename "$file")" | sha256sum -c - >/dev/null )
}

checksum_digest() {
  local sumfile=$1 name=$2 sum
  sum=$(awk -v name="$name" '{ file=$2; sub(/^\*/, "", file); if (file == name) { print $1; exit } }' "$sumfile")
  [[ $sum =~ ^[0-9a-f]{64}$ ]] || { echo "校验文件缺少 ${name}" >&2; return 1; }
  printf '%s\n' "$sum"
}

download_update_asset() {
  local seconds=$1 dest=$2 url=$3
  local -a progress=(--silent)
  if [[ -t 2 ]]; then progress=(--no-silent --progress-bar); fi
  printf '正在下载 %s\n' "${url##*/}" >&2
  curl --connect-timeout 10 --max-time "$seconds" -fSL "${progress[@]}" -o "$dest" "$url"
}

update_geo() {
  local stage was_active=0 name digest base dest
  stage=$(mktemp -d)
  trap '[[ -n ${stage:-} ]] && rm -rf -- "$stage"; trap - RETURN' RETURN
  base=https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest
  for name in geoip.metadb geosite.dat; do
    download_update_asset 180 "$stage/$name" "$base/$name"
    printf '正在校验 %s 的 SHA-256\n' "$name" >&2
    curl --connect-timeout 10 --max-time 30 -fsSL -o "$stage/$name.sha256sum" "$base/$name.sha256sum"
    digest=$(checksum_digest "$stage/$name.sha256sum" "$name")
    check_sha256 "$digest" "$stage/$name" || return 1
  done
  install -d "$CONFIG_DIR"
  for dest in "$CONFIG_DIR/geoip.metadb" "$CONFIG_DIR/GeoSite.dat"; do
    if [[ -L $dest || ( -e $dest && ! -f $dest ) ]]; then
      echo "拒绝替换非普通文件: $dest" >&2
      return 1
    fi
  done
  [[ ! -f $CONFIG_DIR/geoip.metadb ]] || cp -p "$CONFIG_DIR/geoip.metadb" "$stage/old-geoip.metadb"
  [[ ! -f $CONFIG_DIR/GeoSite.dat ]] || cp -p "$CONFIG_DIR/GeoSite.dat" "$stage/old-GeoSite.dat"
  echo '正在安装地理数据' >&2
  systemctl is-active --quiet mihomo && was_active=1
  if (( was_active )); then systemctl stop mihomo; fi
  install -m644 "$stage/geoip.metadb" "$CONFIG_DIR/geoip.metadb.new"
  mv -f "$CONFIG_DIR/geoip.metadb.new" "$CONFIG_DIR/geoip.metadb"
  install -m644 "$stage/geosite.dat" "$CONFIG_DIR/GeoSite.dat.new"
  mv -f "$CONFIG_DIR/GeoSite.dat.new" "$CONFIG_DIR/GeoSite.dat"
  if (( was_active )); then
    if ! systemctl restart mihomo; then
      [[ ! -f $stage/old-geoip.metadb ]] || cp -p "$stage/old-geoip.metadb" "$CONFIG_DIR/geoip.metadb"
      [[ ! -f $stage/old-GeoSite.dat ]] || cp -p "$stage/old-GeoSite.dat" "$CONFIG_DIR/GeoSite.dat"
      systemctl restart mihomo || true
      echo 'FAIL 地理数据更新后未就绪；已尝试恢复原文件' >&2
      return 1
    fi
  fi
  echo 'PASS geoip.metadb GeoSite.dat'
}

update_vps_mihomo() {
  local stage was_active=0 A LVL body VER name digest
  command -v sha256sum >/dev/null || { echo '缺少 sha256sum' >&2; return 1; }
  case "$(uname -m)" in
    x86_64) A=amd64 ;;
    aarch64) A=arm64 ;;
    *) echo "不支持的架构: $(uname -m)" >&2; return 1 ;;
  esac
  LVL=
  if [[ $A == amd64 ]] && grep -qm1 avx2 /proc/cpuinfo; then LVL=-v3; fi
  stage=$(mktemp -d)
  trap '[[ -n ${stage:-} ]] && rm -rf -- "$stage"; trap - RETURN' RETURN
  echo '正在读取 mihomo 发布信息' >&2
  body=$(mihomo_release_body)
  VER=$(mihomo_tag_from_body "$body")
  name="mihomo-linux-${A}${LVL}-${VER}.gz"
  digest=$(mihomo_digest_for "$body" "$name")
  download_update_asset 120 "$stage/mihomo.gz" \
    "https://github.com/MetaCubeX/mihomo/releases/download/${VER}/${name}"
  printf '正在校验 %s 的 SHA-256\n' "$name" >&2
  check_sha256 "$digest" "$stage/mihomo.gz" || return 1
  gunzip "$stage/mihomo.gz"
  chmod 755 "$stage/mihomo"
  if [[ -L $BINARY || ( -e $BINARY && ! -f $BINARY ) ]]; then
    echo "拒绝替换非普通文件: $BINARY" >&2
    return 1
  fi
  [[ ! -f $BINARY ]] || cp -p "$BINARY" "$stage/old-binary"
  printf '正在安装 mihomo %s\n' "$VER" >&2
  systemctl is-active --quiet mihomo && was_active=1
  if (( was_active )); then systemctl stop mihomo; fi
  install -d "$(dirname "$BINARY")"
  install -m755 "$stage/mihomo" "$BINARY.new"
  mv -f "$BINARY.new" "$BINARY"
  if (( was_active )); then
    if ! systemctl restart mihomo; then
      if [[ -f $stage/old-binary ]]; then
        cp -p "$stage/old-binary" "$BINARY" || true
        systemctl restart mihomo || true
      fi
      echo 'FAIL mihomo 更新后未就绪；已尝试恢复原二进制' >&2
      return 1
    fi
  fi
  echo "PASS mihomo $VER"
}

nmd_command() {
  case ${1:-} in
    geo-update) update_geo ;;
    mihomo-update)
      update_vps_mihomo
      update_geo
      ;;
    *) echo '用法: nmd mihomo-update | nmd geo-update' >&2; return 2 ;;
  esac
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then main "$@"; fi
