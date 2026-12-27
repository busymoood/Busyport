#!/usr/bin/env bash
# Only for disposable GitHub-hosted Docker runners.
# Set BUSYGO_BIN to a compiled Linux busygo executable.
set -euo pipefail
trap 'echo "::error file=tests/busygo/ide.sh,line=$LINENO::IDE check failed (exit $?)"' ERR
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted ]] || exit 1
image=ghcr.io/busymoood/docker-ide:latest
docker image inspect "$image" >/dev/null
if docker container inspect devbox >/dev/null 2>&1 ||
   [[ -n $(docker volume ls -q --filter 'name=^devbox-(local|docker)$') ]]; then
  echo 'Refusing to use existing IDE resources.' >&2
  exit 1
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME="$tmp" DEVBOX_ENV_FILE="$tmp/.ai.env"
export DEVBOX_WORKSPACE="$tmp/my projects" DEVBOX_HOST_HOME="$tmp/share"
unset SSH_AUTH_SOCK
mkdir -p "$DEVBOX_WORKSPACE" "$DEVBOX_HOST_HOME"
chmod 1777 "$DEVBOX_WORKSPACE"
echo BUSYGO_TEST=first > "$DEVBOX_ENV_FILE"
busygo() { "${BUSYGO_BIN:?}" "$@"; }
# Reproduce a stopped v1 installation without keeping a second CLI.
mkdir -p "$HOME/.config/devbox"
printf 'DEVBOX_WORKSPACE=%s\nDEVBOX_HOST_HOME=%s\nDEVBOX_ENV_FILE=%s\n' \
  "$DEVBOX_WORKSPACE" "$DEVBOX_HOST_HOME" "$DEVBOX_ENV_FILE" > "$HOME/.config/devbox/config"
previous=$(docker create --name devbox --restart unless-stopped --pull never \
  -v devbox-local:/home/dev/.local -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock -v "$DEVBOX_WORKSPACE:/workspace" \
  -v "$DEVBOX_HOST_HOME:/host-home" --env-file "$DEVBOX_ENV_FILE" "$image" sleep infinity)
env -u DEVBOX_WORKSPACE -u DEVBOX_HOST_HOME -u DEVBOX_ENV_FILE "${BUSYGO_BIN:?}" start
test "$previous" = "$(docker inspect -f '{{.Id}}' devbox)"
busygo list --type busyport --names | grep -qx devbox
busygo attach devbox <<'SH'
test "$PWD" = /workspace && test "$(id -un)" = dev && test -n "$ZSH_VERSION"
SH
busygo shell sh -es <<'SH'
  test "$PWD" = /workspace
  test -S /var/run/docker.sock
  test "$BUSYGO_TEST" = first
  mkdir -p ~/.local/share/opencode
  touch ~/.local/marker ~/.local/share/opencode/marker
  echo hello > project.txt
SH
busygo stop
busygo start
echo BUSYGO_TEST=second > "$DEVBOX_ENV_FILE"
state=$(docker inspect -f '{{range .Mounts}}{{if eq .Destination "/home/dev/.local/state/opencode"}}{{.Name}}{{end}}{{end}}' devbox)
docker volume inspect "$state" >/dev/null
busygo recreate
if docker volume inspect "$state" >/dev/null 2>&1; then exit 1; fi
docker volume inspect devbox-local devbox-docker >/dev/null
busygo shell sh -es <<'SH'
  test "$BUSYGO_TEST" = second
  test -f ~/.local/marker
  test -f ~/.local/share/opencode/marker
SH
docker tag "$image" busygo-test:ide
busygo uninstall <<< y
docker volume inspect devbox-local >/dev/null
docker tag busygo-test:ide "$image"
busygo start
busygo shell test -f /home/dev/.local/marker
busygo uninstall --purge <<< PURGE
if docker volume inspect devbox-local >/dev/null 2>&1; then exit 1; fi
grep -qx hello "$DEVBOX_WORKSPACE/project.txt"
