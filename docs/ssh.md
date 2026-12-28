# Forward your SSH agent

Run `ssh-add -l` on the host first. Forwarding lets Git request signatures
from your agent without copying private keys into the container.

| Host | Before creating the container |
| --- | --- |
| Native Linux or Docker Engine inside WSL | Set `SSH_AUTH_SOCK` to the active Unix socket |
| macOS with Docker Desktop | `export DEVBOX_SSH_AGENT=1` |
| macOS with Bitwarden or another custom agent | Configure a [host relay](#host-relay), then `export DEVBOX_SSH_AGENT=relay` |

On Docker Desktop with WSL integration, configure a [host relay](#host-relay)
and set `DEVBOX_SSH_RELAY=1` and `SSH_AUTH_SOCK=/tmp/ssh-agent.sock` in the
IDE or Rust `.ai.env`. Use `env -u SSH_AUTH_SOCK busygo start` to avoid a
direct bind. Use the same prefix for replacement commands. WSL 2 validation
is pending.

`DEVBOX_SSH_AGENT` is a macOS host setting. Putting it in `.ai.env` has no
effect. For existing containers, save your work and run `busygo recreate`.
Check `busygo shell ssh-add -l`.

## Host relay

The container's `devbox-agent-relay` connects to `host.docker.internal:4242`
and provides `/tmp/ssh-agent.sock`. You must separately configure a host
service such as `socat` to forward that TCP port to your agent's Unix socket.
The TCP connection has no built-in authentication. Restrict access to
trusted clients before enabling it: anyone who can connect can request
signatures. Prefer direct socket forwarding when available.

Unlock the agent and check `ssh-add -l` on the host, then run
`busygo shell devbox-agent-relay doctor` to diagnose the container side.
