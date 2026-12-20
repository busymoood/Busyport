# Access and persistent data

The IDE and Rust profiles mount `/var/run/docker.sock`. A process inside can
control the host daemon, including mounting host files with root-equivalent
access. Run only trusted projects and plugins. The same applies to Dev
Containers using these images. Notes omits the Docker socket, `/host-home`,
Docker credentials and `.ai.env`.

IDE and Rust can read the entire `~/.config/busyport` directory through a
read-only mount. Reserve it for the shared Git configuration and public
signing key. Other files there are visible too. Uninstall preserves this
host directory, even with `--purge`.

All three profiles can write to mounted directories. Forwarded SSH agents
can sign requests while connected. Keep secrets out of Git and logs; Docker
inspection can reveal environment values.

| Profile | BusyGo named volumes |
| --- | --- |
| IDE | `devbox-local`, `devbox-docker` |
| Rust | `devbox-rust-local`, `devbox-rust-docker`, `devbox-rust-toolchains`, `devbox-rust-registry`, `devbox-rust-git` |
| Notes | `devbox-note-local` |

Dev Containers use `devbox-home` and `devbox-rust-home` for tool state.
They share the Docker credentials and Rust caches/toolchains listed above.
Back up important data before [purging volumes](commands.md#cleanup).
Removing a container loses unsaved work and files outside mounts.
