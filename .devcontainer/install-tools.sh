#!/usr/bin/env bash
# Install upstream release binaries outside the user's persistent Cargo volumes.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

install_tool() {
  local name=$1 url=$2 arch digest
  case "$(uname -m)" in
    x86_64) arch=x86_64; digest=$3 ;;
    aarch64) arch=aarch64; digest=$4 ;;
    *) echo "Unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
  curl -fsSL --retry 4 "https://github.com/${url/ARCH/$arch}" -o "$tmp/archive"
  echo "$digest  $tmp/archive" | sha256sum -c -
  tar -xzf "$tmp/archive" -C "$tmp" --no-same-owner
  install -m 0755 "$(find "$tmp" -type f -name "$name")" /usr/local/bin/
}

# Arguments: executable, release path, amd64 SHA-256, arm64 SHA-256.
install_tool cargo-nextest \
  nextest-rs/nextest/releases/download/cargo-nextest-0.9.154/cargo-nextest-0.9.154-ARCH-unknown-linux-gnu.tar.gz \
  4168dffaa1d41dd9490c7027e4f59fe654d0a139cebcc96bf418d42c7c4b0e31 \
  991bd6d0abb41769429936b95e3ae3f925e61a6098cc205d73aca3b1bffabe80
install_tool cargo-audit \
  RustSec/rustsec/releases/download/cargo-audit/v0.23.0/cargo-audit-ARCH-unknown-linux-gnu-v0.23.0.tgz \
  b77993532b253fcbf550996d7716465ec3d734d4e74e7f87bfb65a19add0fb59 \
  00eff3158429b9629abe8748e971f29f99ee53d4cff54a25072cbb15167bdda8
install_tool cargo-deny \
  EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-ARCH-unknown-linux-musl.tar.gz \
  f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c \
  7058ed596d0c395c793f8b9da2a5f9c1701bcf80988bead0e3774b30fc15b68d
install_tool cargo-llvm-cov \
  taiki-e/cargo-llvm-cov/releases/download/v0.9.4/cargo-llvm-cov-ARCH-unknown-linux-gnu.tar.gz \
  d01fe75620737e7319bedcee93cd3a44d312ed0c0702cff6d4ea3e1a1f98b482 \
  ec696360f94e7fca7ab941f4ac234edb5e6172c3132eff7fd6458b240f8d22b9
