# Architecture of a Portable Devbox

This repository builds **ghcr.io/busymoood/docker-ide** (public package name,
kept after the repository was renamed `dotfiles-docker`): a multi-arch
(linux/amd64 + linux/arm64) development image based on Ubuntu 24.04, with zsh,
tmux, NeoVim/LazyVim, lazygit, ripgrep, fd, fzf, OpenCode and the Docker CLI
(compose/buildx plugins; no daemon — Docker-outside-of-Docker).

## 1. Architecture overview

Everything needed to work is self-contained in the image; nothing is cloned or
downloaded at container startup.

- **Image = binaries + configs + devcontainer wiring.** Tools are installed at
  build time. Personal configs are versioned in this repository and baked into
  the image, then symlinked into the `dev` user's `$HOME`. The `devcontainer.metadata`
  label (see §3) carries the mounts/env/bootstrap, so a consuming project needs
  a one-line `devcontainer.json`.
- **State volume = runtime state.** `~/.local` is a named Docker volume
  (`devbox-home`) for LazyVim/Mason and other tool state that must survive
  container recreation. An anonymous image volume at `~/.local/state/opencode`
  keeps the OpenCode service registration private to each container; sessions
  under `~/.local/share/opencode` stay in `devbox-home`.
- **SSH agent forwarding = authentication.** No private key is ever stored in
  the image or the container: the host's agent socket is forwarded (or relayed
  over TCP on Docker Desktop).
- **Docker socket = Docker-outside-of-Docker (DooD).** The image ships the CLI
  (+ compose/buildx plugins) only; no `dockerd` runs in the container. The host
  socket is bind-mounted and `onstart.sh` mirrors its GID so `dev` can use it
  without sudo. Containers created from the devbox are siblings on the host.
- **Docker credentials volume = runtime state.** `~/.docker` is a named volume
  (`devbox-docker`) holding `config.json` from `docker login`. The CLI plugins
  live in the system plugin dir, so they are not shadowed by this volume.

## 2. Repository layout

| Path | Role |
| --- | --- |
| `Dockerfile` | Installs the tools, bakes the configs, creates the symlinks |
| `zshrc/zshrc`, `zshrc/tmux.conf` | Zsh and tmux configs (also used on macOS) |
| `neovim/` | LazyVim configuration |
| `lazygit/config.yml` | Global lazygit config (nvim as editor) |
| `onstart.sh` | Image entrypoint / bootstrap, also usable as `onstart --no-shell` |
| `devbox-agent-relay` | Recreates the host SSH agent socket from a TCP relay |
| `.devcontainer/devcontainer.json` | Dogfooding sample: a one-line config relying on the image label |
| `.github/workflows/ci.yml` | Buildx + publish to GHCR (amd64 + arm64) on push to `main` only (tags `main` + `latest`); other branches are published only via manual `workflow_dispatch` (tag = branch name); the last step asserts the `devcontainer.metadata` label |
| `.opencode/AGENTS.md` | Project instructions (loaded explicitly via `.opencode/opencode.jsonc`) |
| `.opencode/devbox-install-agents.md` | Runbook to copy into other repositories' `.opencode/` for agent-driven devcontainer setup |

The `devbox-home` / `devbox-docker` volumes and the `/var/run/docker.sock` bind
mount are declared in the image's `devcontainer.metadata` label (single source of
truth) **and** in the `docker run` snippets of `README.md` (`docker run` ignores
labels).

## 3. How configs are installed

`Dockerfile` copies the config folders into `/opt/devbox-config` and creates
symlinks in `$HOME`:

| In the image | Symlink in `$HOME` |
| --- | --- |
| `/opt/devbox-config/zshrc` | `~/.zshrc` |
| `/opt/devbox-config/tmux.conf` | `~/.tmux.conf` |
| `/opt/devbox-config/nvim/` | `~/.config/nvim` |
| `/opt/devbox-config/lazygit/config.yml` | `~/.config/lazygit/config.yml` |

`/opt/devbox-config` stays in an image layer and is never overwritten by the
`~/.local` volume. The zsh copy is baked as-is; host-only settings are guarded
by `DEVBOX_CONTAINER=1` (set in the image), so the source files in `zshrc/`
remain usable on macOS.

`~/.docker` is deliberately **not** a config symlink: it is the `devbox-docker`
volume holding `config.json` from `docker login`. The compose/buildx plugins are
installed in the system CLI-plugin directory, so the volume does not hide them.

