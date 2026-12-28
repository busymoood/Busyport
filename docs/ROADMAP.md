# Busyport roadmap

Bring your terminal setup into a project's existing development container while
keeping its compiler, debugger, dependencies and build commands intact.

As of [BusyGo v2.3.1](../CHANGELOG.md), `busygo doctor` checks the host,
`busygo list` finds workspaces and `busygo attach` opens a shell using
the tools already in a running workspace.
Milestones describe the intended order of work. We assign version numbers
when preparing each release, following [Semantic Versioning](https://semver.org/).
Proposed command names may change.
See the [README](../README.md) for commands available today and
the [changelog](../CHANGELOG.md) for shipped changes.

## Which workflow fits?

| Starting point | Entry point | What changes |
| --- | --- | --- |
| I want a standalone IDE | `busygo start` then `busygo shell` (available) | BusyGo manages its own container. |
| I already have a shell inside a project container | `busygo env install` then `busygo env shell` (proposed) | Install tools for the current user without requiring Docker inside the container. |
| My project workspace is running | [`busygo list` then `busygo attach TARGET`](commands.md#find-and-open-workspaces) (available) | Open a shell in a Busyport profile or Dev Container. |
| I want Busyport tools in a running container | Host-assisted installation (proposed) | Install or reuse the environment without rebuilding, with explicit consent. |
| I can rebuild the project's Dev Container | `busygo dev up` then `busygo dev shell` (proposed) | Add a personal Feature at build time without editing tracked project files. |

**First end-to-end goal:** open LazyVim in a running third-party container,
build the project with its original toolchain, then leave the session without
changing the next user's shell.

## Design

BusyGo selects the target and opens the session. A shared installer provides
the tools and configuration. The project owns the build environment.

```text
Standalone image       Running container       Dev Container build
Dockerfile             Opt-in installer        Personal Feature
     |                        |                        |
     +------------------------+------------------------+
                              |
                 Versioned Busyport environment
                 Tools, configs, plugins, AI actions
                              |
                  Per-user session activation
```

All three paths should consume the same versioned manifest. Keep image-specific
work such as creating the standalone user, setting the entrypoint and mounting
volumes outside the shared installer.

## Milestones

### 1. Harden upgrades and diagnostics

BusyGo already validates mount paths before replacement and keeps the previous
container until `docker start` succeeds. If creation or startup fails, BusyGo
attempts to restore the previous container's name and running or stopped state.
[Rollback cannot undo writes to mounts](architecture.md).

- [x] Add `busygo doctor` to report Docker availability, image architecture,
      workspace permissions and mount problems without printing secrets.
- [ ] Keep the backup until the replacement passes a bounded readiness check
      after `docker start`. Trigger rollback if the check fails or times out.
- [x] Document [which volumes BusyGo and Dev Containers share](security.md)
      and which tool state volumes are separate.
- [ ] Add and test backup and restore instructions for tool state before
      changing volume defaults.
- [x] Show which profiles expose the Docker socket, SSH agent or AI credentials.
- [ ] Make each permission configurable and document the impact on existing users.

**Acceptance test:** simulate a replacement that starts successfully and exits
immediately. Repeat with the previous container running and stopped. In both
cases, BusyGo reports the failure and restores the original name and state.

### 2. Install Busyport inside an existing shell

BusyGo releases already include [Linux binaries and SHA256SUMS](installation.md)
for AMD64 and ARM64.

- [ ] Extract the smallest useful environment from the Dockerfile. Start with
      Neovim, LazyVim, ripgrep and the tools needed to open and search a project.
- [ ] Add Zsh, tmux and Lazygit as separate modules. Keep AI integrations optional.
- [ ] Publish versioned Busyport environment archives alongside the BusyGo
      binaries for both Linux architectures. Verify each archive's checksum
      and check runtime dependencies before activation.
- [ ] Implement `busygo env install`, `busygo env shell` and `busygo env uninstall`.
      Allow installation into a writable user directory without changing the
      login shell, replacing dotfiles or running a system package upgrade.
- [ ] Stage updates in a versioned directory. Switch versions only after a
      smoke test. Track installed files so removal preserves user-owned data.

**Acceptance test:** as a non-root user with no Docker socket, install twice,
open Neovim, search the workspace and uninstall. Existing dotfiles and the
parent shell's environment remain unchanged. Missing dependencies produce an
actionable diagnostic before any partial installation becomes active.

### 3. Install tools from the host

- [x] Discover Busyport and Dev Container workspaces with `busygo list`.
- [x] Open a shell with `busygo attach TARGET`, with optional user, shell
      and working-directory overrides.
- [ ] Add an explicit installation step for running third-party containers.
      Keep ordinary `busygo attach` free of installation side effects.
- [ ] Resolve the target user's home, CPU architecture, libc and writable
      directories. Select the payload for the container, even on a different host OS.
- [ ] Transfer the verified payload from the host and reuse the installer from
      milestone 2. Skip the transfer when the requested version is already present.
- [ ] Keep Docker access on the host. Do not forward credentials or add mounts
      automatically. Never stop, rename or remove a third-party container on exit.
- [ ] Explain which files survive a restart and which may disappear when the
      project recreates its container. Explain how to repeat the installation.

**Acceptance test:** request installation twice in a container with a custom
user and workspace. The second run reuses the tools. Open and exit a shell
and verify that the project's original process keeps running. Recreate the
container and repeat the installation.

### 4. Publish a personal Dev Container Feature

- [ ] Package the shared environment as an OCI Feature with documented options
      for the editor, shell, terminal tools and AI integrations.
- [ ] Separate image installation from first-run setup for the remote user.
      Test a non-root account whose home directory is outside `/home/dev`.
- [ ] Document personal installation through VS Code's
      `dev.containers.defaultFeatures` and the Dev Container CLI's
      `--additional-features` option.
- [ ] Publish a compatibility matrix and a version pinning example. Explain when
      a rebuild is required and how to remove the Feature from personal settings.

**Acceptance test:** build a sample project with and without the Feature.
Both builds pass the same project tests. The repository stays clean and a
teammate can still use the original configuration.

### 5. Open a project from the terminal

- [ ] Add `busygo dev up` and `busygo dev shell` using the official Dev Container CLI.
      Reuse its handling of Compose services, lifecycle commands and remote users.
- [ ] Detect an existing container that lacks the Feature. Offer an opt-in
      installation for this container or a rebuild for repeatable installation.
- [ ] Support projects with multiple Dev Container configurations through an
      explicit selection. Show the selected configuration and service before a rebuild.
- [ ] Document how to return to the project's standard workflow without losing
      workspace files or deleting project volumes.

**Acceptance test:** open both a Dockerfile-based project and a Compose project
with a companion service. Verify the correct workspace, user, environment and
service connectivity from the Busyport shell.

## Reference scenario for contributors

Use a small STM32 project with a working CMake preset, Arm GNU Toolchain and
clangd already installed. Record the compiler path, compiler version, build
result and Git status before the test. The commands below illustrate the
workflow for a running Dev Container named `firmware-dev` after the proposed
installer has set up Busyport tools. `attach` alone opens the shell.

```sh
# On the host, with the project container already running
busygo attach firmware-dev

# Inside the Busyport session
command -v arm-none-eabi-gcc
arm-none-eabi-gcc --version
cmake --preset firmware
cmake --build --preset firmware
nvim .
exit
```

Check that clangd resolves a project header using the project's compilation
database. Confirm the compiler path and version match the baseline, the build
still succeeds and Busyport introduces no Git changes. Run the same checks
after a Feature-based rebuild. Hardware flashing is a separate manual test
when a debug probe is available.

## Initial support and future work

Start with Debian and Ubuntu containers on Linux AMD64 and ARM64. Test both
root and non-root users, existing dotfiles, interrupted installs and paths
containing spaces. Treat Alpine/musl as experimental until the binary and
plugin tests pass. Report unsupported environments before making changes.

Once both integration paths are stable, evaluate user-defined profiles,
offline installation bundles and remote Docker contexts. Use real project
examples to decide which options belong in the profile format. Reserve a
major release for changes that break an existing command or configuration.

## Maintaining this roadmap

Link each milestone to its tracking issue when work starts. Check off items
after their acceptance tests pass. On release, move shipped details to the
[changelog](../CHANGELOG.md) and update the [user guides](README.md).
