#!/bin/sh
# Install BusyGo from a published Busyport release.
#
# Usage:
#   curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
#
# Optional environment variables:
#   BUSYGO_VERSION         Release tag to install (default: latest stable release)
#   BUSYGO_INSTALL_DIR     Destination directory (default: ~/.local/bin)
#   BUSYGO_RELEASE_BASE    Override the download base URL (mirrors or tests)
#   BUSYGO_NO_COMPLETION   Set to 1 to skip zsh and bash completion setup
set -eu

REPO="busymoood/Busyport"

fail() {
  printf 'install.sh: %s\n' "$*" >&2
  exit 1
}

warn() {
  printf 'install.sh: warning: %s\n' "$*" >&2
}

add_completion_line() {
  rc_file=$1
  line=$2
  if [ ! -f "$rc_file" ]; then
    : >> "$rc_file" || {
      warn "could not create $rc_file; add this line manually:"
      printf '  %s\n' "$line" >&2
      return 0
    }
  fi
  if grep -Fqx -- "$line" "$rc_file"; then
    return 0
  fi
  if ! printf '\n# BusyGo shell completion\n%s\n' "$line" >> "$rc_file"; then
    warn "could not update $rc_file; add this line manually:"
    printf '  %s\n' "$line" >&2
  fi
  return 0
}

install_completion() {
  shell_name=$1
  destination=$2
  if "$binary" completion "$shell_name" > "$destination.tmp" &&
    chmod 644 "$destination.tmp" &&
    mv -f "$destination.tmp" "$destination"; then
    return 0
  fi
  rm -f "$destination.tmp"
  warn "could not install $shell_name completion at $destination."
  return 1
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

if [ "${BUSYGO_NO_COMPLETION:-}" = "1" ]; then
  :
elif [ -z "${HOME:-}" ]; then
  warn "HOME is unset; skipped zsh and bash completion."
else
  completion_dir="$HOME/.local/share/busygo/completions"
  if mkdir -p "$completion_dir"; then
    zsh_completion="$completion_dir/_busygo"
    bash_completion="$completion_dir/busygo.bash"

    # shellcheck disable=SC2016 # keep $HOME for the shell startup file
    zsh_line='[ -r "$HOME/.local/share/busygo/completions/_busygo" ] && . "$HOME/.local/share/busygo/completions/_busygo"'
    # shellcheck disable=SC2016 # keep $HOME for the shell startup file
    bash_line='[ -r "$HOME/.local/share/busygo/completions/busygo.bash" ] && . "$HOME/.local/share/busygo/completions/busygo.bash"'

    if install_completion zsh "$zsh_completion"; then
      zsh_rc="${ZDOTDIR:-$HOME}/.zshrc"
      add_completion_line "$zsh_rc" "$zsh_line"
    fi
    if install_completion bash "$bash_completion"; then
      add_completion_line "$HOME/.bashrc" "$bash_line"
      if [ -f "$HOME/.bash_profile" ] && ! grep -Fq '.bashrc' "$HOME/.bash_profile"; then
        add_completion_line "$HOME/.bash_profile" "$bash_line"
      fi
    fi
  else
    warn "could not create $completion_dir; skipped shell completion setup."
  fi
fi

case ":${PATH:-}:" in
  *":$install_dir:"*) ;;
  *)
    printf '\n%s is not in your PATH. Add this line to your shell profile:\n' "$install_dir"
    # shellcheck disable=SC2016 # print the literal $PATH expansion
    printf '  export PATH="%s:$PATH"\n' "$install_dir"
    ;;
esac
