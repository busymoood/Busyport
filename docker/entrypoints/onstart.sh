#!/usr/bin/env bash
# onstart.sh — devbox environment bootstrap.
#
# Idempotent: runs at every container start.
#   1. State volume (~/.local): permissions + tool state outside the image
#   2. SSH station: make sure github.com is known
#   3. Check the forwarded SSH agent (wait for a relay started in parallel)
#   4. Docker CLI: align the host socket's GID so `dev` can reach it
#   5. Git: persistent global config, optional identity, and nvim as editor
#   6. Zsh as the default shell
#   7. Start the session (zsh) when an interactive shell is requested
#
# NB: configs (zsh, tmux, NeoVim/LazyVim, lazygit) are baked into the image
# (/opt/devbox-config + symlinks in $HOME). No network clone at startup, even
# without an SSH agent. The SSH relay is still useful for git on the workspace.
#
# Usage:
#   onstart              → bootstrap + zsh (image entrypoint)
#   onstart --no-shell   → bootstrap only (e.g. postStartCommand)
#
# Variables:
#   DEVBOX_SSH_RELAY          1 = recreate the agent socket from a TCP relay
#                             (Docker Desktop, where a non-Docker Unix socket
#                             cannot be mounted). Leave empty for direct mount.
#   DEVBOX_SSH_RELAY_TARGET   relay target (host.docker.internal:4242)
#   GIT_USER_NAME / GIT_USER_EMAIL  optional global Git identity
set -euo pipefail

NO_SHELL=0
[[ "${1:-}" == "--no-shell" ]] && NO_SHELL=1

log()  { printf '\033[1;34m[devbox]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[devbox][warning]\033[0m %s\n' "$*" >&2; }

# ----------------------------------------------------------------------------
# 1. State volume: ~/.local is a named volume created by Docker as root:root
#    (the path does not exist in the image), so `dev` cannot write to it and
#    LazyVim/Mason/opencode fail. Only chown when needed: no pointless recursive
#    walk of an already-correct volume (LazyVim plugins, Mason tools…).
# ----------------------------------------------------------------------------
LOCAL_DIR="${HOME}/.local"
mkdir -p "$LOCAL_DIR"
if [[ ! -w "$LOCAL_DIR" ]]; then
  log "Volume ${LOCAL_DIR} is not writable — fixing permissions…"
  sudo chown -R "$(id -u):$(id -g)" "$LOCAL_DIR" 2>/dev/null \
    || warn "Could not make ${LOCAL_DIR} writable — nvim plugins unavailable."
fi

# Docker can create this parent as root when mounting the nested OpenCode
# volume, even if ~/.local itself is writable. Repair only the parent.
STATE_DIR="${LOCAL_DIR}/state"
if ! mkdir -p "$STATE_DIR"; then
  warn "Could not create ${STATE_DIR} — Neovim state unavailable."
elif [[ ! -w "$STATE_DIR" || ! -x "$STATE_DIR" ]]; then
  log "State directory ${STATE_DIR} is not writable — fixing permissions…"
  sudo chown "$(id -u):$(id -g)" "$STATE_DIR" 2>/dev/null \
    || warn "Could not make ${STATE_DIR} writable — Neovim state unavailable."
fi

# Same issue for the Docker credentials volume (~/.docker), also created
# root:root by Docker when it does not exist in the image.
DOCKER_CONFIG_DIR="${HOME}/.docker"
[[ -e "$DOCKER_CONFIG_DIR" ]] || mkdir -p "$DOCKER_CONFIG_DIR"
if [[ -d "$DOCKER_CONFIG_DIR" && ! -w "$DOCKER_CONFIG_DIR" ]]; then
  log "Volume ${DOCKER_CONFIG_DIR} is not writable — fixing permissions…"
  sudo chown -R "$(id -u):$(id -g)" "$DOCKER_CONFIG_DIR" 2>/dev/null \
    || warn "Could not make ${DOCKER_CONFIG_DIR} writable — docker login will fail."
fi

# Some tools write to $HOME, outside the volume (and thus lost on container
# recreation): redirect them into the state volume.
#   supermaven-nvim/sm-agent → binary + API key in ~/.supermaven/config.json
SUPERMAVEN_DIR="${LOCAL_DIR}/share/supermaven"
if [[ ! -L "${HOME}/.supermaven" ]]; then
  if [[ -e "${HOME}/.supermaven" ]]; then
    warn "${HOME}/.supermaven exists and is not a symlink — left as is (Supermaven key not persisted)."
  else
    mkdir -p "$SUPERMAVEN_DIR"
    ln -s "$SUPERMAVEN_DIR" "${HOME}/.supermaven"
    log "Supermaven state persisted in the volume (${SUPERMAVEN_DIR})"
  fi
fi

