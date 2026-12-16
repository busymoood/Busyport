<div align="center">

<img src="assets/img/logo.png?v=2" width="250" alt="logo">

# Busyport | IDE

</div>

A docker image I can deploy everywhere, containing everything I need — and nothing I don't.

An all-in-one Docker image (**NeoVim + LazyVim**, **tmux**, **zsh**, **LazyGit**, **OpenCode**, **Docker CLI + compose/buildx**…), built for **amd64 + arm64** and published automatically to **GHCR** by CI.

Personal configs (**zsh**, **tmux**, **NeoVim/LazyVim**, **lazygit**) are **baked into the image**: no network clone at startup, even without an SSH agent.

The devcontainer wiring (state volumes, host Docker socket, `SSH_AUTH_SOCK`, bootstrap) is baked into the image's `devcontainer.metadata` label: a project only needs a one-line `.devcontainer/devcontainer.json`.

## Quickstart

### BusyGo (macOS and Linux)

With Docker running and `flock` installed (`brew install flock` on macOS,
`util-linux` on Linux), run:

```bash
curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
busygo start
busygo shell
```

Choose your projects directory when prompted. BusyGo mounts it at `/workspace`
in a persistent container. See [BusyGo setup](script/README.md) for configuration
and SSH forwarding. For a per-project dev container, follow the steps below.

### 1. `.devcontainer/devcontainer.json`

The image is **self-describing**: its `devcontainer.metadata` label already
declares the state volumes, the host Docker socket, `SSH_AUTH_SOCK` and the
bootstrap (`postStartCommand`). The devcontainer CLI, VS Code and JetBrains merge
that label with the project file, which shrinks to one line:

```jsonc
// .devcontainer/devcontainer.json
{
  "image": "ghcr.io/busymoood/docker-ide:latest" // or :latest — see "Updating the image"
}
```

What the label provides:

| Property | Value |
| --- | --- |
| `remoteUser` | `dev` |
| `mounts` | `devbox-home` → `/home/dev/.local` (tool state), `devbox-docker` → `/home/dev/.docker` (registry credentials), `/var/run/docker.sock` → host daemon |
| `containerEnv` | `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` |
| `postStartCommand` | `devbox-agent-relay start; onstart --no-shell` |

⚠️ The Docker socket bind is **part of the image**: anyone using this image from
a dev container gets root-equivalent access to the host daemon. Mounts are merged
by the spec, never subtracted, so a project cannot opt out — use a different
image if that is not acceptable.

Inspect the declaration at any time:

```bash
docker image inspect ghcr.io/busymoood/docker-ide:latest\
  --format '{{index .Config.Labels "devcontainer.metadata"}}' | jq
```

Two things are deliberately **not** baked in (not universal), so add them only
if you need them:

```jsonc
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  // Only if you want /workspace instead of the default /workspaces/<repo>
  "workspaceMount": "source=${localWorkspaceFolder},target=/workspace,type=bind",
  "workspaceFolder": "/workspace",
  // Native Linux only (no Docker Desktop → no TCP relay): forward the host
  // agent; devbox-agent-relay links it to the label's SSH_AUTH_SOCK socket.
  "mounts": ["source=${localEnv:SSH_AUTH_SOCK},target=/ssh-agent,type=bind"]
}
```

### 2. Start

```bash
npm install -g @devcontainers/cli                       # if the CLI is not installed yet
devcontainer up --workspace-folder .
docker exec -it <container-name> zsh                    # enter the container
```

`onstart` (the image entrypoint, run again by `postStartCommand`) prepares the
state volumes, checks the SSH agent, aligns the Docker socket GID and sets the
git editor. Configs are already present in the image.

## Optional: AI API keys with `.ai.env`

**This repository's dev container** reads `.ai.env` from the repository root.
You can create it before launching. If it's missing, the dev container copies
[`.ai.env.example`](.ai.env.example) without overwriting an existing file.
`.ai.env` is ignored by Git and excluded from the Docker build context.
To enable DeepSeek, set `DEEPSEEK_API_KEY` in `.ai.env` without quotes. If the
container already exists, recreate it to load the file:

```bash
devcontainer up --workspace-folder . --remove-existing-container
```

**For other projects or plain Docker**, create `~/.config/devbox/.ai.env` on
the machine that runs the Docker CLI. Keep it outside your repository and
restrict access with
`chmod 600 ~/.config/devbox/.ai.env`. Replace the placeholders and omit any
provider you don't use:

```dotenv
DEEPSEEK_API_KEY=your-deepseek-key
OPENAI_API_KEY=your-openai-key
```

**Other dev containers:** add `runArgs` to `.devcontainer/devcontainer.json`, keeping
any existing settings:

```jsonc
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"]
}
```

**Plain Docker:** add `--env-file "$HOME/.config/devbox/.ai.env"` before the
image name in your `docker run` command.

Both methods make the keys available inside the container, including in
`docker exec` sessions. Recreate the container to pick up changes to the file.
The keys stay out of the image, but anyone with access to `docker inspect` on
the container can read them.

- **AIChat, Busyport AI Actions, GitcommitAI and changelog rewrites** use
  `DEEPSEEK_API_KEY` with the bundled configuration. See the
  [AI Actions guide](aichat/README.md) for the `busyport-ai` CLI and
  Neovim's `<leader>aa` picker.
