<div align="center">

<img src="assets/img/logo.png?v=2" width="250" alt="Busyport logo">

# Busyport | IDE

</div>

Busyport is a development image for **amd64 and arm64**. It includes Neovim
with LazyVim, tmux, zsh, Lazygit, OpenCode and the Docker CLI with Compose and
Buildx. The image includes the editor and shell configs, so you can start
without an SSH key.

This image is designed to provide a comfortable, modern and lightweight dev environment that you can easily install on anything you can think of.

- **One container per project:** [set up a dev container](#quickstart).
- **One container for all your projects:** [use BusyGo](#busygo-macos-and-linux).
- **Remote Linux host:** [run Docker directly](#vps--raspberry-pi).

## Quickstart

Start Docker and install the Dev Container CLI with `npm install -g @devcontainers/cli`.
In your project, create `.devcontainer/devcontainer.json`:

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest"
}
```

From the project root, start the container and open a shell:

```bash
devcontainer up --workspace-folder .
devcontainer exec --workspace-folder . zsh
```

You can also open the project in VS Code and select **Dev Containers: Reopen in Container**.

The image's `devcontainer.metadata` starts the SSH relay and runs `onstart`
as `dev`. Two Docker volumes persist across rebuilds and are shared by projects:
`devbox-home` for tool state (`~/.local`) and `devbox-docker` for registry
credentials (`~/.docker`).

**Docker access:** the image requires `/var/run/docker.sock` and mounts it
automatically. This gives the container root-equivalent access to the host
Docker daemon. A project's `devcontainer.json` cannot remove this mount.

## Optional: AI API keys with `.ai.env`

To reuse the same keys across projects, create a file **on your host**:

```bash
mkdir -p ~/.config/devbox
touch ~/.config/devbox/.ai.env
chmod 600 ~/.config/devbox/.ai.env
```

Edit `~/.config/devbox/.ai.env`. Use one line per key, without quotes, and
omit providers you don't use:

```dotenv
DEEPSEEK_API_KEY=your-deepseek-key
OPENAI_API_KEY=your-openai-key
```

Add `runArgs` to each project's `.devcontainer/devcontainer.json`:

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"]
}
```

Anyone starting this configuration needs the file, even if it's empty.
The keys stay outside Git and the image, but `docker inspect` can show them.
After editing the file, [recreate the container](#updating-the-image).

AIChat, [Busyport AI Actions](aichat/README.md), GitcommitAI and changelog
rewrites use `DEEPSEEK_API_KEY`. For OpenCode V2, run `opencode --standalone`
to use the container environment or follow the
[shared service setup](https://opencode.ai/docs/cli/providers#environment).

**Working on Busyport itself?** This repository's dev container creates
`.ai.env` in the project root from [`.ai.env.example`](.ai.env.example) if
missing. Edit that local file instead. Git and Docker builds ignore it.

## Optional: Git identity with `.ai.env`

Add these lines to the same file to set the author for Git and Lazygit:

```dotenv
GIT_USER_NAME=Your Name
GIT_USER_EMAIL=you@example.com
```

On startup, Busyport saves these values in `devbox-home`. Removing the lines
later leaves the saved identity in place. Local Git settings take precedence.

## SSH agent forwarding

Run `ssh-add -l` on the host first. It should list the keys you want to use.
Forwarding lets Git use the host agent without copying private keys into the
container. Choose the socket for your platform.

### macOS with Docker Desktop

This complete `.devcontainer/devcontainer.json` combines the shared `.ai.env`
file with [Docker Desktop's built-in SSH forwarding](https://docs.docker.com/desktop/features/networking/networking-how-tos/#ssh-agent-forwarding).
For SSH alone, remove the `runArgs` line.

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"],
  "mounts": [
    "source=/run/host-services/ssh-auth.sock,target=/ssh-agent,type=bind"
  ]
}
```

If Docker Desktop doesn't expose your keys (for example, with Bitwarden),
remove the SSH mount and set up the
[host-side Busyport relay](.opencode/devbox-install-agents.md#7-appendix--ssh-agent-in-detail).
The dev container connects to `host.docker.internal:4242` by default.

### Native Linux

With native Docker, mount the host agent socket directly:

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"],
  "mounts": [
    "source=${localEnv:SSH_AUTH_SOCK},target=/ssh-agent,type=bind"
  ]
}
```

Busyport links `/ssh-agent` to `/tmp/ssh-agent.sock` when the `dev` user can
reach the agent. If the mount fails, check that `SSH_AUTH_SOCK` is set in
the shell running `devcontainer up`.

### Verify the setup

After changing mounts or `.ai.env`, run these commands from the project root
on the host. The DeepSeek check prints only whether the key is set.

```bash
devcontainer up --workspace-folder . --remove-existing-container
devcontainer exec --workspace-folder . ssh-add -l
devcontainer exec --workspace-folder . sh -c 'test -n "$DEEPSEEK_API_KEY" && echo "DeepSeek key set" || echo "DeepSeek key missing"'
```

If the keys differ from the host's list, run
`devcontainer exec --workspace-folder . devbox-agent-relay doctor`.

## Updating the image

Pull the latest image, then recreate the dev container. Skip the pull if you
only changed `.ai.env` or `devcontainer.json`.

```bash
docker pull ghcr.io/busymoood/docker-ide:latest
devcontainer up --workspace-folder . --remove-existing-container
devcontainer exec --workspace-folder . zsh
```

## BusyGo (macOS and Linux)

With Docker running and `flock` installed (`brew install flock` on macOS,
`util-linux` on Linux), run:

```bash
curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
busygo start
busygo shell
```

Choose your projects directory when prompted. BusyGo mounts it at `/workspace`
in a persistent container. See the [BusyGo guide](script/README.md) for its
`.ai.env` location, SSH forwarding and updates.

### BusyGo Rust

Run `busygo rust` to open a separate IDE container in `/workspace`. It uses
your usual projects directory unless you set `DEVBOX_RUST_WORKSPACE`.
The `:rust` image includes stable Rust, Cargo, rust-analyzer, rust-src,
rustfmt and Clippy. To try it inside the container:

```bash
cargo new hello
cd hello
nvim src/main.rs
```

For a per-project Dev Container use
`{ "image": "ghcr.io/busymoood/docker-ide:rust" }`. Both launch methods give
the IDE access to the host Docker socket. See the [Rust guide](script/README.md#busygo-rust)
for toolchain updates and persistent caches.

### BusyGo Note

Run `busygo note` on the host. Enter the absolute path of your existing notes
repository on first use. BusyGo opens Zsh in `/notes` in a separate container.
Run `nvim` and press `Space nf` to open a note or `Space nn` to create one.

The `:notes` image includes Neovim with Obsidian navigation, relative line numbers
and a distraction-free writing mode, plus Git, Zsh and tmux. Press `Space`
and pause to see the shortcuts. Your Markdown files stay on the host. See the
[notes guide](script/README.md#busygo-note) for shortcuts and configuration.

## VPS / Raspberry Pi

Use the same image on a Linux VPS or a 64-bit Raspberry Pi. For SSH forwarding,
connect from your laptop with `ssh -A user@host`, then run the steps below
on the remote host.

### 1. Host prerequisites

Install Docker if needed. To use it without `sudo`, join the `docker` group
and start a new shell:

```bash
sudo usermod -aG docker "$USER"
newgrp docker
docker info
```

### 2. Pull the image

```bash
docker pull ghcr.io/busymoood/docker-ide:latest
```

### 3. Run the container with your projects mounted

`docker run` ignores dev container metadata, so declare the mounts explicitly.
Remove the two SSH lines if you don't use an agent. To load keys, add
`--env-file "$HOME/.config/devbox/.ai.env"` before the image name.

```bash
mkdir -p "$HOME/workspaces"
docker run -d --name devbox \
  -v devbox-home:/home/dev/.local \
  -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v "$HOME/workspaces:/workspace" \
  -v "$SSH_AUTH_SOCK:/ssh-agent" \
  -e SSH_AUTH_SOCK=/ssh-agent \
  ghcr.io/busymoood/docker-ide:latest sleep infinity

docker exec -it devbox zsh
```

An agent forwarded with `ssh -A` lasts only for that SSH session. If the
socket path changes after reconnecting, recreate the container to bind it.

To update, pull the image again, run `docker rm -f devbox` and repeat step 3.
The workspace and named volumes survive recreation.

## Editor settings

**Rust:** Only the `:rust` image enables LazyVim's Rust extra (`DEVBOX_RUST=1`).
The extra loads `crates.nvim` when you open `Cargo.toml`.
It shows available updates from crates.io. Place the cursor on a dependency
and press `<leader>ca` to see available actions. In `.rs` files, `rustaceanvim`
manages `rust-analyzer` and provides `:RustLsp runnables` for running targets.
The `:rust` image includes `rust-analyzer`. On the standard image,
install Rust and `rust-analyzer` in your project environment. Neovim prefers
the rustup shim in `CARGO_HOME/bin` to respect `rust-toolchain.toml`.

### Optional: Obsidian vault with `.ai.env`

In this repository's `.ai.env`, set `OBSIDIAN_VAULT_HOST_PATH` to the absolute
path of your vault on the host. Make sure Docker Desktop can access it, then run:

```bash
bash .devcontainer/up.sh --remove-existing-container
```

The launcher mounts the vault at `/home/dev/obsidian-vault`. Leave
`OBSIDIAN_VAULT_PATH` unset or set it to that container path. In Neovim,
use `:Obsidian quick_switch` to open a note.