# ----------------------------------------------------------------------------
# 2. SSH station: make sure github.com is known (git on the workspace)
# ----------------------------------------------------------------------------
mkdir -p "${HOME}/.ssh"
if [[ ! -f "${HOME}/.ssh/known_hosts" ]] || ! ssh-keygen -F github.com -f "${HOME}/.ssh/known_hosts" >/dev/null 2>&1; then
  ssh-keyscan -t ssh-ed25519 github.com >> "${HOME}/.ssh/known_hosts" 2>/dev/null || true
fi

# ----------------------------------------------------------------------------
# 3. SSH agent: detection
# ----------------------------------------------------------------------------
AGENT_SOCK="${SSH_AUTH_SOCK:-/ssh-agent}"

# Docker Desktop (macOS, Windows/WSL2) cannot mount a non-Docker Unix socket:
# `DEVBOX_SSH_RELAY=1` asks to recreate the local socket from the host TCP
# relay. The helper also arms a retry if the agent is locked at startup
# (Bitwarden).
if [[ "${DEVBOX_SSH_RELAY:-0}" == "1" ]] && command -v devbox-agent-relay >/dev/null 2>&1; then
  devbox-agent-relay start || warn "SSH agent relay unavailable — diagnose with: devbox-agent-relay doctor"
fi

# The socket may be created asynchronously (socat relay started by a parallel
# postStartCommand): allow up to 5 s for it to appear.
for _ in $(seq 1 25); do
  [[ -S "$AGENT_SOCK" ]] && break
  sleep 0.2
done

if [[ -S "$AGENT_SOCK" ]]; then
  if ssh-add -l >/dev/null 2>&1; then
    log "SSH agent OK ($(ssh-add -l 2>/dev/null | wc -l | tr -d ' ') key(s) available)"
  else
    warn "Agent socket present but empty — Bitwarden locked?"
  fi
else
  warn "No forwarded SSH agent — git on GitHub will need HTTPS + PAT."
fi

