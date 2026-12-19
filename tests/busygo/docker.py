#!/usr/bin/env python3
"""Replay one expected Docker invocation. Never delegate to a real client."""

import fcntl
import json
import os
from pathlib import Path
import sys


home = Path(os.environ["HOME"])
args = sys.argv[1:]
with (home / "calls").open("a") as log:
    print(json.dumps(args), file=log)

queue = home / "replies"
steps = json.loads(queue.read_text())
if not steps or steps[0]["args"] != args:
    sys.exit(f"Unexpected Docker invocation: {args!r}")

step = steps.pop(0)
if "locked" in step:
    with (home / ".config/devbox/busygo.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            held = False
        except BlockingIOError:
            held = True
        if held != step["locked"]:
            sys.exit(f"Unexpected lock state during {args!r}: held={held}")
queue.write_text(json.dumps(steps))
sys.stdout.write(step["out"])
sys.stderr.write(step["err"])
sys.exit(step["code"])
