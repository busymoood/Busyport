# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2026-12-11

### Added
- Enable line wrapping by default in Neovim options. (d872e4f)
- Add Busyport AI Actions for Neovim and CLI, including:
  - `busyport-ai` CLI and `actions.json` registry with doxygen, rustdoc, changelog, explain and commit actions.
  - Bundled `busyport-*` AIChat roles loaded into the image.
  - Pinned Tree-sitter parsers for C, C++, and Rust shipped in the image.
  - Neovim frontend with `<leader>aa` contextual picker, previews, and `:AIAction`/`:AIActionCancel` commands.
  - Python tests, a fake AIChat helper, and headless Neovim tests run at image build time.
  - Documentation for actions, CLI flags, configuration, and privacy notes. (c5ca3f7)
- Add Obsidian vault mount and `obsidian.nvim`:
  - Bind `OBSIDIAN_VAULT_HOST_PATH` to `/home/dev/obsidian-vault` via a new `up.sh` launcher.
  - Add the `obsidian.nvim` plugin and document the setup. (a26280c)
- Document first-run setup and Zsh default:
  - Restructure `busygo.sh` help text into a First run section with directory and environment file setup steps.
  - Synchronize README and site instructions.
  - Update default shell references to Zsh. (d994731)

### Changed
- Build from plain `ubuntu:24.04` base instead of the devcontainers base image:
  - Define the dev user, sudo access, and Oh My Zsh installation explicitly in the Dockerfile.
  - Update Dev Containers label documentation to match. (466043a)
- Disable build cache in CI Docker build step so re-runs pull the latest Neovim and other base images. (af98ef9)
- Make `up.sh` executable. (f3e1633)

### Documentation
- Clarify env file setup and recreate flow. (2b02636)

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


