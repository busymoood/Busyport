# Install BusyGo 2

BusyGo runs on macOS Apple Silicon (`arm64`) and 64-bit Linux (`x86_64`/AMD64
or `aarch64`/ARM64), including Raspberry Pi 4/5 with a 64-bit OS and WSL 2.
macOS Intel and 32-bit ARM are not supported. WSL 2 validation is pending.

## Install with the script

Each [GitHub Release](https://github.com/busymoood/Busyport/releases) includes
`install.sh`. It detects your platform, downloads the matching archive and
`SHA256SUMS`, verifies the SHA-256 checksum, and installs `busygo` in
`~/.local/bin` without `sudo`. It also enables [shell completion](#shell-completion)
for Zsh and Bash by default. It does not touch `~/.config/devbox` or your
Docker volumes.

```sh
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
```

If `~/.local/bin` is not in your `PATH`, the script prints the `export` line
to add to your shell profile. Open a new shell, then check the installation:

```sh
busygo --version
```

Prefer to read the script before running it?

```sh
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh -o install.sh
less install.sh
sh install.sh
```

Pin a release or choose another install directory with environment variables:

```sh
version=v2.3.1
curl -fsSL "https://github.com/busymoood/Busyport/releases/download/$version/install.sh" \
  | BUSYGO_VERSION="$version" sh
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh \
  | BUSYGO_INSTALL_DIR="$HOME/bin" sh
```

`BUSYGO_VERSION` defaults to the latest stable release. `BUSYGO_INSTALL_DIR`
must be an absolute path. Set `BUSYGO_NO_COMPLETION=1` for the installer
to skip completion files and shell startup edits.

## Manual installation

Download the archive and `SHA256SUMS` from the same
[GitHub Release](https://github.com/busymoood/Busyport/releases). Run
`uname -sm` in the terminal where you run Docker and choose the matching file:

| `uname -sm` | Archive |
| --- | --- |
| `Darwin arm64` | `busygo-macos-arm64.tar.gz` |
| `Linux x86_64` | `busygo-linux-amd64.tar.gz` |
| `Linux aarch64` | `busygo-linux-arm64.tar.gz` |

Use an empty directory for the two files. Keep the `.tar.gz` archive intact.
On macOS, if your browser extracted it automatically, download it again
with automatic extraction disabled.

### Verify and try it

Stop if the checksum fails.

```sh
archive=busygo-macos-arm64.tar.gz
awk -v file="$archive" '$2 == file' SHA256SUMS | shasum -a 256 -c - &&
  tar -xzf "$archive" &&
  ./busygo --version
```

On Linux, use `sha256sum -c -` in place of `shasum -a 256 -c -` if needed.
`./busygo config` shows the paths BusyGo will use. `./busygo status` checks
Docker without starting a container. These binaries use the same Docker
resources as BusyGo 1. Save your work before switching versions.

### Install or upgrade

Run these commands from the directory containing the verified `busygo`.
Keep the previous executable until the new version works on your machine.

```sh
mkdir -p "$HOME/.local/bin"
if [ -f "$HOME/.local/bin/busygo" ]; then
  cp -p "$HOME/.local/bin/busygo" "$HOME/.local/bin/busygo.previous"
fi
install -m 755 ./busygo "$HOME/.local/bin/busygo.new" &&
  mv -f "$HOME/.local/bin/busygo.new" "$HOME/.local/bin/busygo"
export PATH="$HOME/.local/bin:$PATH"
busygo --version
```

Add the `export` line to your shell profile if needed. To restore the saved
executable, run `mv "$HOME/.local/bin/busygo.previous" "$HOME/.local/bin/busygo"`.
With `install.sh`, rerun the same command to upgrade; to roll back, install an
earlier release by setting `version` to its tag in the
[pinned installation example](#install-with-the-script).
To update the container image separately, run `busygo update`.

## Shell completion

**Installed with `install.sh`?** The installer generates the completion files
and configures your shell to load them in new terminals. To enable completion
in your **current terminal**, run just the `source` line for your shell below.

**Installed the binary manually?** On the host, run the full block for your
shell. Then add **only the `source` line** to the indicated startup file so
new terminals load it too. Rerun the block after a manual upgrade to refresh
the list of commands.

### Zsh

Add the `source` line to `~/.zshrc`.

```zsh
mkdir -p "$HOME/.local/share/busygo/completions"
busygo completion zsh > "$HOME/.local/share/busygo/completions/_busygo"
source "$HOME/.local/share/busygo/completions/_busygo"
```

### Bash

Add the `source` line to `~/.bashrc`.

```bash
mkdir -p "$HOME/.local/share/busygo/completions"
busygo completion bash > "$HOME/.local/share/busygo/completions/busygo.bash"
source "$HOME/.local/share/busygo/completions/busygo.bash"
```

If you use a Bash login shell, make sure `~/.bash_profile` loads `~/.bashrc`
or add the line to `~/.bash_profile` instead.

### Test completion

Type `busygo stat` and press **Tab**. The shell should complete it to
`busygo status`. Repeat in a new terminal to check that the change persists.

## Image updates

The `latest`, `rust` and `notes` tags refresh on Mondays after successful
tests. They can include changes from `main` since the last BusyGo release.
Run `busygo update` to pull the selected image. Existing containers and
persistent volumes are not changed by the weekly workflow.

Rebuilds fetch the current Ubuntu 24.04 base, packages from the configured
repositories, OpenCode V2 and the stable Rust toolchain where applicable.
Pinned versions such as LazyGit and Neovim change only when their pins change
in the repository. Existing Rust toolchain volumes can retain older versions.
For reproducible Docker deployments, pin an image digest. Weekly refreshes
leave release tags such as `v2.3.1`, `rust-v2.3.1` and `notes-v2.3.1` intact.

## Coming from v1?

The v1 Bash launcher `script/busygo.sh` and v1 installer `script/install.sh`
are retired. BusyGo 2 replaces them with the Rust executable and the release
`install.sh` described above. Remove old aliases and startup calls to the
`script/` files, and keep `~/.config/devbox` and your Docker volumes. Do not
uninstall or purge. `busygo` replaces both the v1 command and the earlier
`busygo-rs` preview. Avoid running an old launcher while the new binary is
modifying containers.

## Preview builds

CLI archives come from CI runs. Only a manual **Busyport CI** run on
`dev/jfi` with the preview option enabled can publish the `preview-ide`,
`preview-notes` and `preview-rust` image tags. Check the run summary for
the published revision before pairing an image with a CLI build.

### Install the preview CLI

1. Sign in to GitHub and open a successful [Busyport CI run](https://github.com/busymoood/Busyport/actions/workflows/ci.yml) for your branch (e.g. `dev/jfi`).
2. Under **Artifacts**, save `SHA256SUMS` and [your platform's archive](#manual-installation) to `~/Downloads`. Keep the `.tar.gz` intact. Artifacts expire after 30 days.
3. On the host, use the commit SHA of the trusted run to fetch the matching installer:

```sh
revision=REPLACE_WITH_RUN_COMMIT_SHA
curl -fsSL "https://raw.githubusercontent.com/busymoood/Busyport/$revision/install.sh" \
  | BUSYGO_RELEASE_BASE="file://$HOME/Downloads" sh
```

### Try the preview IDE image

Save your work before switching images. This step is independent of the CLI upgrade.

```sh
busygo switch preview-ide
busygo status
```

### Try the preview Notes image

Save your work and exit Notes. Run these commands on the host. Switching
replaces `devbox-note` and reuses your vault and editor volume.

```sh
busygo note switch preview-notes
busygo note status
busygo note
```

Run `nvim` in the container. Quit Neovim and type `exit` before running
either command on the host:

```sh
# Refresh the selected preview
busygo note update

# Return to stable Notes
busygo note switch notes
```

To pin a published release, use `busygo note switch notes-v2.3.1`.

### Try the preview Rust image

`busygo rust` uses the `rust` tag and has no `switch` command. To try the
preview, use `ghcr.io/busymoood/docker-ide:preview-rust` as the `image` in
a trusted [Dev Container](devcontainers.md) and rebuild it. To return to the
regular image, restore `:rust` and rebuild. Save work first: rebuilding
discards files outside mounts, and [Rust caches and toolchains](security.md)
are shared with BusyGo.

### Return the IDE and CLI to stable

```sh
# IDE image
busygo switch latest

# BusyGo CLI
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
busygo --version
```

## First launch

Start Docker, then run `busygo start` and choose your projects directory.
`busygo shell` opens `/workspace`. Existing containers retain their mounts.
Run `busygo config` to inspect paths or `busygo config edit` to change them.
Save your work before `busygo recreate`: files outside mounted paths are lost.

The IDE and Rust profiles can control the host Docker daemon through its
socket. Only run trusted code in those containers.

## Remove BusyGo

`busygo uninstall` removes the IDE container and its unused image after
confirmation. See [cleanup options](commands.md#cleanup) for other profiles.
To remove only the executable installed above, delete `~/.local/bin/busygo`.
Remove any `PATH` line added to your shell profile if you no longer need it.