- **OpenCode V2** can use the provider variables from the container environment
  when launched with `opencode --standalone`. If you use the shared service,
  see [OpenCode's environment setup](https://opencode.ai/docs/cli/providers#environment).
  Each container has its own service registration; saved accounts and sessions
  still persist in `devbox-home` by default.

For Rust navigation in Neovim, Busyport uses `rust-analyzer` if it is already
available. It prefers the rustup shim from `CARGO_HOME/bin`, so `gd` follows the
toolchain selected by the project's `rust-toolchain.toml`. Busyport does not
install Rust or rust-analyzer.

## Optional: Git identity with `.ai.env`

Add your name and email to the same `.ai.env` file, without quotes:

```dotenv
GIT_USER_NAME=Your Name
GIT_USER_EMAIL=you@example.com
```

When the container starts, `onstart` applies the values you supply to Git's
global configuration. Git and Lazygit both use it. The configuration is saved
at `/home/dev/.local/gitconfig` in `devbox-home`, so omitting a variable later
leaves its saved value in place. A repository's local Git configuration can
still override the global identity.

Recreate the container to load changes to `.ai.env`. To check the saved values
from inside the container, run `git config --global user.name` and
`git config --global user.email`.

## Optional: Obsidian vault with `.ai.env`

In this repository's `.ai.env`, set the absolute path to the vault **on the
Docker host**, without quotes.

The launcher binds the folder to `/home/dev/obsidian-vault`, the default path
for `obsidian.nvim`. In Neovim, use `:Obsidian quick_switch` to open a note.
If `OBSIDIAN_VAULT_PATH` is already set in `.ai.env`, remove it or set it to
`/home/dev/obsidian-vault`.

The mount is optional. For an existing container, run
`bash .devcontainer/up.sh --remove-existing-container` after adding, changing,
or removing the setting. The folder must also be accessible to Docker Desktop
if you use it.

## VPS / Raspberry Pi

On any SSH host (VPS, RPi 4/5 **64-bit**), the image runs as a long-lived container that you enter with `docker exec`. The image is multi-arch (amd64 + arm64), so the **same tag** works everywhere — verify with `docker image inspect ... --format '{{.Architecture}}'`.

### 1. Host prerequisites

```bash
# Docker
curl -fsSL https://get.docker.com | sh
# or: apt update && apt install -y docker.io docker-compose-plugin
```

**Allow your user to run Docker (no `sudo`).** The Docker socket `/var/run/docker.sock` belongs to `root:docker`. Until your user is in the `docker` group, every command fails with:

Add the user once, right after installing Docker:

```bash
sudo usermod -aG docker $USER     # e.g. sudo usermod -aG docker jfi
getent group docker              # your user must appear in the member list
```

⚠️ **This is not active in the current shell.** Group membership is read when the login session starts, so `usermod` alone is not enough — you must start a fresh session:

```bash
newgrp docker        # quick: new shell with the docker group active
```

**Quick setup with BusyGo.** Use [`busygo.sh`](script/README.md) to start,
enter, and update the devbox on a 64-bit Raspberry Pi or Linux VPS. The guide
shows how to download the script with `curl` and run it without cloning this
repository.

### 2. Pull the image

```bash
docker pull ghcr.io/busymoood/docker-ide:latest
```

### 3. Run the container with your projects mounted

To supply AI API keys, see [Optional: AI API keys with `.ai.env`](#optional-ai-api-keys-with-aienv).

From your laptop, connect **with agent forwarding** so no private key is ever copied to the server:

```bash
mkdir -p /opt/devbox/workspaces

docker run -d --name devbox \
  -v devbox-home:/home/dev/.local \
  -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v /opt/devbox/workspaces:/workspace \
  -v <your-projects-home>:/host-home \
  --env-file "$HOME/<path-to>/.ai.env" \
  -v "$SSH_AUTH_SOCK:/ssh-agent" \
  -e SSH_AUTH_SOCK=/ssh-agent \
  ghcr.io/busymoood/docker-ide:latest \
  sleep infinity

docker exec -it devbox zsh
```


| Path in container | Source on the host | Purpose |
| --- | --- | --- |
| `/workspace` | `/opt/devbox/workspaces` | your projects (read/write) |
| `/host-home` | `<your-projects-home>` | host files |
| `/home/dev/.local` | `devbox-home` volume | LazyVim/Mason state, kept across recreations |
| `/home/dev/.docker` | `devbox-docker` volume | `docker login` credentials, kept across recreations |
| `/var/run/docker.sock` | host Docker socket | Docker CLI controls the host daemon |
| `/ssh-agent` | `$SSH_AUTH_SOCK` via `ssh -A` | `git push` uses your local agent |

Useful shortcut (created inside the bind mount, so it survives recreations):

```bash
docker exec -it devbox zsh -lc 'ln -sfn /host-home /workspace/vps-home'
# then: cd /workspace/vps-home && nvim . && lazygit
```

### 4. Update on a `docker run` host

A mount cannot be added to an existing container: remove and recreate it. The volume and bind mounts are preserved.

```bash
docker pull ghcr.io/busymoood/docker-ide:v1.0.0
docker stop devbox && docker rename devbox devbox-old   # keep a fallback
# re-run the exact same `docker run` command from step 3
docker exec -it devbox zsh -lc 'nvim --version | head -1'
docker rm -f devbox-old
```

## Updating the image

```bash
# explicit re-pull, otherwise the stale local image is reused
docker pull ghcr.io/busymoood/docker-ide:latest
devcontainer up --workspace-folder . --remove-existing-container
```

Then enter the recreated container: `docker exec -it <container-name> zsh`.

Check what the tooling actually merged (label + project file):

```bash
devcontainer up --workspace-folder . --include-merged-configuration \
  | jq '.mergedConfiguration | {mounts, containerEnv, postStartCommands, remoteUser}'
```
