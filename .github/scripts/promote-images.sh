#!/usr/bin/env bash
set -euo pipefail

case "$MODE:$GITHUB_REF" in
  preview:refs/heads/dev/jfi) [[ "${GITHUB_EVENT_NAME:-}" == workflow_dispatch ]] ;;
  refresh:refs/heads/main) ;;
  release:refs/tags/v*) [[ "$GITHUB_REF_NAME" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] ;;
  *) exit 1 ;;
esac

sources() {
  local profile=$1 manifests digest
  refs=()
  for manifests in "$AMD64" "$ARM64"; do
    digest=$(jq -er --arg profile "$profile" '.[$profile]' <<< "$manifests")
    [[ "$digest" =~ ^sha256:[0-9a-f]{64}$ ]]
    refs+=("$IMAGE@$digest")
  done
}

# Preflight every index, including on manual runs without publication.
for profile in ide notes rust; do
  sources "$profile"
  docker buildx imagetools create --dry-run "${refs[@]}" |
    jq -e '[.manifests[].platform | select(.os == "linux") | .architecture]
           | sort == ["amd64", "arm64"]'
done

echo "### $MODE — $GITHUB_SHA (publish: $PUBLISH)" >> "$GITHUB_STEP_SUMMARY"
for profile in ide notes rust; do
  sources "$profile"
  if [[ "$MODE" == preview ]]; then
    tags=("preview-$profile")
  elif [[ "$profile" == ide ]]; then
    tags=(latest main)
    prefix=
  else
    tags=("$profile" "$profile-main")
    prefix="$profile-"
  fi
  if [[ "$MODE" == release ]]; then
    tags+=("$prefix$GITHUB_REF_NAME" "${prefix}sha-${GITHUB_SHA:0:7}")
    if [[ "$profile" == ide ]]; then
      version=${GITHUB_REF_NAME#v}
      tags+=("$version" "${version%.*}" "${version%%.*}")
    fi
  fi
  echo "- $profile: ${tags[*]}" >> "$GITHUB_STEP_SUMMARY"
  if [[ "$PUBLISH" == true ]]; then
    args=()
    for tag in "${tags[@]}"; do
      args+=(-t "$IMAGE:$tag")
    done
    docker buildx imagetools create "${args[@]}" \
      --metadata-file "$RUNNER_TEMP/$profile.json" "${refs[@]}"
    jq -er '."containerimage.descriptor".digest' "$RUNNER_TEMP/$profile.json" >> "$GITHUB_STEP_SUMMARY"
  fi
done
