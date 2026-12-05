<div align="center">

<img src="assets/img/logo.png" width="250" alt="logo">

<br/>

# Busyport

</div>

A docker image I can deploy everywhere, containing everything I need — and nothing I don't.

An all-in-one Docker image (**NeoVim + LazyVim**, **tmux**, **zsh**, **LazyGit**, **OpenCode**, **Docker CLI + compose/buildx**…), built for **amd64 + arm64** and published automatically to **GHCR** by CI.

Personal configs (**zsh**, **tmux**, **NeoVim/LazyVim**, **lazygit**) are **baked into the image**: no network clone at startup, even without an SSH agent.

The devcontainer wiring (state volumes, host Docker socket, `SSH_AUTH_SOCK`, bootstrap) is baked into the image's `devcontainer.metadata` label: a project only needs a one-line `.devcontainer/devcontainer.json`.

## Quickstart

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

## AI commit messages

The devbox ships [AIChat](https://github.com/sigoden/aichat) and
[gitcommitai.nvim](https://github.com/chmouel/gitcommitai.nvim). The
[AIChat configuration](aichat/config.yaml) selects DeepSeek Flash and the
[gitcommit role](aichat/roles/gitcommit.md) defines the commit message format.

In the devbox's zsh, enter your API key before starting Git, LazyGit, or Neovim
(including the parent Neovim if you open LazyGit in its terminal):

```zsh
read -rs 'DEEPSEEK_API_KEY?DeepSeek API key: ' && export DEEPSEEK_API_KEY
print
```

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

### 2. Pull the image

```bash
docker pull ghcr.io/busymoood/docker-ide:latest
```

### 3. Run the container with your projects mounted

From your laptop, connect **with agent forwarding** so no private key is ever copied to the server:

```bash
mkdir -p /opt/devbox/workspaces

docker run -d --name devbox \
  -v devbox-home:/home/dev/.local \
  -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v /opt/devbox/workspaces:/workspace \
  -v <your-projects-home>:/host-home \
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
