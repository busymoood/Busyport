<div align="center">
  <img src="assets/img/logo.png" width="100" alt="">
  <h1>Busyport</h1>
  <p>A Docker workspace with Neovim, tmux, Zsh, Lazygit and OpenCode.</p>
</div>

## Install

Start Docker on **macOS (Apple Silicon)** or **Linux (AMD64 or ARM64)**.
BusyGo is the command you run on the host. You don't need Rust.

1. Download BusyGo from [Releases](https://github.com/busymoood/Busyport/releases):
   macOS Apple Silicon, Linux AMD64 or Linux ARM64. Get `SHA256SUMS` too.
   Testing an unreleased build? Use the [preview artifacts](docs/installation.md#preview-builds).
2. [Verify and extract the archive](docs/installation.md#verify-and-try-it).
3. From the extracted directory, run:

```sh
mkdir -p "$HOME/.local/bin"
install -m 755 ./busygo "$HOME/.local/bin/busygo"
export PATH="$HOME/.local/bin:$PATH"
```

Already using BusyGo? [Keep your existing setup](docs/installation.md#coming-from-v1).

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
| `busygo stop` | Stop it without deleting it |
| `busygo update` | Update the container image |
| `busygo config` | Show paths |
| `busygo help` | List commands |

The IDE and Rust profiles can control Docker on your host. Run trusted code only.

[Guides](docs/README.md) · [Troubleshooting](docs/troubleshooting.md) · [Contributing](CONTRIBUTING.md)