To change a config: edit the file here, push to `main`; CI rebuilds and
republishes the image. On each machine, pull the image and recreate the
container. LazyVim plugins are installed at runtime into the `devbox-home`
volume and update independently of the image.

### Devcontainer metadata (image label)

Everything a dev container needs beyond `image` and the workspace location is
baked into the `devcontainer.metadata` label (Dockerfile, after the `usermod`
block):

| Property | Value |
| --- | --- |
| `remoteUser` | `dev` |
| `mounts` | `devbox-home` → `~/.local`, `devbox-docker` → `~/.docker`, `/var/run/docker.sock` → host daemon |
| `containerEnv.SSH_AUTH_SOCK` | `/tmp/ssh-agent.sock` |
| `postStartCommand` | `devbox-agent-relay start; onstart --no-shell` |

Rules:

- Anything every consumer must have (mount, env var, bootstrap step) goes in
  this label, never in the README snippets. A project's `devcontainer.json` only
  lists what cannot be tagged: `image`, `name`, `workspaceMount`,
  `workspaceFolder`.
- The official `ubuntu:24.04` base provides no Dev Containers metadata. The
  Dockerfile defines the full label on one line and installs its own `dev`
  user (UID/GID 1000), `sudo` and Oh My Zsh.
- The host Docker socket bind is part of the label. Docker refuses a bind whose
  source does not exist, so a dev container from this image requires
  `/var/run/docker.sock`; and since merges only add mounts, a project cannot opt
  out. That is a documented, deliberate choice.
- `docker run` ignores labels: VPS/RPi users still declare the same mounts
  manually (see §6).
- CI asserts the label is present and parseable after pushing.

## 4. Editors

- The image exports `EDITOR=nvim VISUAL=nvim`, and `onstart.sh` sets
  `git config --global core.editor nvim`. This is what lazygit uses for commit
  messages (`C` / `R`) and what Git uses for `git commit`.
- `lazygit/config.yml` sets `os.editPreset: nvim-remote` for file editing
  (`e`). In a plain terminal, nvim runs in the same terminal and lazygit
  resumes after `:q`; when `$NVIM` is set (Neovim `:terminal` / floating
  terminal), the file opens in the parent Neovim instance.
- Repo-specific lazygit overrides remain possible via `.git/lazygit.yml` or
  `.lazygit.yml` in a project; they take precedence over the global config.

## 5. Container bootstrap (`onstart.sh`)

Runs at every start (entrypoint, or `onstart --no-shell` from
`postStartCommand`):

1. Fix permissions on the `~/.local` and `~/.docker` volumes and persist the
   Supermaven state.
2. Add github.com to `~/.ssh/known_hosts`.
3. Detect the forwarded SSH agent (with optional TCP relay retry):
   `devbox-agent-relay` also links a host socket mounted at `/ssh-agent`
   (native Linux dev containers) to the label's `/tmp/ssh-agent.sock`.
4. Mirror the Docker socket's GID into `/etc/group` and add `dev`, so the CLI
   can reach the host daemon without sudo. Warn (never fail) if unmounted.
5. Ensure `core.editor = nvim`.
6. Set zsh as the default shell.
7. Start the interactive session (or just exit with `--no-shell`).

## 6. Usage

Dev container — the image label provides everything, so the project file is:

```jsonc
{ "image": "ghcr.io/busymoood/docker-ide:main" }
```

```bash
devcontainer up --workspace-folder .
docker exec -it <container> zsh
```

The Docker socket is mounted by the label (root-equivalent on the host) and the
`devbox-docker` volume keeps registry credentials. Native Linux users add
`"mounts": ["source=${localEnv:SSH_AUTH_SOCK},target=/ssh-agent,type=bind"]` to
forward their agent.

VPS / Raspberry Pi (same multi-arch tag, mounts declared by hand because
`docker run` ignores labels):

```bash
docker run -d --name devbox \
  -v devbox-home:/home/dev/.local \
  -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v /opt/devbox/workspaces:/workspace \
  -v "$SSH_AUTH_SOCK:/ssh-agent" -e SSH_AUTH_SOCK=/ssh-agent \
  ghcr.io/busymoood/docker-ide:main sleep infinity
docker exec -it devbox zsh
```

Updating: `docker pull` the new tag, then recreate the container (a mount or
image change cannot be applied in place). The state volumes are preserved.
