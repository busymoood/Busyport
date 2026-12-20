#!/usr/bin/env bash
# Integration test for a clean Docker runner with the local :notes tag.
set -euo pipefail
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted ]] || exit 1
trap 'echo "::error file=tests/busygo/test-busygo-note.sh,line=$LINENO::Notes check failed (exit $?)"' ERR

docker image inspect ghcr.io/busymoood/docker-ide:notes >/dev/null
if docker container inspect devbox-note >/dev/null 2>&1 ||
   docker volume inspect devbox-note-local >/dev/null 2>&1; then
  echo 'Refusing to use existing notes resources.' >&2
  exit 1
fi

tmp=$(mktemp -d)
cleanup() {
  docker rm -f devbox-note >/dev/null 2>&1 || true
  docker volume rm devbox-note-local >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT
export HOME="$tmp" DEVBOX_ENV_FILE="$tmp/missing"
unset SSH_AUTH_SOCK DEVBOX_NOTES_WORKSPACE DEVBOX_SSH_AGENT
vault="$tmp/my notes, \"archive\""
mkdir -p "$vault" "$HOME/.config/devbox"
chmod 1777 "$vault"
printf 'DEVBOX_WORKSPACE=/unused\n' > "$HOME/.config/devbox/config"
busygo() { "${BUSYGO_BIN:?}" note "$@"; }

if DEVBOX_NOTES_WORKSPACE="$tmp/missing" busygo start; then exit 1; fi
# Expand the path in the child shell, preserving spaces.
# shellcheck disable=SC2016
printf '%s\n' "$vault" | script -qec '"$BUSYGO_BIN" note start' /dev/null
grep -Fxq "DEVBOX_NOTES_WORKSPACE=$vault" "$HOME/.config/devbox/config"
grep -Fxq 'DEVBOX_WORKSPACE=/unused' "$HOME/.config/devbox/config"
busygo </dev/null
busygo status | grep devbox-note
busygo shell pwd | grep -qx /notes
busygo shell sh -ec '
  test ! -e /var/run/docker.sock
  test ! -e /host-home
  echo hello > first.md
  git config --global user.name NotesTest
'
grep -qx hello "$vault/first.md"
# Exercise VimEnter in a real, narrow terminal. Headless Neovim skips the home screen.
busygo shell sh -es <<'SH'
tmux new-session -d -x 44 -y 17 -s notes-test nvim --listen /tmp/notes-test.sock \
  -c 'autocmd VimEnter * call system("tmux wait-for -S notes-ready")'
timeout 10 tmux wait-for notes-ready
query() { nvim --server /tmp/notes-test.sock --remote-expr "$1" 2>&1; }
test "$(query '&filetype')" = notes-home
test "$(query 'maparg("s", "n")')" = " /"
test -z "$(query 'v:errmsg')"
query 'execute("edit first.md")'
test "$(query '&filetype . ":" . &wrap . ":" . &spell')" = markdown:1:1
test "$(query 'maparg("s", "n", 0, 1).desc')" = Flash
query 'execute("edit second.md")'
query 'setline(1, "draft")'
query 'execute("buffer first.md")'
query 'feedkeys(" ba", "xt")'
test "$(query 'len(getbufinfo({"buflisted": 1}))')" = 2
test "$(query 'getbufline("second.md", 1)[0]')" = draft
query 'execute("wall")'
query 'feedkeys(" ba", "xt")'
test "$(query '&filetype')" = notes-home
test "$(query 'len(getbufinfo({"buflisted": 1}))')" = 0
test -z "$(query 'v:errmsg')"
tmux kill-session -t notes-test
SH
busygo stop
busygo start
printf 'BUSYGO_TEST_SECRET=private\n' > "$DEVBOX_ENV_FILE"
busygo recreate
if busygo shell printenv BUSYGO_TEST_SECRET; then exit 1; fi
busygo shell git config --global user.name | grep -qx NotesTest
busygo shell cat first.md | grep -qx hello
