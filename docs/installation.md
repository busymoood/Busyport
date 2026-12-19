# Install BusyGo 2

Download BusyGo and `SHA256SUMS` from the same
[GitHub Release](https://github.com/busymoood/Busyport/releases). For a change
that has not been released yet, use the preview builds below.

## Preview builds

Sign in to GitHub and open a successful
[Busyport CI run](https://github.com/busymoood/Busyport/actions/workflows/ci.yml?query=branch%3Afeat%2Fbusygo-rust).
Scroll to **Artifacts**. Preview images and downloads expire after 30 days.

## Coming from v1?

The Bash launcher and the `curl | bash` installer have been retired.
Remove calls to `script/install.sh` and `script/busygo.sh` from your setup.
Keep `~/.config/devbox` and your Docker volumes. Do not uninstall or purge.
`busygo` replaces both the v1 command and the earlier `busygo-rs` preview.
Avoid running an old launcher while the new one is modifying containers.

## Choose an archive

Run `uname -sm` in the terminal where you run Docker. WSL 2 validation is pending.
Download the archive and `SHA256SUMS` from the **same build**.

| `uname -sm` | Archive |
| --- | --- |
| `Darwin arm64` | `busygo-macos-arm64.tar.gz` |
| `Linux x86_64` | `busygo-linux-amd64.tar.gz` |
| `Linux aarch64` | `busygo-linux-arm64.tar.gz` |

Use an empty directory for the two files. Keep the `.tar.gz` archive intact.
On macOS, if your browser extracted it automatically, download it again
with automatic extraction disabled.

## Verify and try it

Choose the matching filename below. Stop if the checksum fails.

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

## Install or upgrade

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
This changes only the CLI. `busygo update` updates the container image.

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
