#!/usr/bin/env bash
# Run on a clean Docker host with a locally built :rust image.
set -euo pipefail
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted ]] || exit 1
trap 'echo "::error file=tests/busygo/test-busygo-rust.sh,line=$LINENO::Rust check failed (exit $?)"' ERR

docker image inspect ghcr.io/busymoood/docker-ide:rust >/dev/null
if docker container inspect devbox-rust >/dev/null 2>&1 ||
   [[ -n $(docker volume ls -q --filter name=devbox-rust) ]]; then
  echo 'Refusing to use existing Rust resources.' >&2
  exit 1
fi

tmp=$(mktemp -d)
cleanup() {
  docker rm -fv devbox-rust >/dev/null 2>&1 || true
  docker volume rm devbox-rust-{toolchains,registry,git,docker,local} >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
export HOME="$tmp" DEVBOX_ENV_FILE="$tmp/.ai.env"
export DEVBOX_WORKSPACE="$tmp/default" DEVBOX_HOST_HOME="$tmp/share"
unset SSH_AUTH_SOCK DEVBOX_SSH_AGENT DEVBOX_RUST_WORKSPACE
mkdir -p "$tmp/.config/devbox" "$tmp/Rust Projects" "$tmp/share" "$tmp/default"
chmod 1777 "$tmp/Rust Projects"
touch "$DEVBOX_ENV_FILE"
printf 'DEVBOX_RUST_WORKSPACE=%s/Rust Projects\n' "$tmp" > "$tmp/.config/devbox/config"
busygo() { "${BUSYGO_BIN:?}" rust "$@"; }

busygo </dev/null
busygo status | grep devbox-rust
busygo shell cargo new --vcs none hello
busygo shell sh -ec 'cd hello && cargo run --offline && touch ~/.cargo/registry/marker ~/.rustup/marker'
test -f "$tmp/Rust Projects/hello/src/main.rs"
# Cargo creates nested directories as UID 1000. Let a runner with another UID
# clean up the temporary project after the container has been removed.
busygo shell find hello -type d -exec chmod a+rwx '{}' +
busygo stop
busygo start
busygo recreate
busygo shell sh -ec 'test -f ~/.cargo/registry/marker && test -f ~/.rustup/marker && rust-analyzer --version'
