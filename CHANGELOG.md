# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.3.1] - 2026-12-28

### Changed
- Reimplemented the `busyport-ai` CLI in Rust under `ai/actions`, with its own Cargo manifest and lockfile. (657912e)
- Updated the IDE image build to build `busyport-ai` and link it beside `actions.json`. (657912e)
- Updated CI configuration, documentation, contribution guides, and ignore files for the Rust port. (657912e)

### Added
- Added Rust integration tests and a Rust `AIChat` fixture for the ported CLI. (657912e)
- Added porting notes for the Python-to-Rust migration. (657912e)

## [2.3.0] - 2026-12-27

### Added

- Notes: Leaf Markdown preview in Neovim, including checksum-pinned binary installation in `Dockerfile.notes`, `MarkdownPreview` command and toggle logic, split/full-screen mappings (`Space mp`, `Space mf`), documentation, architecture notes, and Docker test coverage for preview lifecycle and refresh. (74c272f)
- CLI: Discover and list Busyport and Dev Container workspaces. (cfc0be1)
- CLI: Attach to running workspaces by name, ID, or project path. (75afb36)
- CLI: `busygo completion zsh|bash` command to print completion scripts covering profiles, subcommands, and options; installer support to install completions and source them from shell startup files, with `BUSYGO_NO_COMPLETION` to skip setup; documentation, CI, and regression tests for generated scripts. (dd81ac6)
- AI: Editable floating preview for AI action results with Keep, Edit, and Discard flows, destination-aware footer, replacement safeguards using `changedtick` and selected byte-range verification, and blockwise selection copying instead of replacement. (63c65d9)
- Docs: Self-documenting Makefile help target listing available commands from inline descriptions. (f01f556)
- Agent docs: Standalone Busyport skills for Raspberry Pi and Dev Container setup, replacing the monolithic devbox runbook; agent references and README documentation updated. (d11c302)

### Changed

- CLI: Busygo version bumped to 2.3.0. (db1fc79)
- Dev Container: Base image updated to `rust-v2.2.0`; removed the now-unneeded Codex install step and its `.dockerignore` exception. (4d9ec0d)

### Fixed

- Docker: Shared Busyport Git identity is exposed at `~/.gitconfig` for tools that ignore `GIT_CONFIG_GLOBAL`, avoiding persistent config seeding from its own shared source. (b37f9cd)

## [2.2.0] - 2026-12-24

### Added
- Add read-only `busygo doctor` command reporting Docker availability, configuration, workspace and share paths, env-file permissions, Docker socket presence, and image architecture per profile. Supports `--json`, `--all` for IDE, Rust, and Notes profiles, and per-profile exposure flags for Docker socket, host share, SSH agent, and AI credentials. Includes shared JSON string escaping, documentation, and unit/contract tests. (c7e5952)
- Add `busygo status --all` to report IDE, Rust, and Notes profiles in fixed order, with labelled sections and a single versioned JSON object for `--all --json`. Rejects `--all` for the `rust` and `note` subcommands. (d53803f)
- Add `busygo status --json` for versioned machine-readable status output containing container state, image, and status. (4f41cf2)
- Add `busygo git` commands to initialize, inspect, edit, enable/disable signing, and print the shared public key stored in `~/.config/busyport`. Mounts the shared directory read-only into IDE and Rust containers, includes the shared gitconfig from the writable global config, and warns when the signing key is unavailable. (71f7d3d)
- Support `busygo note switch` for `notes`, `preview-notes`, and `notes-vX.Y.Z` tags with validation before invoking Docker, preserving the vault and editor volume. Includes help, profile docs, contract tests, and preview switching/update/rollback documentation. (d7bd0be)
- Enable C and C++ debugging in Neovim with LLDB, and Rust Cargo target debugging with rustaceanvim and LLDB. (c546ea1, f5b494a, ecd8776, a89f649)
- Add Neovim swap-file handling for Markdown notes, checking swap ownership and offering recovery/deletion or warning when another session may own the note. (d88e918)
- Add Leaf terminal Markdown preview tool with architecture-specific SHA256 verification and an offline smoke test. (cf7a652)
- Add Codex CLI to workspace images via a pinned, checksum-verified installer, with build verification, build-script version reporting, and documentation. (a6c4fb8)
- Add merge request description AI action. (e63f5de)

