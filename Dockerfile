# devbox — Portable development environment (terminal-first)
# Multi-arch: linux/amd64 + linux/arm64
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive
ENV LANG=C.UTF-8 SHELL=/usr/bin/zsh

# Default editor: nvim (used by lazygit, git, opencode…)
ENV EDITOR=nvim VISUAL=nvim

# Keep Git's global configuration in the devbox-home volume.
ENV GIT_CONFIG_GLOBAL=/home/dev/.local/gitconfig

# Docker CLI (Docker-outside-of-Docker): no daemon in the container, the CLI
# talks to the host daemon through the bind-mounted /var/run/docker.sock.
ENV DOCKER_HOST=unix:///var/run/docker.sock

# Marker used by the baked zshrc to distinguish the image from the macOS host.
ENV DEVBOX_CONTAINER=1

USER root

# --- Base system tools -------------------------------------------------------
# clangd + clang-format are required by the NeoVim config:
#   - neovim/lua/plugins/clangd.lua uses /usr/bin/clangd (mason = false,
#     because Mason cannot install clangd on aarch64);
#   - neovim/lua/plugins/conform.lua formats C/C++ with clang-format.
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    wget \
    git \
    gnupg \
    zsh \
    tmux \
    less \
    ripgrep \
    fd-find \
    fzf \
    build-essential \
    clangd \
    clang-format \
    unzip \
    xz-utils \
    openssh-client \
    socat \
    iproute2 \
    netbase \
    ca-certificates \
    jq \
    python3 \
    sudo \
  && rm -rf /var/lib/apt/lists/* \
  && ln -sf /usr/bin/fdfind /usr/local/bin/fd \
  && clangd --version | head -1 \
  && clang-format --version

# --- "dev" user --------------------------------------------------------------
# Keep UID/GID 1000 for existing volumes. Ubuntu 24.04 reserves them for its
# default `ubuntu` account, so remove it before creating `dev`.
RUN set -eux; \
    if id ubuntu >/dev/null 2>&1; then userdel --remove ubuntu; fi; \
    groupadd --gid 1000 dev; \
    useradd --uid 1000 --gid dev --create-home --shell "$SHELL" dev; \
    printf 'dev ALL=(ALL) NOPASSWD:ALL\n' > /etc/sudoers.d/dev; \
    chmod 0440 /etc/sudoers.d/dev; \
    visudo -c

# --- Tree-sitter CLI ---------------------------------------------------------
# nvim-treesitter needs this binary to build parsers. Install the native release
# so LazyVim does not need to fetch the CLI through Mason on first use.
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

# --- Oh My Zsh + plugins -----------------------------------------------------
# The baked zshrc loads Oh My Zsh from ~/.oh-my-zsh.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    OMZ=/home/dev/.oh-my-zsh; \
    git clone --depth=1 https://github.com/ohmyzsh/ohmyzsh.git "$OMZ"; \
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
    chown -R dev:dev "$OMZ"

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
# The content is versioned in this repository (zshrc/, neovim/, lazygit/): no
# network clone at container startup. /opt/devbox-config stays in the image
# layer and is not overwritten by the ~/.local volume; the symlinks live in
# $HOME.
COPY zshrc/zshrc        /opt/devbox-config/zshrc
COPY zshrc/tmux.conf    /opt/devbox-config/tmux.conf
COPY neovim/            /opt/devbox-config/nvim/
COPY lazygit/           /opt/devbox-config/lazygit/

# Configs are baked as-is: host-vs-image differences are guarded in zshrc by
# $DEVBOX_CONTAINER, so no build-time patching of the source is needed.
RUN set -eux; \
    ln -sf /opt/devbox-config/zshrc     /home/dev/.zshrc; \
    ln -sf /opt/devbox-config/tmux.conf /home/dev/.tmux.conf; \
    install -d -o dev -g dev /home/dev/.config; \
    ln -sfn /opt/devbox-config/nvim      /home/dev/.config/nvim; \
    mkdir -p /home/dev/.config/lazygit; \
    ln -sf /opt/devbox-config/lazygit/config.yml /home/dev/.config/lazygit/config.yml; \
    chown -R dev:dev /opt/devbox-config

# --- NeoVim (latest stable, official multi-arch binary) ---------------------
# Assets: nvim-linux-x86_64.tar.gz / nvim-linux-arm64.tar.gz
# NB: download via the GitHub API (assets/<id> + Accept: octet-stream) rather
# than releases/latest/download — github.com redirects return intermittent
# 504s (buildx CI, Docker Desktop proxy).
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

# These grammar revisions match neovim/lazy-lock.json's nvim-treesitter
# parser table. Ship the AI Actions parsers even before LazyVim's first run.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    parser_dir=/opt/nvim/share/nvim/runtime/parser; \
    license_dir=/opt/nvim/share/licenses; \
    install -d "$parser_dir" "$license_dir"; \
    for pin in \
      c:b780e47fc780ddc8da13afa35a3f4ed5c157823d \
      cpp:8b5b49eb196bec7040441bee33b2c9a4838d6967 \
      rust:77a3747266f4d621d0757825e6b11edcbf991ca5; do \
      lang="${pin%%:*}"; \
      revision="${pin#*:}"; \
      curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors -o /tmp/grammar.tar.gz \
        "https://codeload.github.com/tree-sitter/tree-sitter-${lang}/tar.gz/${revision}"; \
      tar -C /tmp -xzf /tmp/grammar.tar.gz; \
      src="/tmp/tree-sitter-${lang}-${revision}/src"; \
      set -- "$src/parser.c"; \
      if [ -f "$src/scanner.c" ]; then set -- "$@" "$src/scanner.c"; fi; \
      cc -O2 -fPIC -shared -I"$src" "$@" -o "$parser_dir/$lang.so"; \
      install -m 0644 "$src/../LICENSE" "$license_dir/tree-sitter-$lang"; \
      rm -r "/tmp/tree-sitter-${lang}-${revision}"; \
      rm /tmp/grammar.tar.gz; \
    done

# --- LazyGit (latest stable, official multi-arch binary) --------------------
# Same remark as nvim: download via the GitHub API, not releases/latest.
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

# --- French spell dictionaries -----------------------------------------------
# NeoVim only ships English (en.utf-8.spl). Without fr.utf-8.spl, setting
# `spelllang=fr` triggers a "Download spell file?" prompt at startup.
# Vim publishes dictionaries on its official mirror (not on GitHub).
RUN set -eux; \
    SPELL_DIR=/opt/nvim/share/nvim/runtime/spell; \
    mkdir -p "$SPELL_DIR"; \
    for f in fr.utf-8.spl fr.utf-8.sug; do \
      curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
        -o "${SPELL_DIR}/${f}" "https://ftp.nluug.nl/pub/vim/runtime/spell/${f}"; \
      test -s "${SPELL_DIR}/${f}"; \
    done; \
    ls -l "$SPELL_DIR"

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
COPY aichat/roles/gitcommit.md aichat/roles/changelog.md aichat/roles/busyport-*.md /opt/devbox-config/aichat/roles/
RUN install -d -o dev -g dev /home/dev/.config/aichat/roles \
    && ln -s /opt/devbox-config/aichat/config.yaml /home/dev/.config/aichat/config.yaml \
    && ln -s /opt/devbox-config/aichat/roles/gitcommit.md /home/dev/.config/aichat/roles/gitcommit.md \
    && ln -s /opt/devbox-config/aichat/roles/changelog.md /home/dev/.config/aichat/roles/changelog.md

COPY ai-actions/actions.json ai-actions/busyport-ai /opt/devbox-config/ai-actions/
RUN chmod 0755 /opt/devbox-config/ai-actions/busyport-ai \
    && ln -s /opt/devbox-config/ai-actions/busyport-ai /usr/local/bin/busyport-ai

USER dev
RUN --network=none --mount=type=bind,source=ai-actions/tests,target=/opt/devbox-config/ai-actions/tests \
    busyport-ai doctor \
    && PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s /opt/devbox-config/ai-actions/tests -v

# --- OpenCode V2 (official installer from opencode.ai) ----------------------
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      https://opencode.ai/v2/install | bash; \
    test -x "$HOME/.opencode/bin/opencode"; \
    sudo ln -sf "$HOME/.opencode/bin/opencode" /usr/local/bin/opencode

# Service registration points to this container's loopback address. Keep it
# private even when devbox-home is shared; saved sessions live in .local/share.
RUN install -d -m 0700 /home/dev/.local/state/opencode
VOLUME ["/home/dev/.local/state/opencode"]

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
#   remoteUser       dev
#   mounts           state volumes + host Docker socket (root-equivalent on the
#                    host: explicit, documented choice of the image)
#   containerEnv     SSH_AUTH_SOCK expected by devbox-agent-relay
#   postStartCommand bootstrap; collected (not overridden) when the project has
#                    its own postStartCommand
#
# Not expressible in a label: `image`, `name`, `workspaceMount`,
# `workspaceFolder` (the workspace lands in the default /workspaces/<repo>).
#
# Keep the JSON on a single line and the label last so wire-up changes do not
# invalidate the tool layers. CI checks the label after publishing.
LABEL devcontainer.metadata='[{"remoteUser":"dev","mounts":["source=devbox-home,target=/home/dev/.local,type=volume","source=devbox-docker,target=/home/dev/.docker,type=volume","source=/var/run/docker.sock,target=/var/run/docker.sock,type=bind"],"containerEnv":{"SSH_AUTH_SOCK":"/tmp/ssh-agent.sock"},"postStartCommand":"devbox-agent-relay start; onstart --no-shell"}]'
