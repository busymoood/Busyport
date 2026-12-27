"""Workspace commands use only the fake Docker on PATH, without HOME."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


FAKE = """
import json, os, sys
args = sys.argv[1:]
with open("calls", "a") as log:
    print(json.dumps(args), file=log)
rows = json.loads(os.environ["ROWS"])
if args[:2] == ["container", "ls"]:
    assert "devcontainer.local_folder" in args[-1]
    if os.getenv("FAIL"):
        sys.exit(17)
    for row in rows:
        print(row["id"])
elif args[:3] == ["container", "inspect", "--format"]:
    assert ".Config.Env" not in args[3]
    assert args[4:] == [row["id"] for row in rows]
    for row in rows:
        print(json.dumps(row))
else:
    sys.exit(99)
"""


class Workspaces(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="busygo workspaces ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        docker = self.root / "docker"
        docker.write_text(f"#!{sys.executable}\n{FAKE}")
        docker.chmod(0o700)
        self.project = self.root / "my app"
        self.project.mkdir()
        self.dev = dict(id="abc123456789", name="/generated", status="running",
                        folder=str(self.project), config="", project="compose-app",
                        mounts=[[str(self.project), "/app"]], dir="/home/node",
                        image="node", user="node")
        self.notes = dict(self.dev, id="def123456789", name="/devbox-note",
                          status="exited", folder="", user="", mounts=[])
        self.rows = [self.dev, self.notes]

    def cli(self, *args, code=0, **env):
        log = self.root / "calls"
        log.write_text("")
        result = subprocess.run([os.environ["BUSYGO_BIN"], *args], cwd=self.root,
                                capture_output=True, text=True,
                                env=dict(PATH=str(self.root), ROWS=json.dumps(self.rows), **env))
        self.calls = [json.loads(line) for line in log.read_text().splitlines()]
        self.assertEqual(result.returncode, code, result.stderr)
        return result.stderr if code else result.stdout

    def test_inventory(self):
        self.assertEqual(self.cli("ls", "--names"), "my app\n")
        self.assertEqual(self.cli("list", "-a", "-q", "--type", "busyport"), "def123456789\n")
        self.assertIn("/app", self.cli("list", "--type", "devcontainer"))
        notes, dev = json.loads(self.cli("list", "--all", "--json"))
        self.assertEqual(notes["workspace"], "/notes")
        self.assertIsNone(notes["user"])
        self.assertEqual(dev, dict(name="my app", id=self.dev["id"], kind="devcontainer",
                                   container_name="generated", image="node", user="node",
                                   workspace="/app", status="running"))

    def test_empty_failure_and_invalid_arguments(self):
        self.rows = []
        self.assertEqual(self.cli("list", "--json"), "[]\n")
        self.assertEqual(len(self.calls), 1)
        self.cli("list", code=17, FAIL="1")
        for args in [("list", "--json", "-q"), ("ls", "--type", "other"), ("rust", "ls")]:
            self.cli(*args, code=1)
            self.assertFalse(self.calls)

    def test_config_label_and_missing_workspace(self):
        self.dev.update(folder="", config="/repo/.devcontainer/devcontainer.json",
                        mounts=[], dir="")
        row, = json.loads(self.cli("list", "--json"))
        self.assertEqual(row["name"], "repo")
        self.assertIsNone(row["workspace"])


if __name__ == "__main__":
    unittest.main()
