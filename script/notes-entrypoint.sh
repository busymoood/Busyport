#!/bin/sh
set -eu
if [ "${DEVBOX_SSH_RELAY:-}" = 1 ]; then
    DEVBOX_AGENT_RETRY_MIN=0 devbox-agent-relay start || true
fi
exec "$@"
