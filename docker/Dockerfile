# devbox — Portable development environment (terminal-first)
# Multi-arch: linux/amd64 + linux/arm64
# CI reuses the IDE published by this run on each native Rust runner.
ARG RUST_BASE=ide
FROM ubuntu:24.04 AS base

ENV DEBIAN_FRONTEND=noninteractive
ENV LANG=C.UTF-8 SHELL=/usr/bin/zsh

# Default editor: nvim (used by lazygit, git, opencode…)
ENV EDITOR=nvim VISUAL=nvim

# Keep Git's global configuration in the devbox-home volume.
ENV GIT_CONFIG_GLOBAL=/home/dev/.local/gitconfig

# Marker used by the baked zshrc to distinguish the image from the macOS host.
ENV DEVBOX_CONTAINER=1

USER root

# --- Base system tools -------------------------------------------------------
RUN --mount=type=bind,source=docker/tools/apt-install.sh,target=/tmp/apt-install.sh \
    sh /tmp/apt-install.sh \
    curl \
    git \
    zsh \
    tmux \
    less \
    ripgrep \
    openssh-client \
    socat \
    iproute2 \
    netbase \
    ca-certificates

# --- "dev" user --------------------------------------------------------------
# Keep UID/GID 1000 for existing volumes. Ubuntu 24.04 reserves them for its
# default `ubuntu` account, so remove it before creating `dev`.
RUN set -eux; \
    if id ubuntu >/dev/null 2>&1; then userdel --remove ubuntu; fi; \
    groupadd --gid 1000 dev; \
    useradd --uid 1000 --gid dev --create-home --shell "$SHELL" dev

COPY --chmod=0755 docker/tools/devbox-agent-relay /usr/local/bin/devbox-agent-relay

FROM base AS tools
ENV DOCKER_HOST=unix:///var/run/docker.sock
RUN --mount=type=bind,source=docker/tools/apt-install.sh,target=/tmp/apt-install.sh \
    sh /tmp/apt-install.sh wget gnupg fd-find fzf build-essential clangd clang-format \
      unzip xz-utils jq python3 sudo \
    && ln -sf /usr/bin/fdfind /usr/local/bin/fd \
    && clangd --version && clang-format --version
RUN set -eux; \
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
RUN --mount=type=bind,source=docker/tools/apt-install.sh,target=/tmp/apt-install.sh \
    set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    install -m 0755 -d /etc/apt/keyrings; \
    curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors \
      https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc; \
    chmod a+r /etc/apt/keyrings/docker.asc; \
    . /etc/os-release; \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu ${VERSION_CODENAME} stable" \
      > /etc/apt/sources.list.d/docker.list; \
    sh /tmp/apt-install.sh \
      docker-ce-cli docker-compose-plugin docker-buildx-plugin; \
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
# The content is versioned in this repository under configs/: no
# network clone at container startup. /opt/devbox-config stays in the image
# layer and is not overwritten by the ~/.local volume; the symlinks live in
# $HOME.
COPY configs/zsh/zshrc        /opt/devbox-config/zshrc
COPY configs/zsh/tmux.conf    /opt/devbox-config/tmux.conf
COPY configs/neovim/          /opt/devbox-config/nvim/
COPY configs/lazygit/         /opt/devbox-config/lazygit/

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

FROM base AS editor
# --- NeoVim (official multi-arch binary) ------------------------------------
# Use a versioned release URL to avoid unauthenticated GitHub API requests.
RUN set -eux; \
    unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY 2>/dev/null || true; \
    NVIM_VERSION=v0.13.0; \
    case "$(dpkg --print-architecture)" in \
      amd64) NVIM_ARCH=x86_64; NVIM_SHA256=c5729f72f4e1928b5a986237f6b9e0751471724734389c3d6110dab857a805a0 ;; \
      arm64) NVIM_ARCH=arm64; NVIM_SHA256=2b7008f7f7dbf794b5d9e9a21422d629b4e46df98954b67eca1e0700c21f98b8 ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    NVIM_ASSET="nvim-linux-${NVIM_ARCH}.tar.gz"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors -o /tmp/nvim.tar.gz \
      "https://github.com/neovim/neovim/releases/download/${NVIM_VERSION}/${NVIM_ASSET}"; \
    printf '%s  %s\n' "$NVIM_SHA256" /tmp/nvim.tar.gz | sha256sum -c -; \
    tar -C /opt -xzf /tmp/nvim.tar.gz; \
    mv "/opt/nvim-linux-${NVIM_ARCH}" /opt/nvim; \
    ln -sf /opt/nvim/bin/nvim /usr/local/bin/nvim; \
    rm /tmp/nvim.tar.gz

