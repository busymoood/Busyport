# devbox — Portable development environment (terminal-first)
# Multi-arch: linux/amd64 + linux/arm64
FROM mcr.microsoft.com/devcontainers/base:ubuntu-24.04 AS devbox-base

ENV DEBIAN_FRONTEND=noninteractive

# Keep Git's global configuration in the devbox-home volume.
ENV GIT_CONFIG_GLOBAL=/home/dev/.local/gitconfig

# Docker CLI (Docker-outside-of-Docker): no daemon in the container, the CLI
# talks to the host daemon through the bind-mounted /var/run/docker.sock.
ENV DOCKER_HOST=unix:///var/run/docker.sock

# Marker used by the baked zshrc to distinguish the image from the macOS host.
ENV DEVBOX_CONTAINER=1

USER root

# --- "dev" user --------------------------------------------------------------
# The base image ships a default non-root account (UID 1000, home
# /home/<account>). Rename it to `dev` (environment name, independent of any
# editor): home /home/dev, dev group, renamed sudoers entry. `remoteUser` is set
# by the devcontainer metadata label at the end of this file.
RUN set -eux; \
    old_user="$(getent passwd 1000 | cut -d: -f1)"; \
    test -n "$old_user"; \
    old_group="$(id -gn "$old_user")"; \
    usermod -l dev -d /home/dev -m "$old_user"; \
    groupmod -n dev "$old_group"; \
    if [ -f "/etc/sudoers.d/${old_user}" ]; then \
      mv "/etc/sudoers.d/${old_user}" /etc/sudoers.d/dev; \
      sed -i "s/^${old_user}/dev/" /etc/sudoers.d/dev; \
    fi; \
    chown -R dev:dev /home/dev

