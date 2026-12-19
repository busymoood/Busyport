# Forward your SSH agent

Run `ssh-add -l` on the host first. Forwarding lets Git request signatures
from your agent without copying private keys into the container.

| Host | Before creating the container |
| --- | --- |
| Native Linux or Docker Engine inside WSL | Set `SSH_AUTH_SOCK` to the active Unix socket |
| macOS with Docker Desktop | `export DEVBOX_SSH_AGENT=1` |
| macOS with Bitwarden or another custom agent | Start the [host relay](../.opencode/devbox-install-agents.md#7-appendix--ssh-agent-in-detail), then `export DEVBOX_SSH_AGENT=relay` |

On Docker Desktop with WSL integration, follow the relay instructions above
and set `DEVBOX_SSH_RELAY=1` and `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` in the
IDE or Rust `.ai.env`. Use `env -u SSH_AUTH_SOCK busygo start` to avoid a
direct bind. Use the same prefix for replacement commands. This WSL 2
setup still needs validation for v2.

`DEVBOX_SSH_AGENT` is a macOS host setting. Putting it in `.ai.env` has no
effect. For existing containers, save your work and run `busygo recreate`.
Check `busygo shell ssh-add -l`. For relay issues run
`busygo shell devbox-agent-relay doctor`. The relay defaults to port 4242.
Restrict relay access to trusted clients.