# Pin the matching French dictionary and suggestion index across Vim mirrors.
RUN set -eu; \
    SPELL_DIR=/opt/nvim/share/nvim/runtime/spell; \
    mkdir -p "$SPELL_DIR"; \
    cd "$SPELL_DIR"; \
    fetch_spell() { \
      for mirror in ftp.nluug.nl vim.mirror.garr.it www.mirrorservice.org; do \
        echo "Fetching $1 from $mirror"; \
        if curl -fsSL --connect-timeout 5 --max-time 30 -o "$1" \
             "https://${mirror}/pub/vim/runtime/spell/$1" \
           && printf '%s  %s\n' "$2" "$1" | sha256sum -c -; then \
          return 0; \
        fi; \
      done; \
      echo "No Vim mirror supplied a verified $1" >&2; \
      return 1; \
    }; \
    fetch_spell fr.utf-8.spl abfb9702b98d887c175ace58f1ab39733dc08d03b674d914f56344ef86e63b61; \
    fetch_spell fr.utf-8.sug 0294bc32b42c90bbb286a89e23ca3773b7ef50eff1ab523b1513d6a25c6b3f58

FROM editor AS notes
# Install the notes plugins at build time, including only the four mini modules in use.
RUN set -eux; \
    plugin() { \
      repo=$1; revision=$2; sha=$3; shift 3; \
      dest="/opt/${repo##*/}"; \
      curl -fsSL --retry 5 --retry-all-errors -o /tmp/plugin.tar.gz \
        "https://codeload.github.com/${repo}/tar.gz/${revision}"; \
      echo "$sha  /tmp/plugin.tar.gz" | sha256sum -c -; \
      mkdir "$dest"; \
      tar -xzf /tmp/plugin.tar.gz --strip-components=1 -C "$dest" "$@"; \
      rm /tmp/plugin.tar.gz; \
    }; \
    plugin obsidian-nvim/obsidian.nvim 15af492b64f4677959fe95008f1d5b782fe1f86a df889d8891117e5b95c3a8f59e675a17ca8ac479f0a710975dabf6e6085781b8; \
    plugin nvim-mini/mini.nvim e94284c2a9f0aeda0b3f84c2f60b34b871e07ac7 a65321f03ca82f9f103923be30995eb946fc166e8d7efb9f94b5ee520dc7f845 \
      --wildcards '*/LICENSE' '*/lua/mini/pick.lua' '*/lua/mini/files.lua' '*/lua/mini/clue.lua' '*/lua/mini/statusline.lua' \
      '*/doc/mini-pick.txt' '*/doc/mini-files.txt' '*/doc/mini-clue.txt' '*/doc/mini-statusline.txt'; \
    plugin folke/zen-mode.nvim 8564ce6d29ec7554eb9df578efa882d33b3c23a7 101681de22a6fdcb2b0ef3f577a57272929a8fe52d9e88ed3091b008bfba7be3; \
    plugin folke/flash.nvim 5f0f270fdc7c5b0c21d903ee85b9cb06f2ac636a b381e7b48fb2e1ce89b64d8a8678a1bb52ee56f23400cb338969a57dfe28cc6e; \
    plugin ellisonleao/gruvbox.nvim 154eb5ff5b96d0641307113fa385eaf0d36d9796 89c22928139dc162ebc9e9a48bfdaea90e5c3a56ce05a0666a07e3f3d6eb029d; \
    install -d -o dev -g dev /notes /home/dev/.local /home/dev/.config; \
    touch /home/dev/.zshrc; chown dev:dev /home/dev/.zshrc
COPY --chown=dev:dev configs/neovim-notes/ /home/dev/.config/nvim/
COPY --chmod=0755 docker/entrypoints/notes-entrypoint.sh /usr/local/bin/notes-entrypoint
USER dev
WORKDIR /notes
ENV OBSIDIAN_VAULT_PATH=/notes
RUN --network=none --mount=type=bind,source=tests/docker/test-notes.lua,target=/tmp/test-notes.lua \
    XDG_STATE_HOME=/tmp/nvim-test timeout 30 nvim --headless -i NONE -c 'luafile /tmp/test-notes.lua' -c 'cquit' \
    && test -f /tmp/nvim-test/passed && rm -rf /tmp/nvim-test
