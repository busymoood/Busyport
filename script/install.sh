#!/usr/bin/env bash
set -euo pipefail

fail() {
  printf 'Error: %s\n' "$*" >&2
  exit 1
}

main() {
  local bin="$HOME/.local/bin" settings="$HOME/.config/devbox"
  local workspace=${DEVBOX_WORKSPACE:-"$HOME/devbox/workspaces"}
  local host_home=${DEVBOX_HOST_HOME:-"$HOME/devbox/host-share"}
  local env_file=${DEVBOX_ENV_FILE:-"$settings/.ai.env"}
  local os hint answer path source_dir

  os=$(uname -s)
  printf 'Busyport installation (%s, %s)\n' "$os" "$(uname -m)"
  case "$os" in
    Darwin) hint='brew install flock' ;;
    Linux) hint='install util-linux with your package manager' ;;
    *) fail "unsupported system: $os" ;;
  esac
  command -v docker >/dev/null || fail 'install Docker: https://docs.docker.com/get-docker/'
  docker info >/dev/null 2>&1 || fail 'start Docker and check that docker info works without sudo.'
  command -v flock >/dev/null || fail "flock is required: $hint"

  umask 077
  mkdir -p "$bin" "$settings"
  tmp=$(mktemp "$bin/.busygo.XXXXXX")
  trap 'rm -f "$tmp"' EXIT
  if [[ -n ${BASH_SOURCE[0]:-} && -f ${BASH_SOURCE[0]:-} ]]; then
    source_dir=$(dirname "${BASH_SOURCE[0]}")
    cp "$source_dir/busygo.sh" "$tmp"
  else
    curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/busygo.sh -o "$tmp"
  fi
  [[ -s $tmp ]] || fail 'empty BusyGo script.'
  bash -n "$tmp"
  chmod 755 "$tmp"

  if [[ -f $settings/config ]]; then
    printf 'Keeping existing configuration: %s/config\n' "$settings"
  else
    # stdin may contain the installer itself (curl | bash).
    if { exec 3<>/dev/tty; } 2>/dev/null; then
      printf 'Workspace directory [%s]: ' "$workspace" >&3
      IFS= read -r answer <&3 || fail 'installation cancelled.'
      exec 3>&-
      workspace=${answer:-$workspace}
    fi
    case "$workspace" in
      \~/*) workspace="$HOME/${workspace:2}" ;;
      /*) ;;
      *) workspace="$PWD/$workspace" ;;
    esac
    for path in "$workspace" "$host_home" "$env_file"; do
      [[ $path == /* && $path != *$'\n'* && $path != *:* ]] ||
        fail "expected an absolute path without colons or newlines: $path"
    done
    mkdir -p "$workspace" "$host_home" "$(dirname "$env_file")"
    if [[ ! -e $env_file ]]; then
      (set -C; : > "$env_file")
    fi
    [[ -f $env_file && -r $env_file ]] || fail "cannot read $env_file"
    (set -C; printf 'DEVBOX_WORKSPACE=%s\nDEVBOX_HOST_HOME=%s\nDEVBOX_ENV_FILE=%s\n' \
      "$workspace" "$host_home" "$env_file" > "$settings/config")
    printf 'Workspace: %s\nConfiguration: %s/config\n' "$workspace" "$settings"
  fi

  mv -f "$tmp" "$bin/busygo"
  printf 'Installed %s/busygo\n\nGet started:\n' "$bin"
  case ":$PATH:" in
    *":$bin:"*) ;;
    *) printf "  export PATH=\"\$HOME/.local/bin:\$PATH\"\n" ;;
  esac
  printf '  busygo start\n  busygo shell\n\nOther profiles:\n  busygo rust\n  busygo note\n'
}

main
