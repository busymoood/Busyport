#!/usr/bin/env bash
set -eu

# Use an executable path, never a shell command string (even under script(1)).
if [[ -n ${BUSYGO_BIN:-} ]]; then
  exec "$BUSYGO_BIN" "$@"
fi
exec bash script/busygo.sh "$@"
