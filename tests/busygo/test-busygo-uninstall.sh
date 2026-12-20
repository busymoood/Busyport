#!/usr/bin/env bash
# Simulate Docker so even --all --purge cannot touch the host.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME="$tmp" PATH="$tmp:$PATH" LOG="$tmp/actions"
cat > "$tmp/docker" <<'EOF'
#!/usr/bin/env bash
set -eu
repo=ghcr.io/busymoood/docker-ide
case "$1 $2" in
  'container ls')
    case "$*" in
      *ancestor=*) if [[ ${shared:-} ]]; then echo another; fi ;;
      *) if [[ ! ${missing:-} ]]; then
           name=${!#}
           name=${name#*/}
           echo "${name%?}"
         fi ;;
    esac ;;
  'container inspect')
    if [[ $4 == *Running* ]]; then echo "${running:-true}"; exit; fi
    if [[ $4 == *Mounts* ]]; then
      echo "$repo:latest"
      if [[ $5 != devbox-note ]]; then echo "anon /home/dev/.local/state/opencode"; fi
      exit
    fi
    case "$5" in
      devbox) echo "$repo:dev-jfi sha256:dev-jfi" ;;
      devbox-rust) echo "$repo:rust sha256:rust" ;;
      devbox-note) echo "${note_image:-$repo:notes} sha256:notes" ;;
      *) exit 2 ;;
    esac ;;
  'image ls'|'image inspect')
    if [[ ! ${empty:-} ]]; then
      tag=${!#}
      echo "sha256:${changed:-${tag##*:}}"
    fi ;;
  'volume ls')
    echo devbox-local
    echo devbox-rust-registry
    echo devbox-note-local
    echo devbox-note-local-backup
    echo unrelated ;;
  'stop '*|'rm '*|'image rm'|'volume rm')
    echo "$*" >> "$LOG"
    if [[ $1 == volume && ${in_use:-} ]]; then exit 1; fi ;;
  *) echo "Unexpected command: $*" >&2; exit 2 ;;
esac
EOF
chmod +x "$tmp/docker"
busygo() { "${BUSYGO_BIN:?}" "$@" >/dev/null; }
repo=ghcr.io/busymoood/docker-ide
busygo uninstall --all </dev/null
busygo rust uninstall --purge <<< y
if busygo note uninstall --all <<< y 2>"$tmp/error"; then exit 1; fi
grep -q 'requires busygo uninstall' "$tmp/error"
if note_image=unrelated:latest busygo uninstall --all <<< y 2>"$tmp/error"; then exit 1; fi
grep -q 'unexpected image' "$tmp/error"
missing=1 empty=1 busygo uninstall <<< y
[[ ! -e $LOG ]]

busygo uninstall <<< y
diff -u - "$LOG" <<EOF
stop devbox
rm -v devbox
image rm $repo:dev-jfi
EOF
: > "$LOG"
running=false shared=1 busygo note uninstall <<< y
[[ $(cat "$LOG") == 'rm devbox-note' ]]
: > "$LOG"
changed=new busygo rust uninstall <<< y
[[ $(cat "$LOG") == $'stop devbox-rust\nrm -v devbox-rust' ]]
: > "$LOG"
missing=1 busygo rust uninstall --purge <<< PURGE
diff -u - "$LOG" <<EOF
image rm $repo:rust
volume rm devbox-rust-registry
EOF
: > "$LOG"
busygo uninstall --all --purge <<< PURGE
diff -u - "$LOG" <<EOF
stop devbox
rm -v devbox
stop devbox-rust
rm -v devbox-rust
stop devbox-note
rm devbox-note
image rm $repo:dev-jfi
image rm $repo:rust
image rm $repo:notes
volume rm devbox-local
volume rm devbox-rust-registry
volume rm devbox-note-local
EOF
: > "$LOG"
if missing=1 empty=1 in_use=1 busygo note uninstall --purge <<< PURGE 2>"$tmp/error"; then exit 1; fi
grep -q 'could not be removed' "$tmp/error"
[[ $(cat "$LOG") == 'volume rm devbox-note-local' ]]
echo 'BusyGo uninstall tests passed.'
