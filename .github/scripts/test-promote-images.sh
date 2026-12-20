#!/usr/bin/env bash
# Simulate Buildx; this test must never access the daemon or registry.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export RUNNER_TEMP=$tmp GITHUB_STEP_SUMMARY=$tmp/summary IMAGE=example.invalid/test
export GITHUB_SHA=abcdef1234567890 GITHUB_EVENT_NAME=workflow_dispatch
export AMD64 ARM64
AMD64=$(jq -cn '{ide:"a",notes:"b",rust:"c"} | map_values("sha256:" + (. * 64))')
ARM64=$(jq -cn '{ide:"d",notes:"e",rust:"f"} | map_values("sha256:" + (. * 64))')

docker() {
  local expected
  [[ "$1 $2 $3" == "buildx imagetools create" ]] || return 1
  shift 3
  if [[ $1 == --dry-run ]]; then
    [[ $# == 3 ]] || return 1
    printf '%s %s\n' "$2" "$3" >> "$RUNNER_TEMP/sources"
    echo '{"manifests":[{"platform":{"os":"linux","architecture":"amd64"}},{"platform":{"os":"linux","architecture":"arm64"}}]}'
    return
  fi
  while [[ $1 == -t ]]; do
    echo "${2#"$IMAGE:"}" >> "$RUNNER_TEMP/tags"
    shift 2
  done
  [[ $1 == --metadata-file && $# == 4 ]] || return 1
  expected=${2##*/}
  expected=${expected%.json}
  [[ $3 == "$IMAGE@$(jq -er --arg key "$expected" '.[$key]' <<< "$AMD64")" &&
     $4 == "$IMAGE@$(jq -er --arg key "$expected" '.[$key]' <<< "$ARM64")" ]] || return 1
  echo '{"containerimage.descriptor":{"digest":"test"}}' > "$2"
}
export -f docker

run() {
  : > "$tmp/tags"
  : > "$tmp/sources"
  MODE=$1 GITHUB_REF=$2 GITHUB_REF_NAME=${2##*/} PUBLISH=$3 \
    bash .github/scripts/promote-images.sh
}

if GITHUB_EVENT_NAME=push run preview refs/heads/dev/jfi true; then exit 1; fi
test ! -s "$tmp/tags"
run preview refs/heads/dev/jfi false
test ! -s "$tmp/tags"
for key in ide notes rust; do
  echo "$IMAGE@$(jq -r ".$key" <<< "$AMD64") $IMAGE@$(jq -r ".$key" <<< "$ARM64")"
done | diff -u - "$tmp/sources"
run preview refs/heads/dev/jfi true
diff -u <(printf '%s\n' preview-ide preview-notes preview-rust) "$tmp/tags"
run refresh refs/heads/main false
test ! -s "$tmp/tags"
run refresh refs/heads/main true
diff -u <(printf '%s\n' latest main notes notes-main rust rust-main) "$tmp/tags"
run release refs/tags/v2.1.3 true
diff -u <(printf '%s\n' latest main v2.1.3 sha-abcdef1 2.1.3 2.1 2 \
  notes notes-main notes-v2.1.3 notes-sha-abcdef1 \
  rust rust-main rust-v2.1.3 rust-sha-abcdef1) "$tmp/tags"
if run preview refs/heads/main true; then exit 1; fi
if run preview refs/heads/feature true; then exit 1; fi
if run preview refs/tags/v2.1.3 true; then exit 1; fi
if run refresh refs/heads/dev/jfi true; then exit 1; fi
if run release refs/heads/dev/jfi true; then exit 1; fi
if run refresh refs/heads/feature true; then exit 1; fi
if run release refs/heads/main true; then exit 1; fi
if run unknown refs/heads/main true; then exit 1; fi
ARM64=$(jq -c 'del(.rust)' <<< "$ARM64")
if run preview refs/heads/dev/jfi true; then exit 1; fi
test ! -s "$tmp/tags"
if run refresh refs/heads/main true; then exit 1; fi
test ! -s "$tmp/tags"
