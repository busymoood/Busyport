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
      ide_digest=$(jq -er .ide <<< "$digests")
      args+=(--set "rust.contexts.ide=docker-image://$IMAGE@$ide_digest")
      ;;
  esac
  docker buildx bake -f docker/docker-bake.hcl --pull --no-cache \
    --set "*.platform=linux/$arch" "${args[@]}" \
    --set "$profile.labels.org.opencontainers.image.source=$GITHUB_SERVER_URL/$GITHUB_REPOSITORY" \
    --set "$profile.labels.org.opencontainers.image.revision=$GITHUB_SHA" \
    --set "$profile.labels.org.opencontainers.image.version=$GITHUB_REF_NAME" \
    --set "$profile.labels.org.opencontainers.image.created=$(date -u +%FT%TZ)" \
    --set "$profile.tags=" \
    --set "$profile.output=type=image,name=$IMAGE,push-by-digest=true,name-canonical=true,push=true" \
    --metadata-file "$RUNNER_TEMP/$profile.json" "$profile"
  digest=$(jq -er --arg profile "$profile" '.[$profile]["containerimage.digest"]' "$RUNNER_TEMP/$profile.json")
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
