#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys
import time


assert len(sys.argv) == 4 and sys.argv[1] == "-r" and sys.argv[3] == "-S"
role = sys.argv[2]
role_file = Path(os.environ["AICHAT_ROLES_DIR"]) / f"{role}.md"
assert role_file.is_file()
capture = Path(os.environ["AI_TEST_DATA"])
with (capture / "requests").open("a") as calls:
    calls.write(role + "\n")
(capture / "stdin").write_bytes(sys.stdin.buffer.read())
(capture / "env").write_text(json.dumps({
    key: os.environ.get(key)
    for key in ("AICHAT_SAVE", "AICHAT_FUNCTION_CALLING", "AICHAT_ENV_FILE", "AICHAT_LOG_LEVEL",
                "AICHAT_CONFIG_DIR", "AICHAT_MODEL", "DEEPSEEK_API_KEY")
}))
(capture / "role").write_text(role_file.read_text())
time.sleep(float(os.environ.get("AI_TEST_DELAY", "0")))
if "AI_TEST_ERROR" in os.environ:
    print(os.environ["AI_TEST_ERROR"], file=sys.stderr)
    sys.exit(7)
outputs = {
    "busyport-doxygen": "/** Adds a value.\n * @param[in] x The value.\n */",
    "busyport-rustdoc": "/// Returns the value.\n///\n/// This is a draft.",
    "busyport-release-notes": "## [Unreleased]\n\n### Added\n\n- A test fixture.",
    "busyport-explain": "This code is a test fixture.",
    "gitcommit": "feat(test): add fixture",
}
print(os.environ.get("AI_TEST_OUTPUT", outputs.get(role, "A custom action.")))
