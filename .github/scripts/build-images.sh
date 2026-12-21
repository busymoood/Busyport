#!/usr/bin/env bash
# Only for disposable native runners. Push candidates without changing any tags.
set -euo pipefail
arch=${1:?}
digests='{}'
for profile in ide notes rust; do
  args=()
  case "$profile" in
    ide) tag=latest ;;
    notes) tag=notes ;;
    rust)
      tag=rust
      args+=(--build-arg "RUST_BASE=$IMAGE@$(jq -er .ide <<< "$digests")")
      ;;
  esac
  docker buildx build --platform "linux/$arch" --pull --no-cache \
    --file docker/Dockerfile --target "$profile" "${args[@]}" \
    --label "org.opencontainers.image.source=$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" \
    --label "org.opencontainers.image.revision=$GITHUB_SHA" \
    --label "org.opencontainers.image.version=$GITHUB_REF_NAME" \
    --label "org.opencontainers.image.created=$(date -u +%FT%TZ)" \
    --output "type=image,name=$IMAGE,push-by-digest=true,name-canonical=true,push=true" \
    --metadata-file "$RUNNER_TEMP/$profile.json" .
  digest=$(jq -er '."containerimage.digest"' "$RUNNER_TEMP/$profile.json")
  digests=$(jq -c --arg profile "$profile" --arg digest "$digest" \
    '.[$profile] = $digest' <<< "$digests")
  docker pull "$IMAGE@$digest"
  docker tag "$IMAGE@$digest" "$IMAGE:$tag"
  test "$(docker inspect --format '{{.Architecture}}' "$IMAGE:$tag")" = "$arch"
done
echo "$arch=$digests" >> "$GITHUB_OUTPUT"

{
  echo "### $arch candidates"
  echo '```'
  jq -r 'to_entries[] | "\(.key): \(.value)"' <<< "$digests"
  docker run --rm --network none --entrypoint sh "$IMAGE:rust" -ec '
    docker --version
    nvim --version | head -1
    lazygit --version
    rustc --version
    codex --version
    opencode --version || echo "OpenCode version unavailable"
  '
  echo '```'
} >> "$GITHUB_STEP_SUMMARY"
