# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.2] - 2026-12-08

### Added
- Add a Busyport landing page and GitHub Pages deployment to download and use the `busygo` script.

### Changed
- Use zsh as the default entry shell for `busygo shell` instead of bash
- Update the project's logo
- Add the OSC 52 clipboard command for SSH sessions

## [1.1.1] - 2026-12-06

### Added
- [BusyGo](script/README.md), a Docker helper for Linux VPS and 64-bit Raspberry
  Pi hosts. Download it with `curl` to start, enter, update, and switch devbox
  image tags while preserving data in mounted directories and volumes.
- Optional `.ai.env` support in this repository's dev container, with an example
  file for AI provider keys and Git identity. Set `GIT_USER_NAME` and
  `GIT_USER_EMAIL` to configure the devbox's global Git identity at startup.
- Ship Tree-sitter CLI 0.26.1 on amd64 and arm64 so Neovim can build parsers
  without fetching the CLI through Mason.

### Changed
- Persist global Git settings in the devbox state volume across container
  recreations, seeding them from an existing global Git config when available.
- Let LazyVim enable spell checking and line wrapping for text filetypes, with
  French and English dictionaries configured.

### Fixed
- Keep non-modifiable Neovim buffers protected when entering them or returning
  focus to the editor.
- Make `:DiffviewFileHistory` available without opening a diff first.

### Removed
- Drop the browser-based Markdown preview, the Node/NVM fallback, the Svelte
  and Rust extras, and `nvim-gdb` from the bundled Neovim configuration.
  `clangd` and `clang-format` remain available for C and C++.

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


