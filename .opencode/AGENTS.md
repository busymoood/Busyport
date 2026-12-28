# Architecture of Busyport

Busyport publishes **ghcr.io/busymoood/docker-ide** (package name kept after
the repository moved) as multi-arch images (linux/amd64 + linux/arm64) on
Ubuntu 24.04, and the native host CLI **BusyGo** built in Rust. The images
contain Zsh, tmux, Neovim/LazyVim, Lazygit, ripgrep, fd, fzf, OpenCode and the
Docker CLI (Compose/Buildx; no daemon — Docker-outside-of-Docker).

## 1. Overview

- **Runtime layout.** BusyGo manages three profiles: IDE (`devbox`,
  `:latest`), Rust (`devbox-rust`, `:rust`) and Notes (`devbox-note`, `:notes`).
  Each has a Bake target, configs baked into `/opt/devbox-config` or
  `/home/dev/.config`, and its own state volumes. `cli/` is the only BusyGo
  implementation; v1 Bash launchers were retired (see `docs/migration.md`).
- **State volumes.** `~/.local` and `~/.docker` use profile-specific named
  volumes. OpenCode's per-container service registration lives in an anonymous
  volume at `~/.local/state/opencode`; sessions under `~/.local/share/opencode`
  stay persistent. Notes has only its local state volume and mounts the notes
  directory at `/notes`.
- **SSH.** No private key is stored in images or containers. The host agent
  socket is forwarded directly, or recreated by `devbox-agent-relay` over TCP
  (Docker Desktop/custom agents).
- **Docker socket.** IDE and Rust mount `/var/run/docker.sock` and
  `docker/entrypoints/onstart.sh` mirrors the socket GID so `dev` can use the
  host daemon without sudo. Notes deliberately omits the socket, host share,
  Docker credentials and `.ai.env`.
- **Docker credentials.** `~/.docker` is a named volume, not a config symlink;
  Compose/Buildx plugins live in the system plugin directory.

## 2. Repository layout

| Path | Role |
| --- | --- |
| `cli/` | Rust `busygo` executable, `Cargo.lock` and integration tests in `cli/tests/regression.rs` |
| `install.sh` | Hosted release installer, attached to stable releases |
| `docker/Dockerfile.*`, `docker/docker-bake.hcl` | IDE and Notes extend `common`; Rust extends IDE |
| `docker/entrypoints/` | Image entrypoints (`onstart.sh`, `notes-entrypoint.sh`) |
| `docker/tools/` | Build helper (`apt-install.sh`) and SSH relay (`devbox-agent-relay`) |
| `configs/` | `neovim/`, `neovim-notes/`, `lazygit/`, `zsh/` configs baked into images |
| `ai/` | `aichat/` config and roles; `actions/` AI action runner and tests |
| `tests/busygo/` | Python contract suites, simulated uninstall test and isolated Docker integration checks |
| `tests/docker/` | Lua image checks mounted during builds |
| `docs/` | User guides, architecture and migration notes |
| `site/` | Static landing page deployed to GitHub Pages |
| `.github/workflows/ci.yml` | CI entry point and manual image previews |
| `.github/workflows/checks.yml` | Shared checks, release artifacts and Docker integration |
| `.github/workflows/release.yml` | Stable `v*` tag validation, image publication and GitHub release |
| `.github/workflows/refresh-images.yml` | Weekly and manual refreshes from `main` |
| `.github/workflows/docker-images.yml` | Shared native builds, candidate tests and GHCR tag promotion |
| `.github/workflows/pages.yml` | Deploy `site/` from `main` |
| `.devcontainer/` | Dogfooding dev container based on the pinned published image |
| `.opencode/skills/busyport-*/SKILL.md` | Standalone agent instructions for Raspberry Pi and Dev Container setup |

`docs/architecture.md` and `docs/migration.md` are the user and contributor
reference for the current layout; keep them synchronized with changes.

## 3. Image configuration

`docker/Dockerfile.ide` copies versioned configs into `/opt/devbox-config` and
links them in `$HOME` for the `dev` user:

