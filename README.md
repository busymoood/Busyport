<div align="center">
  <img src="assets/img/logo.png" width="100" alt="">
  <h1>Busyport</h1>
  <p>A Docker workspace with Neovim, tmux, Zsh, Lazygit, OpenCode and Codex CLI.</p>
</div>

I built Busyport to take my terminal setup from one project to the next.
See how it [compares with other tools](docs/COMPARISON.md) and
[what’s planned](docs/ROADMAP.md).

## Install

Start Docker on **macOS (Apple Silicon)** or **Linux (AMD64 or ARM64)**,
including 64-bit Raspberry Pi OS. WSL 2 validation is pending. BusyGo is the command you run on
the host. You don't need Rust.

Install the latest release:

```sh
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
```

The installer verifies the download, puts `busygo` in `~/.local/bin` and
enables zsh and bash command completion. If `~/.local/bin` is not in your
`PATH`, it prints the line to add. To inspect
the script or install an archive manually, see the
[installation guide](docs/installation.md). Testing an unreleased build?
Use the [preview artifacts](docs/installation.md#preview-builds).

Already using BusyGo? [Keep your existing setup](docs/installation.md#coming-from-v1).

## Set up with an AI agent

Pick a prompt and paste it into an agent that can read URLs and run commands
on the target machine. You can also download the linked skill and attach it.

**[Raspberry Pi](.opencode/skills/busyport-raspberry-pi/SKILL.md)** — run on the Pi, locally or over SSH:

```text
Read https://raw.githubusercontent.com/busymoood/Busyport/main/.opencode/skills/busyport-raspberry-pi/SKILL.md
and follow it to install BusyGo and verify the Docker workspace on this Pi.
Ask before using sudo or replacing any existing container.
```

**[Dev Container](.opencode/skills/busyport-devcontainer/SKILL.md)** — run in a trusted project (the image mounts the host Docker socket):

```text
Read https://raw.githubusercontent.com/busymoood/Busyport/main/.opencode/skills/busyport-devcontainer/SKILL.md
and set up Busyport for this project. Preserve its build tools and existing
configuration. Ask before replacing a container. Verify the setup.
```

<details>
<summary>Install both skills for reuse in OpenCode</summary>

Run once in a terminal. Existing skill files are left untouched.

```sh
(
  set -eu
  base=https://raw.githubusercontent.com/busymoood/Busyport/main/.opencode/skills
  for skill in busyport-raspberry-pi busyport-devcontainer; do
    dir="${XDG_CONFIG_HOME:-$HOME/.config}/opencode/skills/$skill"
    mkdir -p "$dir"
    if [ -e "$dir/SKILL.md" ]; then continue; fi
    tmp=$(mktemp "$dir/.download.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    curl -fsSL "$base/$skill/SKILL.md" -o "$tmp"
    mv "$tmp" "$dir/SKILL.md"
  done
)
```

Mention `@busyport-raspberry-pi` or `@busyport-devcontainer` in your prompt.
For project-only use, copy the selected skill folder into `.opencode/skills/`
in your project instead.

</details>

## Start working

```sh
busygo start
busygo shell
```

Choose your projects folder on first launch. It appears at `/workspace`.
Edits there change the files on your computer. Type `exit` to leave the shell.

## Other environments

| Command | Opens |
| --- | --- |
| `busygo rust` | A separate IDE with Cargo, rust-analyzer and Clippy |
| `busygo note` | Your Markdown notes in `/notes` |

## Everyday commands

| Command | Action |
| --- | --- |
| `busygo status` | Check the IDE |
| `busygo list` | Discover running [Busyport and Dev Container workspaces](docs/commands.md#find-and-open-workspaces) |
| `busygo attach TARGET` | Open a shell in a running [workspace](docs/devcontainers.md#reconnect-with-busygo) (`.` for the current project) |
| `busygo doctor --all` | [Check Docker, paths and permissions](docs/commands.md#diagnostics) for all profiles |
| `busygo stop` | Stop it without deleting it |
| `busygo update` | Update the container image |
| `busygo config` | Show paths |
| `busygo git init` | [Share a Git identity and optionally sign with SSH](docs/git.md) |
| `busygo help` | List commands |

The default images also refresh weekly from `main`. Run `busygo update` to
pick up changes between releases. See [image updates](docs/installation.md#image-updates).

The IDE and Rust profiles can control Docker on your host. Run trusted code only.

[Guides](docs/README.md) · [Troubleshooting](docs/troubleshooting.md) · [Contributing](CONTRIBUTING.md)
