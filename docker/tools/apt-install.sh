#!/bin/sh
set -eu

for attempt in 1 2 3; do
    # A missing archive can mean the mirror no longer matches our indexes.
    rm -rf /var/lib/apt/lists/*
    if apt-get -o Acquire::Retries=3 --error-on=any update \
        && apt-get -o Acquire::Retries=3 install -y --no-install-recommends "$@"; then
        rm -rf /var/lib/apt/lists/*
        exit 0
    else
        apt_status=$?
    fi

    [ "$attempt" -lt 3 ] || exit "$apt_status"
    printf 'APT attempt %s/3 failed; refreshing package indexes before retrying.\n' "$attempt" >&2
    sleep "$((attempt * 15))"
done
