# Use a VPS or Raspberry Pi

Connect to a trusted 64-bit Linux host. Use `ssh -A user@host` if you want
to forward your SSH agent. Run `docker info` there and check that Docker
works without `sudo`. [Install BusyGo](installation.md) for the architecture
of the **remote** machine, then run:

```sh
busygo start
busygo shell
```

Choose a directory on the remote host. Inside the workspace, run `tmux new
-s work`. Detach with `Ctrl-B d` and reconnect with `tmux attach -t work`
from a later shell. A forwarded socket can change on reconnect. Save work
before using `busygo recreate` to refresh it; this ends the tmux session.

## Direct Docker alternative

For hosts without BusyGo, create a separate IDE manually:

```sh
mkdir -p "$HOME/workspaces"
docker run -d --name remote-ide \
  -v devbox-home:/home/dev/.local \
  -v devbox-docker:/home/dev/.docker \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v "$HOME/workspaces:/workspace" \
  ghcr.io/busymoood/docker-ide:latest sleep infinity
docker exec -it -w /workspace remote-ide zsh
```

Use `-v "$SSH_AUTH_SOCK:/ssh-agent" -e SSH_AUTH_SOCK=/ssh-agent` before the
image name for SSH. `docker run` ignores Dev Container labels. Review the
[socket and shared volume permissions](security.md).
