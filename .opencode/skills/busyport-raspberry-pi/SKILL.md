---
name: busyport-raspberry-pi
description: Install, use, verify or troubleshoot Busyport on a Raspberry Pi 4 or 5 running 64-bit Raspberry Pi OS, locally or over SSH. Covers native BusyGo, Docker Engine and persistent workspaces.
---

# Set up Busyport on a Raspberry Pi

Run commands on the Pi as the intended login user. BusyGo runs natively;
the editor and tools run in Docker. If the user needs a Docker-free setup,
explain that this installer only provides the launcher and stop. For a
project-specific Dev Container, use `busyport-devcontainer` after checking Docker.

## Check the target

```sh
uname -sm
dpkg --print-architecture
cat /etc/os-release
getconf GNU_LIBC_VERSION
df -h / "$HOME"
free -h
```

Require `Linux aarch64` **and** `arm64` (a 64-bit kernel can run a 32-bit
userland). Stop on `armhf`. Check storage for images, caches and projects.
If connected over SSH, confirm the shell is on the intended Pi before making
changes. Never request private keys, print environment files or run Busyport's
disposable CI integration scripts on this host.

## Prepare Docker

Try `docker version` and `docker info --format '{{.OSType}}/{{.Architecture}}'`
without sudo. Reuse a working local Linux ARM64 engine (`aarch64` or `arm64`).
Check `docker context show` and `test -S /var/run/docker.sock`. If the daemon
is remote or the socket is missing, resolve that with the user first: mounts
refer to paths on the daemon host.

Ask before privileged operations, changing group membership or replacing
packages. The `docker` group and the IDE/Rust socket mount grant root-equivalent
control of the Pi. Only run trusted projects. Never make the socket world-writable.

For a fresh 64-bit Raspberry Pi OS installation, use Docker's
[Debian ARM64 instructions](https://docs.docker.com/engine/install/debian/).
Check the Debian codename is supported. If Docker packages, `containerd`,
`runc` or Docker apt sources already exist, investigate before changing them.
On a clean system, after approval, run the following, stopping on any failure:

```sh
sudo apt-get update
sudo apt-get install ca-certificates curl
sudo install -m 0755 -d /etc/apt/keyrings
sudo curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc
sudo chmod a+r /etc/apt/keyrings/docker.asc
sudo tee /etc/apt/sources.list.d/docker.sources >/dev/null <<EOF
Types: deb
URIs: https://download.docker.com/linux/debian
Suites: $(. /etc/os-release && echo "$VERSION_CODENAME")
Components: stable
Architectures: arm64
Signed-By: /etc/apt/keyrings/docker.asc
EOF
sudo apt-get update
sudo apt-get install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
```

If needed, start the service with `sudo systemctl start docker`. For approved
group access, run `sudo usermod -aG docker "$(id -un)"`, then have the user
log out and back in. Repeat the unprivileged checks before continuing.

## Install and start

Check `command -v busygo` and `busygo --version` first. Preserve a working
installation unless an upgrade was requested. For a new install, download
the release installer into a temporary directory and review it before running:

```sh
setup=$(mktemp -d)
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh -o "$setup/install.sh"
less "$setup/install.sh"
```

Use the agent's file reader if there is no terminal. On successful review:

```sh
sh "$setup/install.sh"
export PATH="$HOME/.local/bin:$PATH"
busygo --version
busygo config
busygo status
```

The installer checks the ARM64 archive against `SHA256SUMS` and runs the
binary before replacing it. Stop on failure. For `GLIBC_* not found`, report
the installed glibc and required version; avoid replacing system libraries.
If needed, suggest adding the PATH export to the user's shell profile.

Confirm the projects directory. On first interactive `busygo start`, choose
that directory. Without a terminal, set `DEVBOX_WORKSPACE` to its absolute
path before starting; the default is `~/devbox/workspaces`. A shell override
is temporary. Use `busygo config init` to save paths interactively. Existing
containers keep their mounts. For the default IDE run:

```sh
busygo start
busygo status
busygo doctor
busygo shell pwd
busygo shell nvim --version
busygo shell test -w /workspace
```

Verify the IDE runs on `linux/arm64`, `/workspace` is writable and the intended
project is visible. Investigate doctor errors before claiming success. Use
`busygo shell` to enter, `nvim .` to edit and `exit` to leave. `busygo stop`
stops the IDE. If requested, `busygo rust` opens a separate development
workspace; `busygo note` opens `/notes` from an existing notes directory
without Docker socket access. Use `busygo rust doctor` or `busygo note doctor`
for those profiles.

## Remote sessions and recovery

- On a trusted Pi, optionally connect with `ssh -A user@host` for Git.
  Run `ssh-add -l` on the Pi and inside the IDE; report only whether keys
  are available. An agent is optional for editing.
- Inside the IDE, `tmux new -s work`, detach with `Ctrl-b d`, then reconnect
  with `busygo shell` and `tmux attach -t work` while the container is running.
- If SSH forwarding breaks after reconnect, check the new socket on the Pi.
  `busygo recreate` refreshes mounts but ends tmux. `busygo update` may also
  replace the container. Save work and obtain approval first: only mounts
  survive. Upgrade the host CLI separately with the installer.
- For failed pulls or builds, check `df -h`, `free -h` and `docker system df`.
  Never prune images or delete volumes as an automatic fix.

Report the host architecture, CLI version, profile, workspace, checks actually
run, any blockers and the exact command to resume work.
