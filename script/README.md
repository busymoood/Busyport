# BusyGo

`busygo.sh` runs the Busyport devbox as a long-lived Docker container named
`devbox`. Install and configure it below, then follow the steps for
[Linux](#start-on-linux), [macOS with Docker Desktop](#start-on-macos), or
[WSL](#start-on-wsl).

## Install

Start Docker and install `flock` (`brew install flock` on macOS, `util-linux`
on Linux). Run this command or use `bash script/install.sh` from a checkout:

```bash
curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
busygo start
busygo shell
```

Add the `PATH` line to your shell profile if needed. The installer asks for
your projects directory (default `~/devbox/workspaces`). Without a terminal,
it accepts the default. It also creates `~/devbox/host-share` and an empty
`~/.config/devbox/.ai.env` with mode `600` if missing.

The three paths are saved in `~/.config/devbox/config` as `KEY=value` lines.
Use literal absolute paths without quotes, even for paths containing spaces.
Exported `DEVBOX_WORKSPACE`, `DEVBOX_HOST_HOME` and `DEVBOX_ENV_FILE` override
the file and supply the initial defaults. Rerunning the installer refreshes
BusyGo and keeps existing configuration and credentials. After changing paths
or `.ai.env`, run `busygo recreate` to apply them to an existing container.

## Manual download (optional)

```bash
mkdir -p "$HOME/.local/bin"
curl -fsSL https://raw.githubusercontent.com/busymoood/dotfiles-docker/main/script/busygo.sh \
  -o "$HOME/.local/bin/busygo" &&
chmod +x "$HOME/.local/bin/busygo"
```

Repeat the download to update the script itself.

## Configure the workspace manually

Choose the macOS or Linux directory that contains your projects as
`DEVBOX_WORKSPACE`. This example creates `~/devbox/workspaces` for projects and
`~/devbox/host-share` for any other folders you want to share with the container:

```bash
export DEVBOX_WORKSPACE="$HOME/devbox/workspaces"
export DEVBOX_HOST_HOME="$HOME/devbox/host-share"

mkdir -p "$DEVBOX_WORKSPACE" "$DEVBOX_HOST_HOME"
```

### Configure `.ai.env`

On Linux, create this file before starting the container; it can stay empty.
On macOS, you can skip this step if you have no variables to pass. To use the
same location on both platforms:

```bash
export DEVBOX_ENV_FILE="$HOME/.config/devbox/.ai.env"
mkdir -p "$(dirname "$DEVBOX_ENV_FILE")"
(umask 077; touch "$DEVBOX_ENV_FILE")
chmod 600 "$DEVBOX_ENV_FILE"
```

You can edit it to set your
[Git commit identity](../README.md#optional-git-identity-with-aienv) or pass
[AI provider API keys](../README.md#optional-ai-api-keys-with-aienv) into the
container. Use `busygo recreate` after editing it to load the new values.

```dotenv
GIT_USER_NAME=Your Name
GIT_USER_EMAIL=you@example.com

# DeepSeek key for the bundled AIChat and GitcommitAI commands
DEEPSEEK_API_KEY=your-deepseek-key

# Example of another provider key, for tools configured to use OpenAI
OPENAI_API_KEY=your-openai-key

# Optional: place the vault in $DEVBOX_HOST_HOME/obsidian-vault on the host
OBSIDIAN_VAULT_PATH=/host-home/obsidian-vault

# Optional: Docker Desktop on macOS or WSL with a host-side SSH relay running
# DEVBOX_SSH_RELAY=1
# SSH_AUTH_SOCK=/tmp/ssh-agent.sock
```

Uncomment the SSH relay lines only on hosts where you use that relay. They
configure the container; you do not need to export them on the host. The
`DEVBOX_SSH_AGENT` shortcut, on the other hand, is read by BusyGo from your
Mac's shell, so putting it in `.ai.env` has no effect on the launcher's choice
of socket.

For a manual setup without `~/.config/devbox/config`, add the `export` lines
you use to your host shell's startup file to reuse the
same paths in future sessions, especially when replacing the container. If you
set `DEVBOX_ENV_FILE` explicitly, it must point to a readable file. On macOS,
without an explicit path, BusyGo skips the default file if it is missing.

| Variable | Linux fallback without config | macOS fallback without config | Purpose |
| --- | --- | --- | --- |
| `DEVBOX_WORKSPACE` | `/opt/devbox/workspaces` | `~/devbox/workspaces` | Host directory mounted at `/workspace` |
| `DEVBOX_HOST_HOME` | `/home/ubuntu` | `~/devbox/host-share` | Host directory mounted read-write at `/host-home` |
| `DEVBOX_ENV_FILE` | `~/Projects/.ai.env` | `~/.config/devbox/.ai.env` | File passed to Docker as `--env-file` |

## Start on Linux

On Linux (amd64 or arm64, including a 64-bit Raspberry Pi), you need Bash,
`flock` (from `util-linux`), and
[Docker access without `sudo`](../README.md#1-host-prerequisites).

```bash
export PATH="$HOME/.local/bin:$PATH"
docker info
busygo help
busygo start
busygo status
busygo shell
```

To forward your SSH agent on a remote Linux host, connect to it with `ssh -A`
and run `busygo start` from that session when creating the container. If the
container already exists, use `busygo recreate`. BusyGo mounts the agent when
`SSH_AUTH_SOCK` points to an accessible socket.

On native Linux (including VPS, Raspberry Pi, and native Docker in WSL), leave
the relay lines in `.ai.env` commented out for the usual direct socket setup.
If you copy them from another machine, an accessible socket mounted by BusyGo
still takes precedence. Without a usable socket or a reachable relay, the
devbox still starts, but SSH agent forwarding is unavailable.

## Start on macOS

Open Docker Desktop and make sure it can access the host directories you
want to mount. BusyGo creates the workspace and host-share directories on
macOS if needed. BusyGo works with the Bash included in macOS, even if your
usual shell is Zsh. You can run `brew install bash` if you want a newer Bash,
but BusyGo only requires `flock` from Homebrew:

```bash
docker info
brew install flock
export PATH="$HOME/.local/bin:$PATH"
busygo help
busygo start
busygo status
busygo shell
```

### SSH agent forwarding on macOS

Choose the mode for your agent:

| Your agent | BusyGo setting |
| --- | --- |
| The standard macOS SSH agent, with keys exposed by [Docker Desktop's built-in forwarding](https://docs.docker.com/desktop/features/networking/networking-how-tos/#ssh-agent-forwarding) | `export DEVBOX_SSH_AGENT=1` |
| Bitwarden or another custom agent whose keys Docker Desktop does not expose | Use the Busyport relay below. Choose either the `.ai.env` settings or `export DEVBOX_SSH_AGENT=relay`. |

Use `busygo start` on first setup or `busygo recreate` to change the mode for an
existing container. Check the result with `busygo shell ssh-add -l`.

#### Bitwarden via the Busyport relay

Check that `ssh-add -l` on your Mac lists your Bitwarden keys and that the
[host-side Busyport relay](../.opencode/devbox-install-agents.md#7-appendix--ssh-agent-in-detail)
is running (default port `4242`).

- **Keep the settings in `.ai.env`:** Uncomment `DEVBOX_SSH_RELAY` and
  `SSH_AUTH_SOCK` in the [example above](#configure-aienv), then run
  `busygo recreate`. If you previously set `DEVBOX_SSH_AGENT=1`, run
  `unset DEVBOX_SSH_AGENT` and remove that export from your shell startup file
  so BusyGo does not mount Docker Desktop's socket instead.
- **Use the macOS shortcut:** Run `export DEVBOX_SSH_AGENT=relay` before
  `busygo recreate`. BusyGo sets both container variables for you. Add the
  export to your shell startup file to reuse the mode on future recreations.

#### Troubleshooting

- `Could not open a connection to your authentication agent`: `ssh-add`
  could not reach the socket. Give the relay a few seconds to start, then
  retry. If you changed the settings, use `busygo recreate`; `busygo restart`
  keeps the existing mounts and environment.
- `The agent has no identities`: the socket responds but has no keys.
  Run `ssh-add -l` on the Mac. If it lists Bitwarden keys while the Docker
  Desktop socket stays empty, choose the Busyport relay.

## Start on WSL

Follow the [Linux setup](#start-on-linux) from your WSL terminal. How you
forward SSH depends on which Docker engine you are using:

- **Native Docker in WSL:** BusyGo mounts `SSH_AUTH_SOCK` directly when it
  points to an accessible Unix socket in WSL, just as on other Linux hosts.
- **Docker Desktop with WSL integration:** Use the
  [TCP relay for WSL](../.opencode/devbox-install-agents.md#7-appendix--ssh-agent-in-detail).
  Set `DEVBOX_SSH_RELAY=1` and `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` in `.ai.env`.
  Run `env -u SSH_AUTH_SOCK busygo start` (or
  `env -u SSH_AUTH_SOCK busygo recreate`) to skip the direct socket bind.
  Use the same prefix for `update` and `switch` when replacing the container.

The `DEVBOX_SSH_AGENT=relay` shortcut is available on macOS only.

## Manage the container

The first `busygo start` uses `ghcr.io/busymoood/docker-ide:latest` and pulls it
if it isn't already available locally. `busygo shell` opens Zsh in `/workspace`;
use `busygo shell bash` to open Bash inside the container instead.

| Arguments | Effect |
| --- | --- |
| `start`, `stop`, `restart` | Start, stop, or restart the container. `restart` keeps its existing settings. |
| `status` | Show the container's image and status. |
| `shell [command]` | Open Zsh or run a command with its arguments in `/workspace`. |
| `logs -f --tail 100` | Follow the logs, starting with the last 100 lines. |
| `update` | Pull the current tag and replace the container if the image changed. |
| `switch TAG` | Pull and switch to another image tag, such as `latest`. |
| `recreate` | Recreate the container with its current image to reload `.ai.env` or mount the current SSH agent socket. |

Replacing the container preserves the bind-mounted directories, the
`devbox-local` tool state volume, and the `devbox-docker` registry credentials
volume. Changes outside these mounts are lost. The
[manual Docker setup](../README.md#3-run-the-container-with-your-projects-mounted)
uses `devbox-home` for tool state, so that state is not shared with BusyGo
when it creates or replaces the container.
