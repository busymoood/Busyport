# One container per project

Install Docker and the Dev Container CLI (`npm install -g @devcontainers/cli`).
Create `.devcontainer/devcontainer.json` in your project:

```json
{ "image": "ghcr.io/busymoood/docker-ide:latest" }
```

Use the `:rust` tag for Rust. In VS Code select **Dev Containers: Reopen in Container**,
or run from the project root:

```sh
devcontainer up --workspace-folder .
devcontainer exec --workspace-folder . zsh
```

The image metadata selects user `dev`, sets up the SSH relay and mounts the
[Docker socket](security.md). It also shares editor state across projects.

## Reconnect with BusyGo

On the host, use Docker and BusyGo to open a new shell in a trusted, running
workspace. No BusyGo setup, editor or Dev Container CLI is required to reconnect.

```sh
busygo list
busygo attach busyport                 # project name, from anywhere
busygo attach .                        # project root or a subdirectory
busygo attach devbox-rust              # running Busyport profile
busygo attach backend -u node -s bash -w /app
```

BusyGo checks the exact container name, then a Docker ID prefix (at least
four characters), then the project name. For paths it selects the deepest
matching host workspace. If names collide, use a container name or the ID
from `busygo list --all --json`. Stopped containers are never started.

`attach` uses Docker's configured user (which may be root) and tries Zsh,
Bash, then sh. It uses the project mount, a matching `/workspaces/<name>`
mount or Docker's working directory. Busyport profiles use their usual paths.
Override defaults with `--user`, `--shell` and `--workdir` (absolute path).
BusyGo does not evaluate `devcontainer.json`, apply editor-specific `remoteUser`
or `remoteEnv`, or run lifecycle hooks. For those settings, use the Dev
Container CLI. Exiting the shell leaves the container running.

## Shared Git identity

To share the [BusyGo identity and SSH signing settings](git.md),
add the following host setup and mount on Linux or macOS. Merge them with
any existing initialization and mounts. Leave `GIT_CONFIG_GLOBAL` at the
image default so Git can still save container preferences.

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "initializeCommand": ["sh", "-c", "mkdir -p \"$HOME/.config/busyport\""],
  "mounts": [
    "source=${localEnv:HOME}/.config/busyport,target=/home/dev/.config/busyport,type=bind,readonly"
  ]
}
```

The empty directory lets contributors start without BusyGo. To set up an
identity manually, run these commands on the host:

```sh
mkdir -p ~/.config/busyport
git config --file ~/.config/busyport/gitconfig user.name "Your Name"
git config --file ~/.config/busyport/gitconfig user.email you@example.org
```

Rebuild after adding the mount. The directory must be readable by `dev`.
SSH signing also requires a working forwarded agent.

## Agent and environment file

For SSH on Linux and an optional [environment file](ai.md), add these properties:

```json
{
  "image": "ghcr.io/busymoood/docker-ide:latest",
  "mounts": ["source=${localEnv:SSH_AUTH_SOCK},target=/ssh-agent,type=bind"],
  "runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"]
}
```

Remove `runArgs` if you don't use a file. On Docker Desktop for macOS,
replace `${localEnv:SSH_AUTH_SOCK}` with `/run/host-services/ssh-auth.sock`.
For a custom agent, omit the socket mount and use the [relay](ssh.md).

After saving your work, pull the selected image and recreate the container:

```sh
docker pull ghcr.io/busymoood/docker-ide:latest
devcontainer up --workspace-folder . --remove-existing-container
devcontainer exec --workspace-folder . ssh-add -l
```
