# Choose a workspace

Each profile has its own container. You can run all three at once.
Use `busygo rust start` or `busygo note start` to start in the background.

## IDE

Run `busygo start`, then `busygo shell`. Open a project in `/workspace`
with `nvim .`, use `lazygit` for Git, or start a `tmux` session. LazyVim
downloads plugins on first use. Configure [AI tools](ai.md) and [Git](git.md) if needed.

## Rust

`busygo rust` opens the Rust IDE in `/workspace`. Try this inside:

```sh
cargo new hello
cd hello
cargo test
nvim src/main.rs
```

Run `:LspInfo` to check rust-analyzer and `:RustLsp runnables` for run targets.
The image includes rustup, Cargo, rust-src, rustfmt and Clippy. Toolchains
and dependency caches survive recreation. To refresh stable, run
`busygo rust shell rustup update stable --no-self-update` on the host.
Programs installed with `cargo install` stay in the container only.

## Notes

Run `busygo note`, choose an existing directory and type `nvim`.
The directory is writable at `/notes`. On Linux, UID 1000 needs write access.
Git commits and pushes are manual. The image includes its editor plugins,
English and French spell checking, and Obsidian navigation.

Use `busygo note switch preview-notes` to [try the preview](installation.md#try-the-preview-notes-image)
and `busygo note switch notes` to return to stable.

On the home screen use `n` for new, `f` to find, `s` to search, `d` for
today, `r` for recent, `e` to browse and `q` to quit. `BUSYPORT_NOTES_HOME=0
nvim` skips this screen. Press Space and pause to see available keys.

| Keys in a note | Action |
| --- | --- |
| `Space Space` or `Space nf` | Find a note |
| `Space ns` or `Space /` | Search text |
| `Space nn` / `Space nd` | New note / daily note |
| `Space e` / `Space ,` | Browse files / buffers |
| `H` / `L` / `Space bd` | Previous / next / close buffer |
| `Space ba` | Return home after closing notes; unsaved edits cancel |
| `Ctrl-S` | Save |
| `Space nb` / `Space nl` | Backlinks / outgoing links |
| `Enter` | Follow a note or highlight a web URL |
| `Space ny` / `Space y` | Copy URL / selection or line to host clipboard |
| `Space nr` / `Space nt` | Rename note / browse tags |
| `Space z` | Toggle focused writing |
| `Space mp` | Toggle a Leaf preview to the right, keeping focus in the note |
| `Space mf` | Toggle a full-screen Leaf preview |
| `s` / `S` | Jump to text / select syntax nodes |

Type `[[` and a letter in insert mode for completion. Use `Ctrl-N` or
`Ctrl-P`, then Enter. Host clipboard and link gestures depend on your
terminal's OSC 52 and OSC 8 support.

[Leaf](https://github.com/RivoLink/leaf) reads the saved file. Press `Ctrl-S`
in the note to refresh the preview. Use `:MarkdownPreview` for the split or
`:MarkdownPreview!` for full screen. Press `q` in the preview to close it.
From the shell, run `leaf --watch "My note.md"`.