# --- Base system tools -------------------------------------------------------
# clangd + clang-format are used by both editors. For NeoVim:
#   - neovim/lua/plugins/clangd.lua uses /usr/bin/clangd (mason = false,
#     because Mason cannot install clangd on aarch64);
#   - neovim/lua/plugins/conform.lua formats C/C++ with clang-format.
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    git \
    zsh \
    tmux \
    ripgrep \
    fd-find \
    fzf \
    build-essential \
    clangd \
    clang-format \
    unzip \
    openssh-client \
    socat \
    iproute2 \
    ca-certificates \
    jq \
  && rm -rf /var/lib/apt/lists/* \
  && ln -sf /usr/bin/fdfind /usr/local/bin/fd \
  && clangd --version | head -1 \
  && clang-format --version

# --- Docker CLI (Docker-outside-of-Docker) -----------------------------------
# CLI + compose/buildx plugins only: no dockerd runs in the container. The CLI
# reaches the host daemon through the bind-mounted /var/run/docker.sock.
# Official Docker apt repo, multi-arch via dpkg --print-architecture.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    install -m 0755 -d /etc/apt/keyrings; \
    curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
      https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc; \
    chmod a+r /etc/apt/keyrings/docker.asc; \
    . /etc/os-release; \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu ${VERSION_CODENAME} stable" \
      > /etc/apt/sources.list.d/docker.list; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
      docker-ce-cli docker-compose-plugin docker-buildx-plugin; \
    rm -rf /var/lib/apt/lists/*; \
    docker --version; \
    docker compose version; \
    docker buildx version

# --- Oh My Zsh plugins -------------------------------------------------------
# The base image already ships Oh My Zsh in ~/.oh-my-zsh; the baked zshrc
# enables these two plugins, which are absent from the base image.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    OMZ=/home/dev/.oh-my-zsh; \
    test -f "$OMZ/oh-my-zsh.sh"; \
    for plugin in zsh-autosuggestions zsh-syntax-highlighting; do \
      dest="$OMZ/custom/plugins/${plugin}"; \
      rm -rf "$dest"; \
      for i in 1 2 3; do \
        git clone --depth=1 "https://github.com/zsh-users/${plugin}.git" "$dest" && break; \
        rm -rf "$dest"; sleep 5; \
      done; \
      test -d "$dest"; \
    done; \
    chown -R dev:dev "$OMZ/custom"

# --- TPM (tmux plugins: tpm + tmux-resurrect) --------------------------------
# The baked tmux.conf ends with `run '~/.tmux/plugins/tpm/tpm'`.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    TPM=/home/dev/.tmux/plugins/tpm; \
    RESURRECT=/home/dev/.tmux/plugins/tmux-resurrect; \
    for i in 1 2 3; do \
      git clone --depth=1 https://github.com/tmux-plugins/tpm.git "$TPM" && break; \
      rm -rf "$TPM"; sleep 5; \
    done; \
    test -f "$TPM/tpm"; \
    for i in 1 2 3; do \
      git clone --depth=1 https://github.com/tmux-plugins/tmux-resurrect.git "$RESURRECT" && break; \
      rm -rf "$RESURRECT"; sleep 5; \
    done; \
    test -f "$RESURRECT/resurrect.tmux"; \
    chown -R dev:dev /home/dev/.tmux

# --- User configs baked into the image --------------------------------------
# The content is versioned in this repository: no network clone at container
# startup. /opt/devbox-config stays in the image
# layer and is not overwritten by the ~/.local volume; the symlinks live in
# $HOME.
COPY zshrc/zshrc        /opt/devbox-config/zshrc
COPY zshrc/tmux.conf    /opt/devbox-config/tmux.conf

# Configs are baked as-is: host-vs-image differences are guarded in zshrc by
# $DEVBOX_CONTAINER, so no build-time patching of the source is needed.
RUN set -eux; \
    ln -sf /opt/devbox-config/zshrc     /home/dev/.zshrc; \
    ln -sf /opt/devbox-config/tmux.conf /home/dev/.tmux.conf; \
    install -d -o dev -g dev /home/dev/.config /home/dev/.config/lazygit; \
    ln -sf /opt/devbox-config/lazygit/config.yml /home/dev/.config/lazygit/config.yml; \
    chown -R dev:dev /opt/devbox-config

# --- LazyGit (latest stable, official multi-arch binary) --------------------
# Download via the GitHub API to avoid release redirect failures.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    LG_META="$(curl -fsSL --retry 10 --retry-delay 5 --retry-all-errors \
      https://api.github.com/repos/jesseduffield/lazygit/releases/latest)"; \
    LG_VERSION="$(printf '%s' "${LG_META}" | jq -r '.tag_name | sub("^v";"")')"; \
    case "$(dpkg --print-architecture)" in \
      amd64)  LG_ARCH="x86_64" ;; \
      arm64)  LG_ARCH="arm64"  ;; \
    esac; \
    lg_asset="lazygit_${LG_VERSION}_linux_${LG_ARCH}.tar.gz"; \
    LG_URL="$(printf '%s' "${LG_META}" \
      | jq -r --arg n "${lg_asset}" '.assets[] | select(.name == $n) | .url')"; \
    test -n "${LG_URL}"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      -H 'Accept: application/octet-stream' -o /tmp/lazygit.tar.gz "${LG_URL}"; \
    tar -C /tmp -xzf /tmp/lazygit.tar.gz lazygit; \
    install /tmp/lazygit /usr/local/bin/lazygit; \
    rm /tmp/lazygit /tmp/lazygit.tar.gz

# --- AIChat (official multi-arch binary) --------------------------------------
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    case "$(dpkg --print-architecture)" in \
      amd64) AICHAT_ARCH=x86_64; AICHAT_SHA256=6b0cc08c5ceb551dc52bfac2221752f82215be5908c70605d655e9b91ab1557c ;; \
      arm64) AICHAT_ARCH=aarch64; AICHAT_SHA256=eb1cd0948569404c5d9d01c10b32b902e11f8231073315456454dec246bdf26e ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    AICHAT_ASSET="aichat-v0.30.0-${AICHAT_ARCH}-unknown-linux-musl.tar.gz"; \
    AICHAT_URL="$(curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
      https://api.github.com/repos/sigoden/aichat/releases/tags/v0.30.0 \
      | jq -er --arg n "$AICHAT_ASSET" '.assets[] | select(.name == $n) | .url')"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      -H 'Accept: application/octet-stream' -o /tmp/aichat.tar.gz "$AICHAT_URL"; \
    printf '%s  %s\n' "$AICHAT_SHA256" /tmp/aichat.tar.gz | sha256sum -c -; \
    tar -C /tmp -xzf /tmp/aichat.tar.gz aichat; \
    install /tmp/aichat /usr/local/bin/aichat; \
    rm /tmp/aichat /tmp/aichat.tar.gz; \
    aichat --version

# --- Bootstrap + SSH agent relay --------------------------------------------
COPY onstart.sh /tmp/onstart.sh
RUN install -m 0755 /tmp/onstart.sh /usr/local/bin/onstart && rm /tmp/onstart.sh

# SSH agent relay: direct mount (native Docker) or TCP relay (Docker Desktop,
# where a non-Docker Unix socket cannot be mounted).
COPY devbox-agent-relay /tmp/devbox-agent-relay
RUN install -m 0755 /tmp/devbox-agent-relay /usr/local/bin/devbox-agent-relay \
  && rm /tmp/devbox-agent-relay

# Copy only the versioned AIChat files; credentials are supplied at runtime.
COPY aichat/config.yaml /opt/devbox-config/aichat/config.yaml
COPY aichat/roles/gitcommit.md /opt/devbox-config/aichat/roles/gitcommit.md
COPY aichat/roles/changelog.md /opt/devbox-config/aichat/roles/changelog.md
RUN install -d -o dev -g dev /home/dev/.config/aichat/roles \
    && ln -s /opt/devbox-config/aichat/config.yaml /home/dev/.config/aichat/config.yaml \
    && ln -s /opt/devbox-config/aichat/roles/gitcommit.md /home/dev/.config/aichat/roles/gitcommit.md \
    && ln -s /opt/devbox-config/aichat/roles/changelog.md /home/dev/.config/aichat/roles/changelog.md

# --- OpenCode V2 (official installer from opencode.ai) ----------------------
USER dev
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      https://opencode.ai/v2/install | bash; \
    test -x "$HOME/.opencode/bin/opencode"; \
    sudo ln -sf "$HOME/.opencode/bin/opencode" /usr/local/bin/opencode

# --- Default session ---------------------------------------------------------
# Writable WORKDIR: some plugins (supermaven-nvim) download via a RELATIVE
# temporary file — with WORKDIR=/ (base image default), curl fails with a
# "write error" (exit 23) and the binary is never fetched.
WORKDIR /home/dev

# The bootstrap (onstart) runs automatically before the shell:
#   docker run -it ghcr.io/busymoood/docker-ide:latest
# Without a TTY (e.g. postStartCommand), use: onstart --no-shell
ENTRYPOINT ["/usr/local/bin/onstart"]
CMD ["zsh", "-l"]

# --- Self-describing image (Dev Containers) ----------------------------------
# The image carries its whole devcontainer configuration in the
# `devcontainer.metadata` label: the devcontainer CLI, VS Code and JetBrains
# merge it with the project's devcontainer.json. A consuming project therefore
# only needs `{ "image": "ghcr.io/busymoood/docker-ide:main" }`.
#
#   remoteUser       dev (set here because the label below replaces the base one)
#   mounts           state volumes + host Docker socket (root-equivalent on the
#                    host: explicit, documented choice of the image)
#   containerEnv     SSH_AUTH_SOCK expected by devbox-agent-relay
#   postStartCommand bootstrap; collected (not overridden) when the project has
#                    its own postStartCommand
#
# Not expressible in a label: `image`, `name`, `workspaceMount`,
# `workspaceFolder` (the workspace lands in the default /workspaces/<repo>).
#
# NB 1: this label REPLACES the one inherited from
#   mcr.microsoft.com/devcontainers/base (common-utils, git, remoteUser=vscode):
#   Dockerfile labels have no append semantics. Keep the JSON on a single line.
# Both editor targets inherit this label. CI asserts it after pushing.
LABEL devcontainer.metadata='[{"remoteUser":"dev","mounts":["source=devbox-home,target=/home/dev/.local,type=volume","source=devbox-docker,target=/home/dev/.docker,type=volume","source=/var/run/docker.sock,target=/var/run/docker.sock,type=bind"],"containerEnv":{"SSH_AUTH_SOCK":"/tmp/ssh-agent.sock"},"postStartCommand":"devbox-agent-relay start; onstart --no-shell"}]'

# --- Helix (opt-in target, official multi-arch binary and runtime) -----------
FROM devbox-base AS helix
USER root
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    apt-get update; \
    apt-get install -y --no-install-recommends less xz-utils; \
    rm -rf /var/lib/apt/lists/*; \
    case "$(dpkg --print-architecture)" in \
      amd64) HX_ASSET_ID=274144380; HX_SHA256=3f08e63ecd388fff657ad39722f88bb03dcf326f1f2da2700d99e1dc40ab2e8b ;; \
      arm64) HX_ASSET_ID=274144408; HX_SHA256=ce23fa8d395e633e3e54c052012f11965d91d8d5c2bfa659685f50430b4f8175 ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
      -H 'Accept: application/octet-stream' -o /tmp/helix.tar.xz \
      "https://api.github.com/repos/helix-editor/helix/releases/assets/${HX_ASSET_ID}"; \
    printf '%s  %s\n' "$HX_SHA256" /tmp/helix.tar.xz | sha256sum -c -; \
    mkdir -p /opt/helix; \
    tar -C /opt/helix --strip-components=1 -xf /tmp/helix.tar.xz; \
    rm /tmp/helix.tar.xz; \
    test -d /opt/helix/runtime/grammars; \
    ln -s /opt/helix/hx /usr/local/bin/hx; \
    hx --version

COPY helix/ /opt/devbox-config/helix/
COPY lazygit/helix.yml /opt/devbox-config/lazygit/config.yml
RUN ln -s /opt/devbox-config/helix /home/dev/.config/helix

# Override any core.editor=nvim in the shared Git config without rewriting it.
ENV DEVBOX_EDITOR=hx EDITOR=hx VISUAL=hx GIT_EDITOR=hx HELIX_RUNTIME=/opt/helix/runtime
USER dev

# --- NeoVim / LazyVim (default target) ---------------------------------------
FROM devbox-base AS neovim
ENV DEVBOX_EDITOR=nvim EDITOR=nvim VISUAL=nvim
USER root

# nvim-treesitter needs the native CLI to build parsers independently of Mason.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    case "$(dpkg --print-architecture)" in \
      amd64) TS_ARCH=x64; TS_SHA256=d74182fffbf441f247371ad6af77d99b10ac9f788d7e068e4b44992d9d6d7c26 ;; \
      arm64) TS_ARCH=arm64; TS_SHA256=98a710e8ab9d502c50b02acd32d553c5fb5d00285cd458e5907af8a580c5a4ea ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
      -o /tmp/tree-sitter.gz \
      "https://github.com/tree-sitter/tree-sitter/releases/download/v0.26.1/tree-sitter-linux-${TS_ARCH}.gz"; \
    printf '%s  %s\n' "$TS_SHA256" /tmp/tree-sitter.gz | sha256sum -c -; \
    gzip -dc /tmp/tree-sitter.gz > /usr/local/bin/tree-sitter; \
    chmod 0755 /usr/local/bin/tree-sitter; \
    rm /tmp/tree-sitter.gz; \
    tree-sitter --version

# Latest stable official binary. Use the GitHub API to avoid intermittent
# 504s from releases/latest/download (buildx CI, Docker Desktop proxy).
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    case "$(dpkg --print-architecture)" in \
      amd64)  NVIM_ARCH="x86_64" ;; \
      arm64)  NVIM_ARCH="arm64"  ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    NVIM_ASSET="nvim-linux-${NVIM_ARCH}.tar.gz"; \
    NVIM_URL="$(curl -fsSL --retry 10 --retry-delay 5 --retry-all-errors \
      "https://api.github.com/repos/neovim/neovim/releases/latest" \
      | jq -r --arg n "${NVIM_ASSET}" '.assets[] | select(.name == $n) | .url')"; \
    test -n "${NVIM_URL}"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      -H 'Accept: application/octet-stream' -o /tmp/nvim.tar.gz "${NVIM_URL}"; \
    tar -C /opt -xzf /tmp/nvim.tar.gz; \
    mv "/opt/nvim-linux-${NVIM_ARCH}" /opt/nvim; \
    ln -sf /opt/nvim/bin/nvim /usr/local/bin/nvim; \
    rm /tmp/nvim.tar.gz

# Avoid a download prompt when spelllang includes French.
RUN set -eux; \
    SPELL_DIR=/opt/nvim/share/nvim/runtime/spell; \
    mkdir -p "$SPELL_DIR"; \
    for f in fr.utf-8.spl fr.utf-8.sug; do \
      curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
        -o "${SPELL_DIR}/${f}" "https://ftp.nluug.nl/pub/vim/runtime/spell/${f}"; \
      test -s "${SPELL_DIR}/${f}"; \
    done; \
    ls -l "$SPELL_DIR"

COPY --chown=dev:dev neovim/ /opt/devbox-config/nvim/
COPY --chown=dev:dev lazygit/config.yml /opt/devbox-config/lazygit/config.yml
RUN ln -s /opt/devbox-config/nvim /home/dev/.config/nvim
USER dev
