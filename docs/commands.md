# BusyGo commands

Run `busygo [rust | note] [command]` on the Docker host. Omit the profile for
the IDE. For example, `busygo rust status` checks just the Rust container.

| Command | Effect |
| --- | --- |
| `busygo` or `busygo start` | Create or resume the IDE in the background |
| `busygo rust` or `busygo note` | Start the profile and open Zsh |
| `busygo shell` | Connect to a running container |
| `busygo shell git status` | Run a command inside the container |
| `busygo status` | Show the image and status |
| `busygo logs -f --tail 100` | Follow the last 100 log lines and new output |
| `busygo stop` | Stop the container |
| `busygo restart` | Restart with the same settings |
| `busygo update` | Pull the current tag and replace if the image changed |
| `busygo recreate` | Reapply settings using the current image |
| `busygo switch TAG` | Change the standard IDE image tag |
| `busygo note switch TAG` | Select `notes`, [`preview-notes`](installation.md#try-the-preview-notes-image) or `notes-vX.Y.Z` |
| `busygo config` | [Show, initialize or edit settings](configuration.md) |
| `busygo git init` | [Set up a shared identity and optional SSH signing](git.md) |
| `busygo git status` / `busygo git edit` | Inspect the host configuration and agent or open the file in Git's editor |
| `busygo git signing enable` / `busygo git signing disable` | Select a key or turn off automatic commit and tag signing |
| `busygo git signing key` | Print the saved SSH public key |
| `busygo --version` | Print the CLI version |
| `busygo help` | Show usage |

Save your work before `update`, `recreate` or `switch`. Changes outside
mounts are lost on replacement. [Upgrade the executable separately](installation.md#install-or-upgrade).

## Cleanup

`busygo uninstall` lists the IDE container and unused local image for
removal. Type `y` to continue or press Enter to cancel. Use `busygo note
uninstall` or `busygo rust uninstall` for another profile. `busygo uninstall
--all` selects all three. BusyGo preserves host directories and named volumes.

**`--purge` permanently deletes the listed named volumes** after you type
`PURGE`. These may contain Docker credentials, editor state and Rust
toolchains shared with Dev Containers. Check [what persists](security.md).
