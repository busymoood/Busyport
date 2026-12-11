#!/usr/bin/env bash
set -euo pipefail

workspace=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
env_file="$workspace/.ai.env"
mount_args=()

if [[ -f $env_file ]]; then
  # Read only this setting; .ai.env contains Docker env-file values, not shell code.
  vault=$(awk '
    /^[[:blank:]]*OBSIDIAN_VAULT_HOST_PATH=/ {
      sub(/^[[:blank:]]*OBSIDIAN_VAULT_HOST_PATH=/, "")
      sub(/\r$/, "")
      path = $0
    }
    END { print path }
  ' "$env_file")

  if [[ -n $vault ]]; then
    if [[ $vault != /* || ! -d $vault ]]; then
      printf 'OBSIDIAN_VAULT_HOST_PATH must be an existing absolute directory on the host: %s\n' "$vault" >&2
      exit 1
    fi
    if [[ $vault == *[,\"$'\n']* ]]; then
      printf 'OBSIDIAN_VAULT_HOST_PATH must not contain commas, double quotes, or newlines.\n' >&2
      exit 1
    fi
    mount_args=(--mount "type=bind,source=$vault,target=/home/dev/obsidian-vault")
  fi
fi

exec devcontainer up --workspace-folder "$workspace" ${mount_args[@]+"${mount_args[@]}"} "$@"
