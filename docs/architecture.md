# How Busyport works

The host runs the `busygo` Rust executable. It calls Docker through the active
CLI context. Bind mounts refer to paths on the Docker host. No daemon runs
inside the IDE. Docker commands there create siblings on the host.

| Profile | Bake target | Default image tag | Container | Working directory |
| --- | --- | --- | --- | --- |
| IDE | `ide` | `latest` | `devbox` | `/workspace` |
| Rust | `rust` | `rust` | `devbox-rust` | `/workspace` |
| Notes | `notes` | `notes` | `devbox-note` | `/notes` |

[Docker Bake](../docker/docker-bake.hcl) connects the four Dockerfiles.
`Dockerfile.common` provides Ubuntu, the `dev` user, shell tools, Neovim and
French dictionaries. IDE and Notes extend it independently. Rust extends IDE.
Notes includes a checksum-pinned Leaf binary for on-demand Markdown previews
in Neovim's terminal. Leaf watches the saved file in `/notes`.
IDE and Rust share [Neovim's debugger UI](debugging.md) and Ubuntu's
`lldb-dap-18`. The Rust profile uses rustaceanvim to select Cargo targets.
The common base stays in the build cache. See [local builds](migration.md#docker-builds).

The IDE build compiles [`busyport-ai`](../ai/actions/) in a separate Rust stage.
The IDE and Rust images install the executable beside `actions.json` in
`/opt/devbox-config/ai-actions/` and link it to `/usr/local/bin/busyport-ai`.
Neovim calls this CLI to collect context and run AIChat. The build mounts the
test executables temporarily to check the installed CLI offline.

`switch` selects an image tag for the IDE or Notes. `update` reads the
selected tag from the current container. Rust always uses `rust`.

All images use `ghcr.io/busymoood/docker-ide`. The IDE and Rust images embed
their Dev Container metadata, tool configs and entrypoint. Docker seeds named
volumes on first use. The per-container OpenCode state volume is separate
from persistent sessions under `~/.local/share`. See [storage](security.md).

BusyGo mounts `~/.config/busyport` read-only at `/home/dev/.config/busyport`
when present for IDE and Rust. Dev Containers opt in [per project](devcontainers.md#shared-git-identity).
`onstart` includes the shared `gitconfig` from the writable global
`~/.local/gitconfig`. SSH signing uses a public key and the forwarded agent.

Releases, weekly refreshes and previews share a [publication workflow](../.github/workflows/docker-images.yml).
Native AMD64 and ARM64 runners upload candidates by digest. Each Rust build
uses the corresponding IDE digest. The runners pull those same candidates
for integration tests before the workflow assembles multi-platform indexes.
Manual previews update only `preview-ide`, `preview-notes` and `preview-rust`.
Only releases update version and Git SHA tags. See the
[publication procedure](../CONTRIBUTING.md#workflows-and-releases).

BusyGo serializes changes with `~/.config/devbox/busygo.lock`. On replacement
it validates settings, stops and renames the old container, and starts the
new one before removing the backup. If creation or startup fails it attempts
to restore the old name and running state. This cannot undo writes to mounts.
Once `docker start` succeeds, BusyGo removes the backup even if the new
container exits moments later. A [readiness check](ROADMAP.md#1-harden-upgrades-and-diagnostics)
is planned.

See [contributing](../CONTRIBUTING.md) for build commands and
[migration notes](migration.md) for compatibility details.

## Workspace discovery

Run `busygo list` (alias `ls`) on the host. It uses the active Docker context
without loading BusyGo settings or acquiring the mutation lock. The default
shows running workspaces. Use `-a` / `--all` for all states, or filter with
`--type busyport` or `--type devcontainer`.

BusyGo recognizes the three reserved profile names and containers labeled
`devcontainer.local_folder` or `devcontainer.config_file`. A Compose service
needs a Dev Container label too. The project name comes from the local folder
or the configuration's project directory. Image metadata alone is insufficient.

Use `--names` for project names, `-q` for full container IDs or `--json` for
an array of `id`, `name`, `container_name`, `kind`, `status`, `image`, `user`
and `workspace`. The last two can be null. Status uses Docker's state names,
including `exited`. The output excludes environment variables and host mounts.
