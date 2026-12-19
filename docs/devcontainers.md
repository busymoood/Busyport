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
