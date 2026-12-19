# Configure BusyGo

Run these commands **on the host**:

```sh
busygo config        # Show effective paths
busygo config init   # Set up paths without starting Docker
busygo config edit   # Use VISUAL, EDITOR or vi
```

The first IDE or Rust creation asks for a projects directory if none is set.
Enter `~/Projects`, an absolute path, or a path relative to the current
directory. Spaces work without quotes. Enter accepts `~/devbox/workspaces`.
Without a terminal, BusyGo uses the default. Notes asks separately for an
existing absolute directory or requires `DEVBOX_NOTES_WORKSPACE` without a terminal.

## Paths

Exported, nonempty variables override the first nonempty value for each key
in `~/.config/devbox/config`. In this file use **literal absolute paths**,
one `KEY=value` per line. Leave out quotes, `export`, `$HOME` and `~`.

| Key | New installation default | Container |
| --- | --- | --- |
| `DEVBOX_WORKSPACE` | `~/devbox/workspaces` | `/workspace` |
| `DEVBOX_RUST_WORKSPACE` | Same as IDE | `/workspace` in Rust |
| `DEVBOX_NOTES_WORKSPACE` | Your existing notes directory | `/notes` |
| `DEVBOX_HOST_HOME` | `~/devbox/host-share` | `/host-home` |
| `DEVBOX_ENV_FILE` | `~/.config/devbox/.ai.env` | Variables passed to IDE and Rust |

Linux configurations from v1 with a workspace but missing share or environment
keys retain `/home/ubuntu` and `~/Projects/.ai.env` as fallbacks. Check
`busygo config` before replacing a container. A workspace set only in your
shell is temporary unless saved with `busygo config init`.

## Apply changes

`start` reuses an existing container. Save your work and use `busygo recreate`,
`busygo rust recreate` or `busygo note recreate` after changing paths,
the [environment file](ai.md) or [SSH forwarding](ssh.md).
Only mounted files and volumes survive replacement.