### Changed
- Bump busygo version to 2.2.0. (f7848f0)
- Route CLI output through an injectable console abstraction, move failure status handling to a shared exit module, and prefix warnings consistently with `warning:`. (aaa4b2f)
- Split profile Dockerfiles and build with Buildx Bake: extract shared base into `Dockerfile.common`, use `Dockerfile.ide`, `Dockerfile.notes`, and `Dockerfile.rust`, and add `docker-bake.hcl`. Updates CI scripts, checks workflow, and documentation. (0ef0e4b)
- Remove `GIT_USER_NAME` and `GIT_USER_EMAIL` from `.ai.env.example`, update Dev Container setup and documentation. (71f7d3d)

### Fixed
- Handle swap files from previous or external sessions for Markdown notes. (d88e918)

## [2.1.0] - 2026-12-20

### Added
- Add a custom prompt AI action across the CLI and Neovim, including `--prompt`, `--prompt-stdin`, empty-prompt and size-limit validation, JSON prompt/selection submission, a one-line Neovim instruction prompt with Markdown response buffer, and documentation/tests. (51d300d)
- Add multi-provider AIChat support for OpenAI, Claude, and Gemini via `AICHAT_MODEL`, with Neovim GitcommitAI updates, tests, and documentation. (acf9cd5)
- Embed the Busyport demo in the site and publish it with GitHub Pages. (e8a3c6c)
- Add a shared CI workflow for native AMD64/ARM64 builds, candidate tests, and GHCR tag promotion, plus a weekly/manual floating-tag refresh workflow, a reusable image-testing composite action, publication-policy tests, GitHub-script linting, and refreshed image-workflow documentation. (fb0034c)
- Add `workflow_dispatch` image preview mode for `dev`/`jfi` that publishes and verifies `preview-ide`, `preview-notes`, and `preview-rust` tags on both architectures using a separate concurrency group. (1f51fa5)
- Add comparison and roadmap documentation. (b6b9a5a)

### Changed
- Distinguish Actions artifact retention from GHCR preview tags and link preview builds across branches in the documentation. (4fba63b, dff55de)
- Describe the Notes shell and editor startup in the documentation. (31389eb)
- Restore Git identity environment examples. (d0accef)
- Split shared CI checks into `checks.yml`. (1f51fa5)
- Update the release workflow to use the shared image-publication workflow. (fb0034c)
- Change release creation to produce a manually curated draft GitHub release containing the three archives, `SHA256SUMS`, and `install.sh`; publishing now requires manual changelog curation. (578bdcd)
- Bump the Rust IDE devcontainer image to v2.0.0. (02709c2)
- Simplify the site page title to `Busyport`. (9472c73)

### Fixed
- Add configuration paths to CLI filesystem errors and identify the failing lock path. (79bad1a, 4c742d3)
- Reject existing releases and drafts before publishing images. (40b1ee0)
- Clean up anonymous state only for recognized Docker mounts. (1b8df74)
- Quote special characters in Docker bind-mount fields. (9686936)
- Validate configured paths before container replacement. (014a15c)
- Report unsupported AI numeric limits without tracebacks. (c4c01a4)
- Verify the staged binary before replacing an existing installation. (572d56e)
- Reject empty or relative HOME directories. (b78a884)
- Propagate image-inspection failures during recreate. (33d82d5)
- Reject dedicated preview images in IDE switch. (8ccc51e)
- Keep Markdown code fences visible in Neovim Notes by removing conceal directives from fenced code blocks while preserving inline-link concealment, with tests for fence visibility and yanked text. (fb24854)

### Security
- Lint Docker and Dev Container scripts with ShellCheck. (f9694a7)

## [2.0.0] - 2026-12-19

### Added

- Add a hosted release installer for BusyGo and document its usage. (b0c25da, 58671a1)
- Publish verified native BusyGo release artifacts for 30 days. (3209a63)
- Configure the projects directory on first launch. (436ea30)
- Add the BusyGo Rust command parser and a shared mutation lock. (561bb2b)
- Resolve profile settings and manage container sessions. (640f0e1)
- Replace containers with rollback support. (c0f1a1c)
- Confirm and scope profile removal. (b588702)
- Capture the Bash CLI contract in tests. (c883daf)
- Verify migration parity and preserve Docker failure codes. (b7e86f5)
- Run isolated checks on the migration branch. (dec82bb)
- Check Rust and Bash on pull requests. (a520f9b)
- Add BeautifulRust skills for opencode development. (9f605f2)
- Prepare Rust development tools in the devcontainer. (5338943)

