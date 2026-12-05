# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.0] - 2026-12-06

### Added
- `aichat` : integrate aichat CLI with gitcommit.Install the aichat multi-arch binary in the Dockerfile and symlink
versioned config and role files at runtime. Add a DeepSeek client configuration and a gitcommit role for
Conventional Commits. Enable the gitcommitai.nvim plugin locked to main.
- `aichat`: Use `aichat` to rewrite and improve the changelog; it can now be invoked in the file using `<leader>cr`.

### Changed
- `Dockerfile` : bake devcontainer wiring into image label. Move mounts, SSH_AUTH_SOCK and postStartCommand into the image's
devcontainer.metadata label so a consuming project only needs a one-line devcontainer.json. Add the devbox-agent-relay symlink for a host socket mounted at /ssh-agent and validate the label in CI.
- `completion`: Disable automatic menu opening and all completion triggers in blink.cmp, keeping suggestions available only on demand via <C-Space>.


