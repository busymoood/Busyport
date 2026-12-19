# Pin the multi-platform index so amd64 and arm64 use the same release.
FROM ghcr.io/busymoood/docker-ide:rust-v1.4.0@sha256:6635804bd599a06bd408732cc60a2b6bad16f45e58e43fcab06484cfe9152725

USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends shellcheck shfmt pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN --mount=type=bind,source=install-tools.sh,target=/tmp/install-tools.sh \
    bash /tmp/install-tools.sh

USER dev
RUN rustup component add llvm-tools-preview
RUN --network=none cargo nextest --version && cargo audit --version \
    && cargo deny --version && cargo llvm-cov --version \
    && shellcheck --version && shfmt --version