### Changed

- Redesign the Busyport landing page for BusyGo 2 and add the install command. (20f5926, cc716f7)
- Simplify the README and document migration to the Rust CLI. (b29c16b)
- Point installations to stable releases and keep preview builds separate. (a7e3058)
- Prepare BusyGo 2.0.0-alpha.1 and simplify command help. (3e9c305)
- Group Docker sources, tool configuration, AI actions, and tests in the repository. (5984157)
- Verify native archives in CI and gate releases on merged stable tags; publish only stable tags after testing rebuilt images on native runners. (b470b05, aa921b5)
- Document the Rust CLI implementation with rustdoc. (e29dd81)
- Default contract test runs to the local BusyGo build. (6035013)
- Isolate Docker profile failures and handle runner permissions in tests. (3c61e5d)

### Removed

- Retire the Bash launcher and installer. (14f96ad)

### Fixed

- Share the BusyGo mutation lock across installations. (b7c51dd)

### Security

- Use stable release publications restricted to merged stable tags for release gating. (b470b05)

## [1.4.0] - 2026-12-19

### Added

- **busygo**: Add uninstall command for containers, images, and volumes. (256d553)
- **notes**: Add wiki link completion and conceal aliases. (8ece251)
- **neovim**: Enable the LazyVim Rust extra (crates.nvim, rustaceanvim) in the Rust image via a `DEVBOX_RUST` flag, with updated plugin config, tests, and README. (8acf3d5)
- **site**: Add collapsible reinstall and uninstall instructions with copyable command panels. (c814d32)
- **notes**: Support following and copying web links, and copying selections or lines to the system clipboard. (736b99f)
- **rust**: Add the BusyGo Rust IDE, bundling rustup, Cargo, rust-analyzer, rust-src, Clippy and rustfmt, with persisted toolchains/caches and native CI builds publishing a combined multi-architecture image. (a5d5143)
- **notes**: Add the BusyGo Note image and Obsidian workspace, including offline Neovim with Gruvbox Dark, relative line numbers, Flash, note search, Zen mode, isolated container lifecycle, documentation, tests, and multi-architecture publication. (28ea346)

### Changed

- **devbox**: Share base and editor stages across images, separating IDE tools from shared Ubuntu and Neovim layers; verify French spell files against pinned checksums and fall back to alternate Vim mirrors. (8f9985a)
- **docs**: Restructure setup and environment documentation for both devcontainer development and standalone use on macOS or Linux. (9d0c099)

## [1.3.0] - 2026-12-16

### Added

- Added a BusyGo installer that prompts for the workspace directory and creates `~/.config/devbox/config` plus `.ai.env`; `busygo.sh` now loads saved `DEVBOX_*` paths with environment overrides, and the installation flow is documented in both READMEs. (48ddc8b)
- Added macOS and WSL support with platform-specific defaults and SSH agent forwarding options: direct `SSH_AUTH_SOCK` mount on Linux and native Docker in WSL, the Docker Desktop socket via `DEVBOX_SSH_AGENT=1` on macOS, and the Busyport relay via `DEVBOX_SSH_AGENT=relay` or `DEVBOX_SSH_RELAY` with `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` for custom agents such as Bitwarden. (96a9d44)
- Added an `improve-english` action and `busyport-improve-english` role for selection-based copyediting of technical prose, with selection context exposed, Neovim integration updated, and the workflow documented. (caebf9c)
- Added a Neovim keymap to format the current file with Make. (9986a1d)
- Added a plugin spec for rust-analyzer to prefer the rustup toolchain shim from `CARGO_HOME/bin`, falling back to the executable on `PATH`; documented in the README. (8e22612)
- Added a retrying apt-install script for Docker image builds. (1c3c8c6)

### Changed

- Updated site install instructions for Linux, macOS, and WSL to use the `busygo` command. (ace23c4, 0a2a9ae)
- Isolated OpenCode service registration per container with an anonymous volume at `~/.local/state/opencode`, while keeping sessions in `devbox-home`; documented the split in `AGENTS.md` and the README. (bb0a8a7)
- CI workflow now logs out of Docker Hub to allow anonymous image pulls. (d8022e1)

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
- BusyGo, a Docker helper for Linux VPS and 64-bit Raspberry
  Pi hosts. Start, enter, update, and switch devbox image tags while preserving
  data in mounted directories and volumes. See [installation](docs/installation.md).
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