ENTRYPOINT ["/usr/local/bin/notes-entrypoint"]
CMD ["zsh", "-l"]

FROM tools AS ide
COPY --from=editor /opt/nvim /opt/nvim
RUN ln -sf /opt/nvim/bin/nvim /usr/local/bin/nvim

# These grammar revisions match configs/neovim/lazy-lock.json's nvim-treesitter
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

# --- LazyGit (pinned release, no GitHub API lookup) --------------------------
RUN set -eux; \
    LG_VERSION=0.68.0; \
    case "$(dpkg --print-architecture)" in \
      amd64) LG_ARCH=x86_64; LG_SHA256=a6d8b2b1e193f5a51cd69d7f33009d38842e57740a38099deb0a2865cd7c58a4 ;; \
      arm64) LG_ARCH=arm64; LG_SHA256=13b33efd07da18bb72728c794aafbcd5a5f6dd21ad427a235e4edf161660ccce ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    lg_asset="lazygit_${LG_VERSION}_linux_${LG_ARCH}.tar.gz"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      -o /tmp/lazygit.tar.gz "https://github.com/jesseduffield/lazygit/releases/download/v${LG_VERSION}/${lg_asset}"; \
    echo "${LG_SHA256}  /tmp/lazygit.tar.gz" | sha256sum -c -; \
    tar -C /tmp -xzf /tmp/lazygit.tar.gz lazygit; \
    install /tmp/lazygit /usr/local/bin/lazygit; \
    rm /tmp/lazygit /tmp/lazygit.tar.gz

# --- AIChat (official multi-arch binary) --------------------------------------
RUN set -eux; \
    case "$(dpkg --print-architecture)" in \
      amd64) AICHAT_ARCH=x86_64; AICHAT_SHA256=6b0cc08c5ceb551dc52bfac2221752f82215be5908c70605d655e9b91ab1557c ;; \
      arm64) AICHAT_ARCH=aarch64; AICHAT_SHA256=eb1cd0948569404c5d9d01c10b32b902e11f8231073315456454dec246bdf26e ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    AICHAT_ASSET="aichat-v0.30.0-${AICHAT_ARCH}-unknown-linux-musl.tar.gz"; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors \
      -o /tmp/aichat.tar.gz "https://github.com/sigoden/aichat/releases/download/v0.30.0/${AICHAT_ASSET}"; \
    printf '%s  %s\n' "$AICHAT_SHA256" /tmp/aichat.tar.gz | sha256sum -c -; \
    tar -C /tmp -xzf /tmp/aichat.tar.gz aichat; \
    install /tmp/aichat /usr/local/bin/aichat; \
    rm /tmp/aichat /tmp/aichat.tar.gz; \
    aichat --version

# --- Leaf (terminal Markdown preview for IDE and Rust) -----------------------
RUN set -eux; \
    LEAF_VERSION=1.29.4; \
    case "$(dpkg --print-architecture)" in \
      amd64) LEAF_ARCH=x86_64; LEAF_SHA256=bb66159dad979061ec270dc693ffcf45129fe771430f4d3e4a1803eec9e1f2a9 ;; \
      arm64) LEAF_ARCH=arm64; LEAF_SHA256=e248e4c2673dde56c876e619c2b56577246f5f9cf1fe5f2ac6430493839d85dd ;; \
      *) echo "unsupported architecture" >&2; exit 1 ;; \
    esac; \
    curl -fsSL --retry 5 --retry-delay 5 --retry-all-errors -o /tmp/leaf \
      "https://github.com/RivoLink/leaf/releases/download/${LEAF_VERSION}/leaf-linux-${LEAF_ARCH}"; \
    echo "${LEAF_SHA256}  /tmp/leaf" | sha256sum -c -; \
    install -m 0755 /tmp/leaf /usr/local/bin/leaf; \
    rm /tmp/leaf

# --- Bootstrap + SSH agent relay --------------------------------------------
COPY docker/entrypoints/onstart.sh /tmp/onstart.sh
RUN install -m 0755 /tmp/onstart.sh /usr/local/bin/onstart && rm /tmp/onstart.sh

# Keep Codex outside the persistent ~/.local volume.
RUN --mount=type=bind,source=docker/tools/install-codex.sh,target=/tmp/install-codex.sh \
    sh /tmp/install-codex.sh

