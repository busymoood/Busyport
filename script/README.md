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

Commands that change containers share `~/.config/devbox/busygo.lock` across
profiles and installations. The file stays in place after the command exits;
the operating system releases the lock. Leave the file in place. Update any
older Bash copies before using multiple installations together: BusyGo 1.4.0
locks only its own script file. An open shell does not hold the lock.

## Uninstall

```bash
busygo uninstall                # Standard IDE
busygo rust uninstall           # Rust only
busygo note uninstall           # Notes only
busygo uninstall --all          # All three
busygo rust uninstall --purge   # Also delete Rust's named volumes
busygo uninstall --all --purge  # Delete all three profiles and their named volumes
```

Save your work first. Review the list and answer `y` to stop and remove the
selected containers and their local image tags. Press Enter to cancel.
BusyGo keeps images used by other containers or whose tags have changed.
If the container is already gone, BusyGo checks only the profile's default
tag (`latest`, `rust` or `notes`). It never scans for old development tags.

Changes made only inside a container are lost. By default, named volumes
survive and are reused by `busygo start`, `busygo rust` or `busygo note`.
Use `--purge` and type `PURGE` to permanently remove the listed volumes,
including editor state, stored Docker credentials and Rust caches and
toolchains where applicable. Docker refuses to delete volumes still in use.

Neither mode removes host directories (including projects and notes), the
BusyGo executable or `~/.config/devbox`. Use `busygo stop` (or `busygo rust
stop` / `busygo note stop`) to keep the container and image for later.

## BusyGo Rust

`busygo rust` starts or resumes `devbox-rust` and opens Zsh in `/workspace`.
It can run alongside `devbox` and `devbox-note`. It uses the IDE's workspace,
host share, `.ai.env`, SSH forwarding and Docker socket. To use a different
projects directory, set `DEVBOX_RUST_WORKSPACE` to its absolute path in
`~/.config/devbox/config` or export it before starting.

```bash
busygo rust start
busygo rust shell
busygo rust shell rustup show
busygo rust status
busygo rust stop
busygo rust update     # Pull the image
busygo rust recreate   # Apply changed paths or environment settings
```

The image includes rustup, stable rustc, Cargo, rust-analyzer, rust-src,
rustfmt and Clippy. LazyVim downloads its plugins on first use. Open a file
in a Cargo project and use `:LspInfo` to check the attached server. Try
`cargo fmt`, `cargo clippy` and `cargo test` from the project directory.

The Rust container has separate editor state and Docker credentials.
Docker seeds `devbox-rust-toolchains` from the image on first use. Existing
volumes keep their toolchains across image updates. Run
`busygo rust shell rustup update stable --no-self-update` to upgrade stable.
Projects pinning another toolchain can list `rust-analyzer`, `rust-src`,
`rustfmt` and `clippy` in `rust-toolchain.toml` under `[toolchain].components`.
Additional toolchains and dependencies require network access on first use.
The `devbox-rust-registry` and `devbox-rust-git` volumes persist Cargo's
dependency caches. Binaries installed with `cargo install` stay in the
container and must be reinstalled after recreation.

To try a local build before publication, run on the host from the checkout:

```bash
docker build --target rust -t ghcr.io/busymoood/docker-ide:rust .
bash script/busygo.sh rust
```

## BusyGo Note

Run `busygo note` from the host to create or resume `devbox-note` and open
Zsh in `/notes`. The first run prompts for an existing directory and saves
its absolute path as `DEVBOX_NOTES_WORKSPACE` in `~/.config/devbox/config`.
You can also export this variable before starting. Use `busygo note recreate`
after changing the path or SSH settings. On Linux, the directory must be
writable by UID 1000.

```bash
busygo note start        # Start in the background
busygo note shell       # Connect to the running container
busygo note shell nvim  # Open Neovim directly
busygo note status
busygo note stop
busygo note update      # Pull :notes and replace the container if needed
```

