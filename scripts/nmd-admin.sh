# Linux privileged operations use only the administrator-provisioned executable.
# Do not search PATH or source the user's launcher to discover this file.
nmd_admin_binary() {
  local dir mode
  for dir in / /usr /usr/local /usr/local/libexec /usr/local/libexec/nmd; do
    [[ ! -L "$dir" ]] || return 1
    if [[ "$dir" == /usr/local/libexec/nmd ]]; then
      [[ -f "$dir" && -x "$dir" && $(/usr/bin/stat -c '%h' "$dir") == 1 ]] || return 1
    else
      [[ -d "$dir" ]] || return 1
    fi
    [[ $(/usr/bin/stat -c '%u' "$dir") == 0 ]] || return 1
    mode=$(/usr/bin/stat -c '%a' "$dir") || return 1
    (( (8#$mode & 022) == 0 )) || return 1
  done
  printf '%s\n' /usr/local/libexec/nmd
}
