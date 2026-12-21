#!/bin/sh
set -eu

# SHA-256 digests from the official openai/codex release assets.
version=0.179.0
case "$(dpkg --print-architecture)" in
    amd64) arch=x86_64; sha=8b465d21c85547983e2b4c789f5c05075b746fcff7cd67455b65481c78c93e74 ;;
    arm64) arch=aarch64; sha=822d7addc8c196cb61a6e34a6f5f95bbd8a60932c348784e70d6535582097a04 ;;
    *) echo "Unsupported Codex architecture" >&2; exit 1 ;;
esac

binary="codex-$arch-unknown-linux-musl"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL --retry 5 --retry-all-errors -o "$tmp/codex.tar.gz" \
    "https://github.com/openai/codex/releases/download/rust-v$version/$binary.tar.gz"
echo "$sha  $tmp/codex.tar.gz" | sha256sum -c -
tar -xzf "$tmp/codex.tar.gz" -C "$tmp" "$binary"
install -m 0755 "$tmp/$binary" /usr/local/bin/codex
