# `busyport-ai` Rust port

The CLI is a separate Unix executable. Install it next to `actions.json`,
with roles in `../aichat/roles`. A symlink on `PATH` can point at the executable.
For local development, run `cargo run --locked -- list` in this directory.

## Implementation map

| Former Python names | Rust implementation |
| --- | --- |
| `main`, `doctor`, `ActionError` | `main`, `execute`, `doctor`, `anyhow::Result` |
| `parse_args`, `positive_int`, `configured_int` | `cli::Cli`, `Run`, `positive`, `configured` |
| `unique_fields`, `token`, `load_actions` | `registry::Registry` and `Action` (strict Serde structs), `token`, `load` |
| `executable`, `child`, `deadline`, `cancel` | `process::executable`, `Deadline::run`, `Deadline::remaining`, `cancellation` |
| `check_input_size`, `limited_read` | `process::check_size`, `read` |
| `git`, `git_repository`, `suggest_range`, `collect_git` | `Git::query`, `repository`, `suggest`, `collect` |
| `aichat_config_dir`, `aichat_environment`, `role_location`, `generate` | `aichat::config`, `AiChat::load`, `roles`, `generate` |
| `validated_output` | `validation::output` |

`tests/actions.rs` maps each of the 18 Python `test_<name>` methods to a Rust
test named `<name>`. `tests/fixtures/fake_aichat.rs` replaces `fake_aichat.py`.
Two additional tests cover blocked stdin and relative `PATH` entries.
The installed AIChat and headless Neovim checks require `--include-ignored`.

## Compatibility

- Registry order, omitted `filetypes`, default validation and timeouts are
  preserved. `list --json` uses compact UTF-8 JSON. Object field order and
  whitespace can differ. The custom prompt payload retains its original
  separators because they count toward the byte limit.
- Clap and Serde supply help and parsing diagnostics. Use full option names
  and ASCII decimal numbers. Duplicate flags, abbreviated options and Python
  integer syntax such as `1_000` are unsupported.
- Git and AIChat run in dedicated process groups within the current session.
  Cancellation and timeouts kill the group and reap the child. Interrupts
  return 130. The user `gitcommit` role still takes precedence; other roles
  come from the bundled directory.

## Verification

The original Python suite passed against both implementations (18/18).
On Linux ARM64 the following checks passed from `ai/actions/`:

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo build --locked --release --bin busyport-ai
cargo test --locked --release -- --include-ignored
```
