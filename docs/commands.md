# BusyGo commands

Run `busygo [rust | note] [command]` on the Docker host. Omit the profile for
the IDE. For example, `busygo rust status` checks just the Rust container.

| Command | Effect |
| --- | --- |
| `busygo` or `busygo start` | Create or resume the IDE in the background |
| `busygo rust` or `busygo note` | Start the profile and open Zsh |
| `busygo shell` | Connect to a running container |
| `busygo shell git status` | Run a command inside the container |
| `busygo list` or `busygo ls` | [List running workspaces](#find-and-open-workspaces) |
| `busygo attach TARGET` | Open a shell in a running workspace |
| `busygo status` | Show the image and status |
| `busygo status --json` | Print the same state as a machine-readable object |
| `busygo status --all` | Show IDE, Rust and Notes in that order (`--all --json` for one object) |
| `busygo doctor` | Report Docker, path, mount, image and exposure diagnostics without changing anything |
| `busygo doctor --all --json` | Print diagnostics and exposures for all profiles as JSON |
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
| `busygo completion zsh` / `busygo completion bash` | Print a shell completion script |
| `busygo --version` | Print the CLI version |
| `busygo help` | Show usage |

Save your work before `update`, `recreate` or `switch`. Changes outside
mounts are lost on replacement. [Upgrade the executable separately](installation.md#install-or-upgrade).

## Find and open workspaces

Run these commands on the host without a `rust` or `note` prefix:

```sh
busygo list                        # Running Busyport profiles and Dev Containers
busygo ls -a --type devcontainer   # Include stopped Dev Containers
busygo list --type busyport --json
busygo attach .                    # Current project, even from a subdirectory
busygo attach backend -u node -s bash -w /app
```

`list` accepts `-a` / `--all` for all states and `--type busyport` or
`--type devcontainer` to filter by kind. Choose one output format: the
default table, `--names`, `-q` / `--quiet` for full container IDs, or
`--json` for a [JSON array of workspaces](architecture.md#workspace-discovery).

`attach` accepts a project name, container name, ID prefix (at least four
characters) or host path. Override the user with `-u` / `--user`, the shell
with `-s` / `--shell` and the absolute path inside the container with
`-w` / `--workdir`. It opens a shell in an existing running workspace
without installing tools or starting stopped containers.
See [how BusyGo selects a workspace and shell](devcontainers.md#reconnect-with-busygo).

## Machine-readable status

`busygo [rust | note] status --json` prints one compact JSON object on stdout,
with no other text. An absent container is reported with `"state":"absent"`
and exit status `0`; Docker failures still print to stderr and exit non-zero without writing JSON.

The examples in this section are pretty-printed for readability; the command
itself prints each object on a single line.

```json
{
  "version": 1,
  "profiles": [
    {
      "profile": "ide",
      "container": "devbox",
      "state": "running",
      "image": "ghcr.io/busymoood/docker-ide:latest",
      "status": "Up 5 minutes"
    }
  ]
}
```

Without a profile prefix, `--all` adds the Rust and Notes profiles after the
default IDE entry, in the fixed order `ide`, `rust`, `note`; `--all` is
rejected with `busygo rust status` or `busygo note status`.

`profile` is `ide`, `rust` or `note`. For a present container, `state` is
Docker's raw state (`running`, `exited`, `created`, …), and `image` and
`status` are the values shown by `docker ps`. `version` identifies the schema
so consumers can follow additions.

## Diagnostics

`busygo doctor` checks Docker availability and server platform, configuration,
workspace and host-share directories, the environment file permissions (never
its contents), the Docker socket, and each profile image's architecture.
The default profile is the IDE; `busygo rust doctor` and `busygo note doctor`
check one profile, while `busygo doctor --all` covers IDE, Rust and Notes in
that order. Use `--json` for the machine-readable report.

The report exits with status `0` when every check is `ok`, `info` or
`warning`, and `1` when at least one check is an `error`. The report is still
printed on stdout in both cases. Findings use the severities `ok`, `info`,
`warning` and `error`; `busygo doctor --all --json` also returns an
`exposures` entry per profile:

```json
{
  "version": 1,
  "checks": [
    {
      "id": "docker",
      "profile": null,
      "status": "ok",
      "message": "Docker server reachable (linux/amd64)."
    }
  ],
  "exposures": [
    {
      "profile": "ide",
      "docker_socket": true,
      "host_share": true,
      "ssh_agent": false,
      "ai_credentials": true
    }
  ]
}
```

`exposures` lists whether the profile can expose the Docker socket, host share,
SSH agent and AI credentials. Notes reports `false` for all four.

## Cleanup

`busygo uninstall` lists the IDE container and unused local image for
removal. Type `y` to continue or press Enter to cancel. Use `busygo note
uninstall` or `busygo rust uninstall` for another profile. `busygo uninstall
--all` selects all three. BusyGo preserves host directories and named volumes.

**`--purge` permanently deletes the listed named volumes** after you type
`PURGE`. These may contain Docker credentials, editor state and Rust
toolchains shared with Dev Containers. Check [what persists](security.md).
