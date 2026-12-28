# Contributing to Busyport

Busyport builds the multi-architecture images `ghcr.io/busymoood/docker-ide`
(`ide`/`latest`, `rust`, `notes`) and the `busygo` host CLI in `cli/`.
The repository is a Rust project with Docker image definitions, editor configs
and a static site.

## Layout

| Path | Contents |
| --- | --- |
| `cli/` | Rust BusyGo CLI, locked dependencies and regression tests |
| `docker/` | Dockerfiles, Bake configuration, image entrypoints and build utilities |
| `configs/` | Neovim (IDE and Notes), Lazygit, Zsh and tmux configuration |
| `ai/` | AIChat configuration/roles and BusyPort AI action runner |
| `install.sh` | Hosted release installer for the native `busygo` executable |
| `tests/` | Simulated CLI tests and image integration tests |
| `docs/` | User guides and architecture notes |
| `site/` | Static landing page and GitHub Pages assets |
| `.github/workflows/` | CI, tagged release pipeline and Pages deployment |

## Work on a change

Use a development branch. French or English discussion is fine; keep commits
in English with Conventional Commit prefixes (`feat(cli): ...`,
`fix(docker): ...`, `docs: ...`). Keep moves separate from behavior changes.

From the repository root on the host, with Make, Docker and the
[Dev Container CLI](https://github.com/devcontainers/cli) installed:

```sh
make dev          # Start or reuse the container and open Zsh
make dev-update   # Rebuild without cache and recreate the container
```

`make dev-update` ends active sessions and discards changes outside mounted
paths. It keeps the base image pinned in `.devcontainer/Dockerfile`.
Run `make dev` to reconnect.

Alternatively, use Linux or macOS with Rust 1.89 or newer. Local checks
use Git, Bash, Python 3 for the BusyGo contract tests and ShellCheck for
shell scripts. The Linux signing test also uses OpenSSH. Docker is required
for building and testing images.

BusyGo lives in `cli/` and the independent `busyport-ai` executable lives in
`ai/actions/`. Each has its own `Cargo.lock`; commit dependency updates with
the corresponding `Cargo.toml`.

## Checks

Run these before sending a change:

```sh
cargo fmt --manifest-path cli/Cargo.toml --check
cargo clippy --locked --manifest-path cli/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --locked --manifest-path cli/Cargo.toml
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --manifest-path cli/Cargo.toml
cargo fmt --manifest-path ai/actions/Cargo.toml --check
cargo clippy --locked --manifest-path ai/actions/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --locked --manifest-path ai/actions/Cargo.toml
shellcheck install.sh tests/busygo/*.sh .github/scripts/*.sh \
  docker/entrypoints/*.sh docker/tools/* .devcontainer/*.sh
```

The AI tests use temporary Git repositories and a fake AIChat executable.
With AIChat and Neovim (including the image's parsers) installed, run the
complete offline suite as in the IDE build:

```sh
cargo test --locked --manifest-path ai/actions/Cargo.toml -- --include-ignored
```

To read the API documentation for the internal CLI modules in a browser:

```sh
cargo doc --no-deps --document-private-items --manifest-path cli/Cargo.toml --open
```

For BusyGo, `cargo test` runs unit tests and `cli/tests/regression.rs`.
The integration tests run `test_contract.py`, `test_workspaces.py` and
`test-busygo-uninstall.sh` from `tests/busygo/` with the compiled binary
and a fake Docker executable. They never invoke a real Docker daemon.
CI also runs `cargo audit` for both packages and checks BusyGo with the
minimum supported Rust version (1.89.0).

The CI packaging job also runs `install.sh` against the packaged archive using
`BUSYGO_RELEASE_BASE=file://...` and a temporary `BUSYGO_INSTALL_DIR`, then
checks the installed `busygo --version`. That override is intended for local
mirrors and tests; normal installations use the release URL.

To probe a built binary directly with the contract suite, run
`cargo build --locked --manifest-path cli/Cargo.toml` first, then:

```sh
export BUSYGO_BIN="$PWD/cli/target/debug/busygo"
python3 -B tests/busygo/test_contract.py
python3 -B tests/busygo/test_contract.py Contract.test_init_edit_and_show_without_docker
python3 -B tests/busygo/test_workspaces.py
```

`test_workspaces.py` requires `BUSYGO_BIN` when run directly. For a release
build, set it to `$PWD/cli/target/release/busygo`.

## Image tests

Builds and real-container checks run on disposable GitHub-hosted runners in
`.github/workflows/ci.yml`, on native Linux AMD64 and ARM64. Do not run them
against Docker resources you care about: `tests/busygo/ide.sh` and the note and
rust test scripts create and remove the standard `devbox` containers/volumes.
All three scripts require `RUNNER_ENVIRONMENT=github-hosted`.

On a disposable GitHub-hosted Linux runner, build `busygo` and run the following
from the repository root. Bake loads the local tags `ghcr.io/busymoood/docker-ide:latest`,
`:notes` and `:rust`.

```sh
docker buildx bake -f docker/docker-bake.hcl --load
bash tests/docker/test-dap.sh
export BUSYGO_BIN="$PWD/cli/target/debug/busygo"
bash tests/busygo/ide.sh
bash tests/busygo/test-busygo-note.sh
bash tests/busygo/test-busygo-rust.sh
```

CI builds all three profiles and verifies the `devcontainer.metadata` labels.
See [Docker builds](docs/migration.md#docker-builds) for individual profiles.

## Workflows and releases

- `.github/workflows/ci.yml`: runs on pushes to `main` and `feat/busygo-rust`,
  pull requests and manual dispatch. CLI archives and checksums are retained
  for 30 days. Pull requests from forks skip the Docker integration job.
- `.github/workflows/refresh-images.yml`: rebuilds from `main` on Mondays
  at 03:17 UTC. The schedule updates only `latest`, `main`, `notes`,
  `notes-main`, `rust` and `rust-main`. It creates no Git tag or GitHub release.
  For a manual check, select **Actions → Refresh Docker images → Run workflow**
  on `main`. Leave **Update floating GHCR tags after validation** unchecked to
  upload untagged candidates and test them without moving public tags.
- To publish preview images, maintainers select **Actions → Busyport CI →
  Run workflow**, choose `dev/jfi` and enable the preview option.
  Other branches run checks only. Previews update only `preview-ide`,
  `preview-notes` and `preview-rust`, leaving production tags unchanged.
- `.github/workflows/docker-images.yml`: serializes release and refresh runs.
  Previews use a separate concurrency group.
  It runs CI, builds all profiles without cache on native AMD64 and ARM64
  runners and runs the integration suite against the candidates by digest.
  Check the job summaries for versions, digests and tags. A failed candidate
  test blocks all tag updates. GHCR updates are sequential; if publication itself
  fails, check for partially updated tags before retrying.
  Test tag selection locally with `bash .github/scripts/test-promote-images.sh`
  (requires Bash and jq; Docker is mocked).
- `.github/workflows/release.yml`: runs only for tags `v*`. It accepts only a
  stable `cli/Cargo.toml` version that matches `v<version>` and is already on
  `main`. The workflow reruns CI, publishes Docker images automatically and
  creates a GitHub release draft with empty notes, three archives, `SHA256SUMS`
  and `install.sh`.
  Rerunning the draft step stops with an error if a draft or release already
  exists for the tag, preserving manual edits.
- `.github/workflows/pages.yml`: deploys `site/` from `main` after changes to
  `site/`, the logo or `assets`. The site links to the latest GitHub Release;
  preview downloads are under Actions artifacts.

Before publishing, open the draft in **GitHub → Releases** and manually copy
the matching version's section from `CHANGELOG.md` into the release notes
(`## [X.Y.Z]` for tag `vX.Y.Z`). Review the notes and all five
assets, then click **Publish release**. Until publication, `releases/latest/download`
continues to serve the previous release, even though Docker images have updated.

Never publish a tag, merge, or deploy a site without the maintainer's approval.
Use `git diff --check` before committing and inspect every commit separately.

## Repository notes

New images keep the existing package name (`ghcr.io/busymoood/docker-ide`)
for compatibility. BusyGo keeps the `~/.config/devbox/config` format, lock
file and named volumes so v1 installations can migrate without pruning data.
See [docs/architecture.md](docs/architecture.md) and
[docs/migration.md](docs/migration.md) for the design and migration details.
