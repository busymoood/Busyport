# Troubleshooting

| Symptom | Check on the host |
| --- | --- |
| Command not found | `command -v busygo`; add `~/.local/bin` to `PATH` |
| Old launcher still runs | `busygo --version`; check `type -a busygo` and restart the shell |
| Docker unavailable | Start Docker and run `docker info` without `sudo` |
| No folder prompt | `busygo config` and `busygo status`; existing containers keep their mounts |
| Missing projects | Check the host directory, Docker Desktop file sharing and [configuration](configuration.md) |
| Missing environment file | Check `DEVBOX_ENV_FILE`; an explicitly chosen file must exist and be readable |
| Git cannot authenticate | Compare `ssh-add -l` with `busygo shell ssh-add -l` and check [SSH setup](ssh.md) |
| Another command is running | Check other terminals for a confirmation prompt. Leave the lock file in place |
| Local tag changed | Save your work and use `busygo update` instead of `recreate` |
| Container exits | `busygo logs --tail 100` |

For Rust or Notes, put `rust` or `note` before the command, for example
`busygo note logs --tail 100`. Start with `busygo doctor --all` for a read-only
report of Docker, paths, mounts, image architecture and exposures. Redact
tokens and private paths before sharing logs.