# Copy only the versioned AIChat files; credentials are supplied at runtime.
COPY ai/aichat/config.yaml /opt/devbox-config/aichat/config.yaml
COPY ai/aichat/roles/gitcommit.md ai/aichat/roles/changelog.md ai/aichat/roles/busyport-*.md /opt/devbox-config/aichat/roles/
RUN install -d -o dev -g dev /home/dev/.config/aichat/roles \
    && ln -s /opt/devbox-config/aichat/config.yaml /home/dev/.config/aichat/config.yaml \
    && ln -s /opt/devbox-config/aichat/roles/gitcommit.md /home/dev/.config/aichat/roles/gitcommit.md \
    && ln -s /opt/devbox-config/aichat/roles/changelog.md /home/dev/.config/aichat/roles/changelog.md

COPY ai/actions/actions.json ai/actions/busyport-ai /opt/devbox-config/ai-actions/
RUN chmod 0755 /opt/devbox-config/ai-actions/busyport-ai \
    && ln -s /opt/devbox-config/ai-actions/busyport-ai /usr/local/bin/busyport-ai

USER dev
RUN --network=none codex --version
RUN --network=none printf '# Busyport\n' | leaf --inline plain | grep -q Busyport
RUN --network=none --mount=type=bind,source=ai/actions/tests,target=/opt/devbox-config/ai-actions/tests \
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

# Rust inherits the complete IDE. Keep rustup's proxies outside the cache volumes.
FROM ${RUST_BASE} AS rust
ENV DEVBOX_RUST=1 CARGO_HOME=/home/dev/.cargo RUSTUP_HOME=/home/dev/.rustup
ENV PATH="${CARGO_HOME}/bin:${PATH}"
RUN set -eux; \
    case "$(dpkg --print-architecture)" in \
      amd64) arch=x86_64; sha=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13 ;; \
      arm64) arch=aarch64; sha=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125 ;; \
      *) exit 1 ;; \
    esac; \
    curl -fsSL --retry 5 --retry-all-errors -o /tmp/rustup-init \
      "https://static.rust-lang.org/rustup/archive/1.29.4/${arch}-unknown-linux-gnu/rustup-init"; \
    echo "$sha  /tmp/rustup-init" | sha256sum -c -; \
    chmod +x /tmp/rustup-init; \
    RUSTUP_IO_THREADS=1 /tmp/rustup-init -y --no-modify-path --profile minimal \
      --default-toolchain stable --component rust-analyzer,rust-src,rustfmt,clippy; \
    rm /tmp/rustup-init; \
    mkdir -p "$CARGO_HOME/registry" "$CARGO_HOME/git"
RUN --network=none --mount=type=bind,source=tests/docker/test-rust.lua,target=/tmp/test-rust.lua \
    set -eux; \
    rust-analyzer --version; \
    test -d "$(rustc --print sysroot)/lib/rustlib/src/rust/library"; \
    cargo new --vcs none /tmp/busyport_rust; \
    cd /tmp/busyport_rust; \
    cargo fmt --check; \
    cargo clippy --offline -- -D warnings; \
    cargo test --offline; \
    export XDG_STATE_HOME=/tmp/busyport_rust/state; \
    timeout -k 5s 120s nvim --headless -u NONE -i NONE -l /tmp/test-rust.lua || { \
      status=$?; echo "Rust LSP test failed on $(uname -m) (exit $status)" >&2; \
      find "$XDG_STATE_HOME" -name '*.log' -exec tail -n 40 {} \; || true; exit "$status"; \
    }; \
    cd /home/dev; rm -rf /tmp/busyport_rust
LABEL devcontainer.metadata='[{"remoteUser":"dev","mounts":["source=devbox-rust-home,target=/home/dev/.local,type=volume","source=devbox-rust-docker,target=/home/dev/.docker,type=volume","source=devbox-rust-toolchains,target=/home/dev/.rustup,type=volume","source=devbox-rust-registry,target=/home/dev/.cargo/registry,type=volume","source=devbox-rust-git,target=/home/dev/.cargo/git,type=volume","source=/var/run/docker.sock,target=/var/run/docker.sock,type=bind"],"containerEnv":{"SSH_AUTH_SOCK":"/tmp/ssh-agent.sock"},"postStartCommand":"devbox-agent-relay start; onstart --no-shell"}]'

# An unqualified `docker build .` still builds the standard IDE.
FROM ide AS default
