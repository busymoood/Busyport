# BusyGo Rust migration

The reference is `script/busygo.sh` from Busyport `v1.4.0` (`0ddee7a`),
with the shared lock added in `469bcda`. The installer still installs Bash.
Build the candidate with `cargo build --locked --manifest-path cli/Cargo.toml`.
`cli/target/debug/busygo-rs` uses the same Docker context, profiles, paths and
volumes as Bash. It is **not a sandbox**. Update old Bash copies before trying
the candidate. To switch back, invoke the updated Bash script.

## Download a development build

Sign in to GitHub and open a successful **BusyGo CLI** run. Under **Artifacts**,
download `SHA256SUMS` and one archive from the same run. Choose `macos-arm64`
for Apple Silicon, `linux-amd64` for x86-64 Linux or WSL 2, or `linux-arm64`
for ARM64 Linux. The files are retained for 30 days. These are development
builds, independent of the Bash installer.

For example, in a directory containing the two downloaded files on macOS:

```sh
grep '  busygo-macos-arm64\.tar\.gz$' SHA256SUMS | shasum -a 256 -c - &&
  tar -xzf busygo-macos-arm64.tar.gz &&
  ./busygo-rs help
```

On Linux, use the matching archive name and `sha256sum --check --ignore-missing
SHA256SUMS`. Only extract the archive after a successful check.

## Mapping

| Bash behavior | Rust | Shared checks |
| --- | --- | --- |
| `usage`, profile prefixes, command dispatch | `args.rs`, `help.txt`, `main.rs` | Help aliases, invalid arguments, shortcuts, tag boundaries |
| `lock_changes` | `main.rs::lock` | Contention in both directions, release before shell |
| Config, `prepare_notes`, `prepare_container`, `create_container` | `profile.rs::Settings` | Literal paths, defaults, SSH, Notes prompt and mounts, Rust volumes |
| `create_and_start`, `open_shell`, status, stop, restart, logs | `docker.rs`, `main.rs` | Docker argument vectors, TTY, exit codes, failed creation and cleanup |
| `replace_container`, update, recreate, switch | `replace.rs` | Image IDs, tag drift, failure before stop, rename and start failures, rollback |
| `plan_uninstall`, `uninstall` | `uninstall.rs` | Confirmation, EOF, exact volumes, unrelated images, shared tags and partial failure |

`cli/tests/parity.rs` runs `tests/busygo/test_contract.py` and
`script/test-busygo-uninstall.sh` against the compiled binary. Both suites
use fake Docker clients. The `BusyGo CLI` workflow runs them against Bash too.
For pushes to `feat/busygo-rust`, same-repository PRs and manual runs, its Docker job runs
`tests/busygo/ide.sh`, `script/test-busygo-note.sh`
and `script/test-busygo-rust.sh` separately for each implementation on fresh
GitHub-hosted Linux AMD64 and ARM64 runners. It uses pinned v1.4.0 images.

## Compatibility notes

- `busygo` starts the IDE; `busygo rust` and `busygo note` also open Zsh.
  `update` only updates the container image. `switch` stays IDE-only.
- Both implementations lock `~/.config/devbox/busygo.lock`. Rust uses
  `File::try_lock` (Rust 1.89+), so only Bash requires the `flock` executable.
  The help text reflects the installed command and this difference.
- The installer and the unconfigured Linux CLI have different path defaults.
  Keep the original `KEY=value` format and first nonempty value per key.
  The Notes prompt in Rust expects UTF-8. Existing Unix paths in the config
  and command arguments passed to `shell` and `logs` accept arbitrary bytes.
- Rust warns before purging volumes shared with Dev Containers and reports
  an explicit error if restoring the old name succeeds but restarting fails.
  Replacing a container cannot undo writes to mounted directories or volumes.
- Direct Docker commands propagate the client status; creation and initial
  start failures return 1, including when Docker returns 125.

## Verification before release

From `cli/`, run `cargo fmt --check`, `cargo clippy --locked --all-targets
--all-features -- -D warnings`, `cargo test --locked`, `cargo nextest run
--locked`, `cargo llvm-cov --locked --summary-only` and `cargo audit`.
See [the test instructions](../tests/busygo/README.md) for the Bash reference.

Local Linux ARM64 checks passed with Rust 1.89.0 and 1.100.0. Line coverage
on 1.100.0 was 90.50% with simulated Docker. GitHub Actions passed the
contract on macOS ARM64 and real Docker integration on Linux AMD64 and ARM64.
Docker Desktop on macOS and WSL 2 validation are still pending. Before changing
the installer, also verify artifact checksums, failed upgrades and rollback
on each supported platform.