| Image path | User path |
| --- | --- |
| `/opt/devbox-config/zshrc`, `tmux.conf` | `~/.zshrc`, `~/.tmux.conf` |
| `/opt/devbox-config/nvim/` | `~/.config/nvim` |
| `/opt/devbox-config/lazygit/config.yml` | `~/.config/lazygit/config.yml` |
| `/opt/devbox-config/aichat/` | `~/.config/aichat/` |
| `/opt/devbox-config/ai-actions/` | `/usr/local/bin/busyport-ai` and action registry |

Notes copies `configs/neovim-notes/` directly into the `dev` user's Neovim
config. `DEVBOX_CONTAINER=1` guards host-only Zsh settings; source files in
`configs/zsh/` remain usable on macOS.

Build images from the repository root (append `ide`, `notes` or `rust` for one profile):

```sh
docker buildx bake -f docker/docker-bake.hcl --load
```

### Devcontainer metadata

The `devcontainer.metadata` label on IDE and Rust images carries everything a
project cannot declare once: `remoteUser: dev`, profile mounts (state volumes
and `/var/run/docker.sock`), `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` and
`postStartCommand: devbox-agent-relay start; onstart --no-shell`.
`docker run` ignores labels, so the manual direct-Docker example in
`docs/remote.md` declares the same mounts by hand.

## 4. Editors and bootstrap

- Images export `EDITOR=nvim VISUAL=nvim`; `onstart.sh` ensures
  `git config --global core.editor nvim`. `configs/lazygit/config.yml` uses
  `os.editPreset: nvim-remote` so `e` opens in the parent Neovim when `$NVIM`
  is set and otherwise in the terminal. Repo-specific `.git/lazygit.yml` and
  `.lazygit.yml` overlays take precedence.
- `docker/entrypoints/onstart.sh` fixes permission on state volumes, reinforces
  the Supermaven state path, seeds GitHub's host key, detects the forwarded
  agent (with relay retry), mirrors the Docker socket GID and sets the shell
  and Git editor. `onstart --no-shell` skips the interactive shell.
- Notes uses `/usr/local/bin/notes-entrypoint`. `busygo note` opens Zsh in
  `/notes`; run `nvim` there to start Neovim.
- BusyGo runs on the host and uses the Docker CLI. It validates host paths
  before stopping an existing container and serializes mutations through
  `~/.config/devbox/busygo.lock`. Replacement keeps a named backup until the
  new container starts; it cannot roll back writes to mounts.

## 5. Testing and releases

- Local checks are documented in `CONTRIBUTING.md`: `cargo fmt --check`,
  Clippy, `cargo test --locked` for both `cli/` and `ai/actions/`, and ShellCheck.
  For BusyGo, `cargo test` calls `test_contract.py`, `test_workspaces.py`
  (Python 3) and `test-busygo-uninstall.sh` (Bash) in `tests/busygo/`.
  These suites use a fake Docker client and never touch real Docker resources.
- `tests/busygo/ide.sh` and the note/rust integration scripts are only for
  disposable Linux Docker runners (CI builds the images there). Never run them
  against a personal Docker environment.
- Weekly refreshes (Monday 03:17 UTC) update only floating image tags after
  tests on both architectures. Manual refreshes default to testing untagged
  GHCR candidates. Release and refresh runs share a concurrency group.
  Only a manual CI run on `dev/jfi` with the preview option enabled publishes
  `preview-ide`, `preview-notes` and `preview-rust`.
- CI runs on changes to `feat/busygo-rust` and `main`, pull requests and
  manual dispatch; it uploads 30-day binary artifacts and checks Linux
  AMD64/ARM64 images. `release.yml` runs only on stable `v*` tags whose
  `cli/Cargo.toml` version matches and whose commit is on `main`, then
  publishes images and creates a GitHub release draft with the three archives,
  `SHA256SUMS` and `install.sh`. Maintainers copy the matching changelog entry
  into the notes, review and publish the draft manually. Do not create a
  release tag without explicit maintainer approval.

## 6. Common commands

User documentation is the source of truth for BusyGo usage (`README.md`,
`docs/`). For contributors, run Rust commands with
`--manifest-path cli/Cargo.toml`; build images from the repository root with
`docker buildx bake -f docker/docker-bake.hcl --load`. For image tests use the exact commands in
`CONTRIBUTING.md`. Keep secrets in `~/.config/devbox/.ai.env` (mode 600) and
out of Git and logs.
