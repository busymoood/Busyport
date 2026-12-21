# Pin the multi-platform index so amd64 and arm64 use the same release.
FROM ghcr.io/busymoood/docker-ide:rust-v2.0.0@sha256:b39bfafc041e21fa57490d420e9cc5178292c4bbee0d1de283ad1ff7e1cb6f02

USER root
# The pinned base predates Codex.
RUN --mount=type=bind,source=docker/tools/install-codex.sh,target=/tmp/install-codex.sh \
    sh /tmp/install-codex.sh

RUN apt-get update \
    && apt-get install -y --no-install-recommends shellcheck shfmt pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN --mount=type=bind,source=.devcontainer/install-tools.sh,target=/tmp/install-tools.sh \
    bash /tmp/install-tools.sh

# Exercise the checkout's Git bootstrap even with the pinned base image.
COPY --chmod=0755 docker/entrypoints/onstart.sh /usr/local/bin/onstart
ENV GIT_CONFIG_GLOBAL=/home/dev/.local/gitconfig

USER dev
RUN rustup component add llvm-tools-preview
RUN --network=none cargo nextest --version && cargo audit --version \
    && cargo deny --version && cargo llvm-cov --version \
    && shellcheck --version && shfmt --version && codex --version