# ----------------------------------------------------------------------------
# 4. Docker CLI (Docker-outside-of-Docker): the socket is bind-mounted from the
#    host and belongs to the host's `docker` group, whose GID rarely matches the
#    container's. Mirror that GID into /etc/group and add `dev` so no sudo is
#    needed inside the devbox. Tolerant: the socket is optional, bootstrap must
#    never fail when it is absent.
# ----------------------------------------------------------------------------
DOCKER_SOCKET="/var/run/docker.sock"
if [[ "${DOCKER_HOST:-}" == unix://* ]]; then
  DOCKER_SOCKET="${DOCKER_HOST#unix://}"
fi

if command -v docker >/dev/null 2>&1; then
  if [[ -S "$DOCKER_SOCKET" ]]; then
    SOCK_GID="$(stat -c '%g' "$DOCKER_SOCKET" 2>/dev/null || true)"
    if [[ -n "$SOCK_GID" ]]; then
      DOCKER_GROUP="$(getent group "$SOCK_GID" | cut -d: -f1 || true)"
      if [[ -z "$DOCKER_GROUP" ]]; then
        DOCKER_GROUP="docker-host"
        sudo groupadd -g "$SOCK_GID" "$DOCKER_GROUP" 2>/dev/null \
          || warn "Could not create a group for Docker socket GID ${SOCK_GID}."
      fi
      if ! id -nG "$(id -un)" | tr ' ' '\n' | grep -qx "$DOCKER_GROUP" 2>/dev/null; then
        sudo usermod -aG "$DOCKER_GROUP" "$(id -un)" 2>/dev/null \
          || warn "Could not add $(id -un) to ${DOCKER_GROUP} — docker commands may fail."
      fi
      if docker info >/dev/null 2>&1; then
        log "Docker CLI OK (host daemon via ${DOCKER_SOCKET})"
      else
        warn "Docker socket present but daemon unreachable via ${DOCKER_SOCKET}."
      fi
    fi
  else
    warn "Docker socket ${DOCKER_SOCKET} not mounted — add -v /var/run/docker.sock:/var/run/docker.sock."
  fi
fi

# ----------------------------------------------------------------------------
# 5. Git: seed the persistent config once, then apply any supplied identity.
# Lazygit's C/R commands use core.editor; its file editing uses os.editPreset.
# Keep booting if the config is read-only (for example, a single-file mount).
# ----------------------------------------------------------------------------
shared_git="${HOME}/.config/busyport/gitconfig"
if [[ "${GIT_CONFIG_GLOBAL:-}" == "${LOCAL_DIR}/gitconfig" && ! -e "$GIT_CONFIG_GLOBAL" ]]; then
  LEGACY_GIT_CONFIG="${HOME}/.gitconfig"
  if [[ ! -f "$LEGACY_GIT_CONFIG" ]]; then
    LEGACY_GIT_CONFIG="${XDG_CONFIG_HOME:-${HOME}/.config}/git/config"
  fi
  if [[ -f "$LEGACY_GIT_CONFIG" && ! "$LEGACY_GIT_CONFIG" -ef "$shared_git" ]]; then
    (umask 077; cp -n -- "$LEGACY_GIT_CONFIG" "$GIT_CONFIG_GLOBAL") \
      || warn "Could not seed the persistent Git configuration."
  fi
fi

set_global_git_config() {
  local key="$1" value="$2"
  if [[ -n "$value" && "$(git config --global --get "$key" 2>/dev/null || true)" != "$value" ]]; then
    git config --global --replace-all -- "$key" "$value" 2>/dev/null \
      || warn "Could not write Git setting ${key} (read-only Git config?)."
  fi
}

set_global_git_config core.editor nvim
set_global_git_config user.name "${GIT_USER_NAME:-}"
set_global_git_config user.email "${GIT_USER_EMAIL:-}"

# Git skips absent include files. Keep the include when another Dev Container
# uses the same state volume without mounting the host Git directory.
if [[ "${GIT_CONFIG_GLOBAL:-}" == "${LOCAL_DIR}/gitconfig" && -d "${shared_git%/*}" ]]; then
  shared_include=\~/.config/busyport/gitconfig
  # Git inserts --add into an existing [include] section, which may precede
  # [user]. Keep this dedicated section last even when .ai.env arrives later.
  # Ignore unrelated settings added after our include.
  last_setting="$(git config --global --get-regexp '^(user\.|include\.path$|commit\.gpgsign$|tag\.gpgsign$|gpg\.format$)' 2>/dev/null | tail -n 1 || true)"
  if [[ "$last_setting" != "include.path $shared_include" ]] &&
     git config --global --fixed-value --get-all include.path "$shared_include" >/dev/null 2>&1; then
    git config --global --fixed-value --unset-all include.path "$shared_include" || warn "Could not remove shared Git include."
  fi
  if ! git config --global --fixed-value --get-all include.path "$shared_include" >/dev/null 2>&1; then
    printf '\n[include]\n    path = %s\n' "$shared_include" >> "$GIT_CONFIG_GLOBAL" || warn "Could not include shared Git identity."
  fi
  if [[ ! -x "${shared_git%/*}" || ( -e "$shared_git" && ! -r "$shared_git" ) ]]; then
    warn "Shared Git identity is unreadable: $shared_git"
  fi
fi

if [[ "$(git config --global --includes --get gpg.format 2>/dev/null || true)" == ssh &&
      "$(git config --global --includes --bool --get commit.gpgsign 2>/dev/null || true)" == true ]]; then
  signing_key="$(git config --global --includes --path --get user.signingkey 2>/dev/null || true)"
  if [[ "$signing_key" == "${shared_git%/*}/signing_key.pub" ]]; then
    fingerprint="$(ssh-keygen -lf "$signing_key" 2>/dev/null | awk 'NR == 1 {print $2}' || true)"
    if [[ -z "$fingerprint" ]] || ! ssh-add -l 2>/dev/null | awk '{print $2}' | grep -Fxq "$fingerprint"; then
      warn "SSH signing key unavailable. Check ssh-add -l before committing."
    fi
  fi
fi

# Expose the shared Busyport identity at the conventional ~/.gitconfig path for
# tools that ignore GIT_CONFIG_GLOBAL. Git keeps using the writable global
# config ($GIT_CONFIG_GLOBAL), which includes the read-only shared file.
gitconfig_link="${HOME}/.gitconfig"
if [[ -L "$gitconfig_link" && "$(readlink "$gitconfig_link")" == "$shared_git" ]]; then
  if [[ ! -e "$shared_git" ]]; then
    rm -f -- "$gitconfig_link" || warn "Could not remove stale ~/.gitconfig link."
  fi
elif [[ ! -e "$gitconfig_link" && ! -L "$gitconfig_link" && -r "$shared_git" ]]; then
  ln -s -- "$shared_git" "$gitconfig_link" \
    || warn "Could not link ~/.gitconfig to the shared Git identity."
elif [[ -e "$gitconfig_link" || -L "$gitconfig_link" ]]; then
  warn "${gitconfig_link} exists and is not the shared Git link — left as is."
fi

# ----------------------------------------------------------------------------
# 6. Zsh as the default shell
# ----------------------------------------------------------------------------
if command -v zsh >/dev/null 2>&1; then
  if [[ "$SHELL" != "$(which zsh)" ]]; then
    sudo chsh -s "$(which zsh)" "$(whoami)" 2>/dev/null || true
  fi
fi

# ----------------------------------------------------------------------------
# 7. Session
# ----------------------------------------------------------------------------
log "Environment ready (baked configs): zsh · tmux · nvim (LazyVim) · lazygit (nvim editor) · opencode · rg/fd/fzf · docker cli"

if [[ "$NO_SHELL" -eq 1 ]]; then
  exit 0
fi

if [[ $# -gt 0 ]]; then
  exec "$@"
elif [[ -t 0 ]]; then
  exec zsh -l
else
  # No TTY (e.g. docker run without -it): enter via docker exec on demand.
  log "Tip: enter the container with: docker exec -it <container> zsh"
  while :; do sleep 3600; done
fi
