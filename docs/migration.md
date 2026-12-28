# BusyGo 2 migration notes

Busyport v1.4.0 shipped a Bash `busygo` launcher and an installer script.
The v2 CLI is the Rust executable built from `cli/`; it keeps the profiles,
Docker image package, config format and data volumes compatible.

## User changes

- Optional [shared Git identity](git.md): run `busygo git init`
  on the host. Existing `.ai.env` settings remain valid. Remove any Dev
  Container override pointing `GIT_CONFIG_GLOBAL` directly at the read-only
  file, keep the directory mount and rebuild with the updated image.

- Use the native `busygo` binary instead of `script/busygo.sh` or the v1
  `script/install.sh`. Those scripts are retired. BusyGo 2 publishes a new
  release `install.sh` that downloads and verifies the Rust executable; see
  [installation](installation.md). Remove old aliases and update shell startup
  files that call the `script/` files.
- `busygo` replaces the earlier `busygo-rs` preview name. Do not keep both
  command names pointing at old versions while modifying containers.
- First launch of a new installation asks for a projects directory. If an
  existing `~/.config/devbox/config` or container exists, paths and mounts are
  preserved. Use `busygo config` to inspect paths, `busygo config edit` to
  change them and `busygo recreate` after saving work.
- Exported `DEVBOX_*` variables keep priority over the config file. The old
  literal `KEY=value` syntax, first nonempty value per key and Linux fallback
  paths for existing v1 configs remain accepted.
- `flock` is no longer a BusyGo prerequisite. The Rust binary locks
  `~/.config/devbox/busygo.lock` using `File::try_lock` (Rust 1.89+). Keep
  the lock file in place; the OS releases the lock after the command exits.
  An open shell does not hold it.
- `busygo` starts only the IDE container; `busygo rust` and `busygo note`
  also open Zsh. `busygo update` updates the container image only. `switch`
  now supports the IDE and [Notes](installation.md#try-the-preview-notes-image).
  `busygo config` displays paths without reading secrets.
- `busygo uninstall --purge` asks for `PURGE` before deleting the listed
  volumes. It prints a warning when those volumes may also be used by Dev
  Containers. Existing project and notes directories are never deleted.

See [installation](installation.md), [commands](commands.md) and
[configuration](configuration.md) for the user-facing instructions.

## Repository layout changes

| Before (v1.4.0) | After (v2) |
| --- | --- |
| `Dockerfile` | `docker/Dockerfile.*` and `docker/docker-bake.hcl` |
| `onstart.sh`, `script/notes-entrypoint.sh` | `docker/entrypoints/` |
| `script/apt-install.sh`, `devbox-agent-relay` | `docker/tools/` |
| `zshrc/`, `neovim/`, `neovim-notes/`, `lazygit/` | `configs/` |
| `aichat/`, `ai-actions/` | `ai/aichat/`, `ai/actions/` |
| `script/test-*.lua` | `tests/docker/` |
| `script/test-busygo-*.sh` | `tests/busygo/` |
| `script/busygo.sh`, `script/install.sh`, `script/README.md` | Rust CLI in `cli/`, release installer `install.sh`, guides in `docs/` |

`busyport-ai` is now compiled from Rust. In IDE and Rust images the command
and action registry are unchanged. From a checkout, replace direct calls to
`ai/actions/busyport-ai` with `cargo run --locked --manifest-path ai/actions/Cargo.toml -- list`
(replace `list` with the desired arguments).

## Docker builds

Run Docker Buildx Bake from the repository root. Bake replaces the old
`docker build --target` commands and resolves the base images for each profile.

```sh
# Load all three local tags (:latest, :notes, :rust)
docker buildx bake -f docker/docker-bake.hcl --load

# Or load just one profile
docker buildx bake -f docker/docker-bake.hcl --load ide
docker buildx bake -f docker/docker-bake.hcl --load notes
docker buildx bake -f docker/docker-bake.hcl --load rust
```

## Rust implementation

| Behavior | Rust module | Checks |
| --- | --- | --- |
| Command parsing, help and version | `args.rs`, `help.txt`, `main.rs` | Unit tests and contract cases |
| Shared lock and config | `config.rs`, `main.rs::lock` | First-run setup, environment precedence, lock contention |
| Profiles, mounts and paths | `profile.rs` | Docker argument vectors, literal paths, SSH, Notes prompt |
| Workspace discovery and attach | `workspace/` | Docker metadata, filters, JSON, target resolution and shell selection without profile setup |
| Docker sessions | `docker.rs`, `main.rs` | TTY, status, logs, shell exit codes, failed creation |
| Replacement and rollback | `replace.rs` | Image IDs, tag drift, failed rename/start restoration |
| Uninstall planning | `uninstall.rs` | Confirmation, volume filtering, shared tags, partial errors |

Direct Docker commands propagate the Docker client status; failures while
creating or initially starting a container return 1, including Docker exit
code 125. Restoring a container's old name is attempted when startup fails;
if restoring the name succeeds but restarting the old container fails, the
error is reported explicitly. Writes already made to mounted volumes or
directories cannot be rolled back.

## Validation

Simulated CLI tests run on Linux and macOS in CI. The
[contract suites](../CONTRIBUTING.md#checks) use Python 3 and a fake Docker
client. Users of the published BusyGo binary do not need Python.
Real Docker integration
runs on disposable native Linux AMD64 and ARM64 runners. The native macOS
Apple Silicon binary is tested manually with Docker Desktop; WSL 2 validation
remains pending.
See [contributing](../CONTRIBUTING.md) for commands to reproduce the checks.
