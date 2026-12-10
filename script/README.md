# BusyGo

`busygo.sh` runs the Busyport devbox as a long-lived Docker container named
`devbox`. Run the commands below on your Linux host (amd64 or arm64, including a
Raspberry Pi with a 64-bit OS). You need `curl`, Bash, `flock` (from
`util-linux`), and [Docker access without `sudo`](../README.md#1-host-prerequisites).

## Download

```bash
mkdir -p "$HOME/.local/bin"
curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/busygo.sh \
  -o "$HOME/.local/bin/busygo" &&
chmod +x "$HOME/.local/bin/busygo"
```

Run `"$HOME/.local/bin/busygo" help` to verify the download. Repeat the download
to update the script itself.

## Start the devbox

This example puts the workspace and configuration under your home directory:

```bash
mkdir -p "$HOME/.config/devbox" "$HOME/devbox/workspaces"
touch "$HOME/.config/devbox/.ai.env"
chmod 600 "$HOME/.config/devbox/.ai.env"

export DEVBOX_WORKSPACE="$HOME/devbox/workspaces"
export DEVBOX_HOST_HOME="$HOME"
export DEVBOX_ENV_FILE="$HOME/.config/devbox/.ai.env"
```

Before running `start`, you can edit `~/.config/devbox/.ai.env` on the host
to set your [Git commit identity](../README.md#optional-git-identity-with-aienv)
and pass [AI provider API keys](../README.md#optional-ai-api-keys-with-aienv)
into the container. Every setting is optional, so the file can be empty.

```bash
GIT_USER_NAME=Your_Name
GIT_USER_EMAIL=you@example.com

# DeepSeek key for the bundled AIChat and GitcommitAI commands
DEEPSEEK_API_KEY=your-deepseek-key

# Example of another provider key, for tools configured to use OpenAI
OPENAI_API_KEY=your-openai-key

# Note taking application path (obsidian)
# This obsidian vault path must be accessible through the
# devbox container and so, moutned in the workspace
OBSIDIAN_VAULT_PATH=/host-home/obsidian-vault
```

Then you can start the devbox and open a shell:

```bash
"$HOME/.local/bin/busygo" start
"$HOME/.local/bin/busygo" status
"$HOME/.local/bin/busygo" shell
```

The first `start` uses `ghcr.io/busymoood/docker-ide:latest` and pulls it if
it isn't already available locally. `shell` opens Zsh in `/workspace`;
use `shell bash` to open Bash instead. The environment file must be readable
when the container is created. If you edit it later, run
`"$HOME/.local/bin/busygo" recreate` to load the new values.

Add the three `export` lines to your host shell's startup file to reuse the
same paths in future sessions, especially when replacing the container.

| Variable | Script default | Purpose |
| --- | --- | --- |
| `DEVBOX_WORKSPACE` | `/opt/devbox/workspaces` | Host directory mounted at `/workspace` |
| `DEVBOX_HOST_HOME` | `/home/ubuntu` | Host directory mounted read-write at `/host-home`; choose the directory you want to expose |
| `DEVBOX_ENV_FILE` | `$HOME/Projects/.ai.env` | File passed to Docker as `--env-file` |

## Manage the container

The table lists arguments to `"$HOME/.local/bin/busygo"`.

| Arguments | Effect |
| --- | --- |
| `start`, `stop`, `restart` | Start, stop, or restart the container. `restart` keeps its existing settings. |
| `status` | Show the container's image and status. |
| `shell [command]` | Open Zsh or run a command with its arguments in `/workspace`. |
| `logs -f --tail 100` | Follow the logs, starting with the last 100 lines. |
| `update` | Pull the current tag and replace the container if the image changed. |
| `switch TAG` | Pull and switch to another image tag, such as `latest`. |
| `recreate` | Recreate the container with its current image to reload `.ai.env` or mount the current SSH agent socket. |

To forward your SSH agent, connect to the host with `ssh -A` and run `start`
when creating the container for the first time, or `recreate` from that
session if it already exists. BusyGo forwards the agent when `SSH_AUTH_SOCK`
points to an accessible socket.

Replacing the container preserves the bind-mounted directories, the
`devbox-local` tool state volume, and the `devbox-docker` registry credentials
volume. Changes outside these mounts are lost. The
[manual Docker setup](../README.md#3-run-the-container-with-your-projects-mounted)
uses `devbox-home` for tool state, so that state is not shared with BusyGo
when it creates or replaces the container.