Run `nvim` for the start screen or `nvim first.md` to open a file directly.
On the start screen press `n` for a new note, `f` to find one, `s` to search
text, `d` for today's note, `r` for recent notes, `e` to browse or `q` to quit.
Run `BUSYPORT_NOTES_HOME=0 nvim` to skip this screen.

In normal mode, press Space and pause to see the available shortcuts.

| Keys | Action |
| --- | --- |
| `Space Space` or `Space nf` | Find a note |
| `Space os` or `Space ns` | Obsidian search |
| `Space /` | Search Markdown text in the vault |
| `Space e` | Explore files (`l` to open, `h` for parent, `q` to close) |
| `Space fr` | Recent notes in this vault |
| `Space ,` | List open buffers |
| `H` / `L` | Previous / next buffer |
| `Space bd` | Close the current buffer |
| `Space ba` | Close all buffers and return home. Unsaved changes cancel the action; use `:wa` to save all first. |
| `Ctrl-S` | Save in normal or insert mode |
| `Space nn` / `Space nd` | New note / daily note |
| `Space nb` / `Space nl` | Backlinks / outgoing links |
| `Enter` | Follow a note link or highlight a web link for clicking |
| `Ctrl-o` | Jump back after following a note link |
| `Space ny` | Copy the web URL under the cursor |
| `Space y` | Copy the visual selection or current line to the system clipboard |
| `Space nt` / `Space no` | Tags / table of contents |
| `Space nr` | Rename a note and update references |
| `Space z` | Toggle centered writing mode (up to 85 columns) |

On macOS, select text with `v` (or lines with `V`), press `Space y`, then
paste with `Cmd-V` in any app. In normal mode `Space y` copies the current
line. Regular `y` stays inside Neovim. If the clipboard does not change,
check that your terminal supports and allows OSC 52 clipboard writes.

On an HTTP(S) URL or its Markdown label, press `Enter`, then use your
terminal's link gesture (often Ctrl-click or Cmd-click) on the underlined
link to open it locally. `Space ny` sends the URL to your local clipboard.
This also works over SSH when your terminal and any multiplexer support
OSC 8 (links) and allow OSC 52 (clipboard writes).

Notes use Gruvbox Dark with native Markdown highlighting. Line numbers are relative
to the cursor, with the current line numbered absolutely. Zen mode hides them.

In insert mode, type `[[` and the first letter of a note name to see matching
notes. Use `Ctrl-N` / `Ctrl-P` to select, `Enter` to insert the link, or `Ctrl-E`
to dismiss the suggestions. This also works inside an existing `[[]]` pair.
Links with aliases appear as `[[appartement]]` while reading. Insert mode
reveals the full link on the current line, e.g. `[[1796241944-GLZV|appartement]]`.
The file keeps the target so backlinks still work.

Inside a note, press `s`, type a few characters, then press the label beside
your target to jump there. `Esc` cancels. Flash also enhances `f`, `F`, `t`
and `T`. Use `S` for Tree-sitter selection, `r` after an operator for a remote
action, or `R` in visual or operator-pending mode for Tree-sitter search.
On the start screen, `s` still searches the vault.

In a picker, type to filter, use `Ctrl-N` / `Ctrl-P` to move, `Tab`
to preview, `Enter` to select and `Esc` to cancel. The image bundles
`obsidian.nvim`, `flash.nvim`, `gruvbox.nvim`, four mini.nvim modules, `zen-mode.nvim`
and French and English spell checking. No plugin downloads are needed at startup.

The only project mount is your notes directory. BusyGo skips `.ai.env`,
`/host-home`, Docker credentials and the Docker socket. Git uses the same
SSH forwarding options as the devbox (Linux agent socket, or on macOS
`DEVBOX_SSH_AGENT=1` or `DEVBOX_SSH_AGENT=relay`). Set your Git identity
inside the container with `git config --global user.name` and `user.email`.
The separate `devbox-note-local` volume keeps this configuration and Neovim
state. Commits and pushes are manual.

To try a local build before publication, run these from the checkout on the host:

```bash
docker build --target notes -t ghcr.io/busymoood/docker-ide:notes .
bash script/busygo.sh note
```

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
