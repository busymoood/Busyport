#!/usr/bin/env bash
set -euo pipefail

# Fetch the same plugin revisions as LazyVim, once for both isolated runs.
plugins=$(mktemp -d)
trap 'rm -rf "$plugins"' EXIT
chmod 755 "$plugins"
for repo in mfussenegger/nvim-dap mrcjkb/rustaceanvim; do
    name=${repo##*/}
    rev=$(jq -er --arg name "$name" '.[$name].commit' configs/neovim/lazy-lock.json)
    git init -q "$plugins/$name"
    git -C "$plugins/$name" fetch -q --depth=1 "https://github.com/$repo.git" "$rev"
    git -C "$plugins/$name" checkout -q --detach "$rev"
done

for tag in latest rust; do
    docker run --rm --network none --entrypoint timeout -w /tmp \
        -v "$plugins:/plugins:ro" -e DAP_PLUGINS=/plugins \
        -v "$PWD/tests/docker/test-dap.lua:/test-dap.lua:ro" \
        "ghcr.io/busymoood/docker-ide:$tag" \
        100 nvim --headless -u NONE -i NONE -l /test-dap.lua
done
