#!/bin/sh
# Install BusyGo from a published Busyport release.
#
# Usage:
#   curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
#
# Optional environment variables:
#   BUSYGO_VERSION       Release tag to install (default: latest stable release)
#   BUSYGO_INSTALL_DIR   Destination directory (default: ~/.local/bin)
#   BUSYGO_RELEASE_BASE  Override the download base URL (mirrors or tests)
set -eu

REPO="busymoood/Busyport"

fail() {
  printf 'install.sh: %s\n' "$*" >&2
  exit 1
}

os=$(uname -s)
arch=$(uname -m)
case "$os-$arch" in
  Darwin-arm64) target=macos-arm64 ;;
  Linux-x86_64) target=linux-amd64 ;;
  Linux-aarch64) target=linux-arm64 ;;
  *)
    printf 'Unsupported platform: %s %s.\n' "$os" "$arch" >&2
    printf 'BusyGo supports macOS Apple Silicon and 64-bit Linux (AMD64 or ARM64).\n' >&2
    exit 1
    ;;
esac

version=${BUSYGO_VERSION:-}
if [ -n "$version" ]; then
  case "$version" in
    *[!A-Za-z0-9._-]*)
      fail "BUSYGO_VERSION must be a release tag such as v2.0.0."
      ;;
  esac
fi

base=${BUSYGO_RELEASE_BASE:-}
if [ -z "$base" ]; then
  if [ -n "$version" ]; then
    base="https://github.com/$REPO/releases/download/$version"
  else
    base="https://github.com/$REPO/releases/latest/download"
  fi
fi
base=${base%/}

if [ -n "${BUSYGO_INSTALL_DIR:-}" ]; then
  install_dir=$BUSYGO_INSTALL_DIR
else
  [ -n "${HOME:-}" ] || fail "HOME is unset; set BUSYGO_INSTALL_DIR."
  install_dir="$HOME/.local/bin"
fi
case "$install_dir" in
  /*) ;;
  *) fail "BUSYGO_INSTALL_DIR must be an absolute path." ;;
esac

for tool in curl tar install; do
  command -v "$tool" >/dev/null 2>&1 || fail "$tool is required."
done

tmp=$(mktemp -d)
staged=
cleanup() {
  rm -rf "$tmp"
  if [ -n "$staged" ]; then
    rm -f "$staged"
  fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

archive="busygo-$target.tar.gz"
curl -fsSL "$base/$archive" -o "$tmp/$archive" \
  || fail "could not download $base/$archive"
curl -fsSL "$base/SHA256SUMS" -o "$tmp/SHA256SUMS" \
  || fail "could not download $base/SHA256SUMS"

awk -v file="$archive" '$2 == file' "$tmp/SHA256SUMS" > "$tmp/expected"
[ -s "$tmp/expected" ] || fail "no checksum found for $archive in SHA256SUMS."

if command -v sha256sum >/dev/null 2>&1; then
  (cd "$tmp" && sha256sum -c expected) >/dev/null \
    || fail "checksum verification failed for $archive."
elif command -v shasum >/dev/null 2>&1; then
  (cd "$tmp" && shasum -a 256 -c expected) >/dev/null \
    || fail "checksum verification failed for $archive."
else
  fail "sha256sum or shasum is required to verify the download."
fi

tar -xzf "$tmp/$archive" -C "$tmp" || fail "could not extract $archive."
[ -f "$tmp/busygo" ] || fail "the archive did not contain busygo."

mkdir -p "$install_dir" || fail "could not create $install_dir."
staged="$install_dir/.busygo.$$"
install -m 755 "$tmp/busygo" "$staged" || fail "could not install into $install_dir."
installed=$("$staged" --version) || fail "the downloaded binary cannot run on this system."
mv -f "$staged" "$install_dir/busygo" || fail "could not install into $install_dir."
staged=

binary="$install_dir/busygo"
printf 'Installed %s at %s\n' "$installed" "$binary"

case ":${PATH:-}:" in
  *":$install_dir:"*) ;;
  *)
    printf '\n%s is not in your PATH. Add this line to your shell profile:\n' "$install_dir"
    # shellcheck disable=SC2016 # print the literal $PATH expansion
    printf '  export PATH="%s:$PATH"\n' "$install_dir"
    ;;
esac
