---
name: busyport-devcontainer
description: Set up, extend, verify or troubleshoot a project's Dev Container with Busyport. Use for a direct Busyport image, a Dockerfile based on Busyport, or assessing integration with an existing project image or Compose service.
---

# Use Busyport in a project Dev Container

Work from the target project's root on the Docker host. BusyGo and a checkout
of Busyport are unnecessary. Use the published `ghcr.io/busymoood/docker-ide`
images for Linux AMD64 or ARM64, including a 64-bit Raspberry Pi.

## Inspect before editing

1. Check `git status --short`, project instructions, `.devcontainer/`,
   `.devcontainer.json`, Dockerfiles, Compose services, build scripts and CI.
   Identify the workspace, user, compiler/runtime versions, dependencies,
   startup hooks and a safe project test. Record a baseline if possible.
2. Verify `docker version`, `docker context show` and `devcontainer --version`.
   With Node and npm available, offer `npm install -g @devcontainers/cli`
   if missing, or use VS Code's **Dev Containers: Reopen in Container**.
   Ask before global installs or privileged operations.
3. Confirm the project and its hooks are trusted. Both IDE images bind
   `/var/run/docker.sock`, granting root-equivalent control of the Docker
   host. Check the socket exists on the daemon host. Stop if that access is
   unacceptable or unavailable. Never expose Docker over unauthenticated TCP.

Merge changes into existing configuration, preserving comments, mounts,
Features, hooks and user edits. Avoid duplicate configurations. Never change
the production image or commit files unless asked.

## Choose one approach

- **Use the image directly** if it already supplies the project's tools.
  Create `.devcontainer/devcontainer.json` in an unconfigured project:

  ```json
  { "image": "ghcr.io/busymoood/docker-ide:latest" }
  ```

- **Extend Busyport** if system dependencies are needed and the project
  can use Ubuntu 24.04. Here is a complete example for a CMake project.
  Use the project's actual packages. In `.devcontainer/devcontainer.json`:

  ```json
  { "build": { "dockerfile": "Dockerfile", "context": ".." } }
  ```

  In `.devcontainer/Dockerfile`:

  ```dockerfile
  FROM ghcr.io/busymoood/docker-ide:latest
  USER root
  RUN apt-get update \
      && apt-get install -y --no-install-recommends cmake ninja-build \
      && rm -rf /var/lib/apt/lists/*
  USER dev
  ```

  Use an idempotent `postCreateCommand` for workspace-dependent setup.
  Keep the image's `ENTRYPOINT`, `CMD`, `devcontainer.metadata`, `onstart`
  and `/opt/devbox-config` intact. Use either `image` or `build` in these
  single-container examples.

- **Preserve an existing base** if the project requires another image, a
  specific toolchain or an existing Compose service. Explain what depends on
  it. A second `FROM` starts another build stage; it cannot merge images.
  `busygo attach` opens a shell in a running workspace; it does not install
  Busyport tools or change the project's image.
  Offer a separate Busyport workspace or an approved migration of the dev
  image. Preserve Compose services, networks and startup commands. If the
  original environment must stay intact, stop before changing its base.

Use `:rust` for the Rust toolchain. `:notes` lacks the IDE metadata.
For reproducible builds, inspect `docker buildx imagetools inspect
ghcr.io/busymoood/docker-ide:latest` (substitute the chosen tag). Pin a
verified release tag or append `@sha256:…` using the top-level index digest
covering both architectures. Never invent a digest or force `linux/amd64` on ARM.

## Preserve the image defaults

The Dev Container client reads the image label. It sets `remoteUser: dev`,
mounts the Docker socket and state volumes, sets `SSH_AUTH_SOCK` to
`/tmp/ssh-agent.sock` and runs `devbox-agent-relay start; onstart --no-shell`.
Do not duplicate these settings. `docker run` alone ignores this metadata.
The usual project directory is `/workspaces/<repo>`; check `pwd` before
assuming a path.

IDE uses `devbox-home` and `devbox-docker`; Rust uses `devbox-rust-home`,
`devbox-rust-docker` and separate toolchain and Cargo volumes. These names
are shared across projects. Avoid concurrent tool updates on shared volumes.
Keep credentials out of builds, Git, logs and diagnostic output.

Add optional settings only on request. Merge entries into existing arrays:

- SSH: on native Linux, check `test -S "$SSH_AUTH_SOCK"` before adding
  `source=${localEnv:SSH_AUTH_SOCK},target=/ssh-agent,type=bind` to `mounts`.
  For Docker Desktop on macOS use `/run/host-services/ssh-auth.sock` as the
  source. Forward only a trusted agent; never copy private keys.
- Shared Git identity: ensure `~/.config/busyport` exists on the host and
  contains only intended public configuration. Add
  `source=${localEnv:HOME}/.config/busyport,target=/home/dev/.config/busyport,type=bind,readonly`
  to `mounts`. Leave `GIT_CONFIG_GLOBAL` unchanged.
- AI credentials: only if the host file exists with mode 600, add
  `"runArgs": ["--env-file", "${localEnv:HOME}/.config/devbox/.ai.env"]`.
  Docker inspection can reveal these values. Avoid requiring a personal
  file or socket in shared project configuration.

## Start and verify

Run from the project root. For a non-default configuration, pass the same
`--config` path to each Dev Container command.

```sh
devcontainer up --workspace-folder .
devcontainer exec --workspace-folder . id -un
devcontainer exec --workspace-folder . pwd
devcontainer exec --workspace-folder . sh -c 'test -w . && test -L "$HOME/.config/nvim" && test -S /var/run/docker.sock'
devcontainer exec --workspace-folder . nvim --version
devcontainer exec --workspace-folder . lazygit --version
```

Expect `dev`, the correct checkout and successful checks. Use the
`containerId` from `up` to inspect only the relevant metadata:

```sh
docker inspect --format '{{index .Config.Labels "devcontainer.metadata"}}' "$containerId"
docker inspect --format '{{range .Mounts}}{{println .Destination}}{{end}}' "$containerId"
```

Verify the bootstrap hook and mounts at `/home/dev/.local`, `/home/dev/.docker`
and `/var/run/docker.sock`. Check required project tools (e.g. `cmake --version`
and `ninja --version`) and run the project's safe build or test inside the
container. Compare with the baseline and review `git status --short` again.

## Recover and hand off

- SSH unavailable: compare `ssh-add -l` on the host and inside, then run
  `devbox-agent-relay doctor` inside. Report availability only. A missing
  agent need not block editing. Remove an invalid optional bind before retrying.
- Wrong image or missing hooks: check the selected configuration and tag.
  Reusing a running container may skip startup hooks. For a floating tag,
  pull the selected base, e.g. `docker pull ghcr.io/busymoood/docker-ide:latest`.
  For a pinned digest, agree on the new pin first.
- Before replacement, obtain approval and save work. Replacement ends
  sessions and loses files outside mounts. Run `devcontainer up
  --workspace-folder . --remove-existing-container` (add `--build-no-cache`
  for a clean Dockerfile rebuild). Repeat checks. Never prune shared volumes.

Report changed files, image and user, checks run or skipped, and any blockers.
To reconnect, run `devcontainer exec --workspace-folder . zsh` and `nvim .`.
