"""Black-box BusyGo tests. Run from the checkout with Python 3."""

import fcntl
import json
import os
from pathlib import Path
import pty
import selectors
import shutil
import socket
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
REPO = "ghcr.io/busymoood/docker-ide"
IDE = f"{REPO}:latest"
OLD = "abc123"
NEW = "def456"
BACKUP = f"devbox-backup-{OLD}"


def docker(*args, out="", err="", code=0):
    return dict(args=list(args), out=out, err=err, code=code)


def lookup(name="devbox", result=OLD):
    return docker("container", "ls", "-aq", "--filter", f"name=^/{name}$", out=result)


def inspect(field, result):
    return docker("container", "inspect", "--format", "{{." + field + "}}", OLD, out=result)


def volume_layout(container, extra=""):
    return docker("container", "inspect", "--format",
                  '{{println .Config.Image}}{{range .Mounts}}{{if eq .Type "volume"}}'
                  '{{println .Name .Destination}}{{end}}{{end}}', container,
                  out=f"{IDE}\ndevbox-local /home/dev/.local\nanon /home/dev/.local/state/opencode\n{extra}")


def create(name, mounts, image, **reply):
    return docker("create", "--name", name, "--restart", "unless-stopped",
                  "--pull", "never", *mounts, image, "sleep", "infinity", **reply)


class Contract(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="busygo test ")
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name)
        tools = self.home / "bin"
        tools.mkdir()
        # An allowlist makes a missing fake Docker fail closed, even on a devbox.
        (tools / "cat").symlink_to(shutil.which("cat"))
        (tools / "python3").symlink_to(sys.executable)
        shutil.copyfile(ROOT / "tests/busygo/docker.py", tools / "docker")
        (tools / "docker").chmod(0o700)
        self.env = {
            "PATH": str(tools), "HOME": tmp.name, "LC_ALL": "C",
            "DOCKER_HOST": "unix://" + tmp.name + "/no-docker.sock",
        }
        if "LLVM_PROFILE_FILE" in os.environ:
            self.env["LLVM_PROFILE_FILE"] = os.environ["LLVM_PROFILE_FILE"]
        binary = os.environ.get("BUSYGO_BIN")
        if not binary:
            candidates = (ROOT / "cli/target/debug/busygo", ROOT / "cli/target/release/busygo")
            binary = next((path for path in candidates if path.is_file()), candidates[0])
        binary = Path(binary)
        if not binary.is_file():
            self.fail("Build cli first or set BUSYGO_BIN to a busygo executable.")
        self.binary = str(binary.resolve())
        self.config = self.home / ".config/devbox/config"
        self.config.parent.mkdir(parents=True)
        self.env_file = self.home / "private.env"
        self.env_file.write_text("TOKEN=never-print-this\n")
        self.env["DEVBOX_ENV_FILE"] = str(self.env_file)
        self.workspace = str(self.home / "projects")
        self.share = str(self.home / "share")
        self.env["DEVBOX_WORKSPACE"] = self.workspace
        self.env["DEVBOX_HOST_HOME"] = self.share

    def check_cli(self, args, steps=(), *, code=0, out="", err="", tty=False, reply=None):
        calls = self.home / "calls"
        calls.write_text("")
        (self.home / "replies").write_text(json.dumps(steps))
        stdin = subprocess.DEVNULL
        stdout = subprocess.PIPE
        if tty or reply is not None:
            master, slave = pty.openpty()
            self.addCleanup(os.close, master)
            self.addCleanup(os.close, slave)
            stdin = slave
            if tty:
                stdout = slave
            if reply is not None:
                os.write(master, (reply + "\n").encode())
        result = subprocess.run(
            [self.binary, *args], cwd=self.home, env=self.env,
            stdin=stdin, stdout=stdout, stderr=subprocess.PIPE, text=True, timeout=10,
        )
        actual = [json.loads(line) for line in calls.read_text().splitlines()]
        self.assertEqual(actual, [step["args"] for step in steps], result.stderr)
        self.assertEqual(result.returncode, code, result.stderr)
        if out is not None:
            self.assertEqual(result.stdout, out)
        self.assertEqual(result.stderr, err)
        return result.stdout

    def ide_mounts(self, name="devbox", workspace=None, extra=()):
        return [
            "-v", f"{name}-local:/home/dev/.local",
            "-v", f"{name}-docker:/home/dev/.docker", *extra,
            "-v", "/var/run/docker.sock:/var/run/docker.sock",
            "-v", f"{workspace or self.workspace}:/workspace", "-v", f"{self.share}:/host-home",
            "--env-file", str(self.env_file),
        ]

    def test_help_aliases_do_not_call_docker(self):
        help_text = self.check_cli(["help"], out=None)
        self.assertIn("uninstall --all", help_text)
        for args in (["-h"], ["--help"], ["note", "help"], ["rust", "--help"]):
            self.check_cli(args, out=help_text)

    def test_shared_git_identity(self):
        (self.home / "bin/git").symlink_to(shutil.which("git"))
        self.env["GIT_CONFIG_NOSYSTEM"] = "1"
        self.assertIn("busygo git init", self.check_cli(["git", "status"], out=None))
        (self.home / ".gitconfig").write_text(
            "[user]\nname = Host Name\nemail = user@example.org\n[other]\nsecret = private\n")
        self.check_cli(["git", "init"], reply="\n\nn", out=None)
        shared = self.home / ".config/busyport"
        config = shared / "gitconfig"
        self.assertNotIn("private", config.read_text())
        self.assertIn("Host Name", self.check_cli(["git", "status"], out=None))
        self.check_cli(["git", "init"], code=1,
                       err="Error: configuration exists; use busygo git edit\n")
        self.env["GIT_EDITOR"] = "cat"
        self.check_cli(["git", "edit"], out=config.read_text())
        mounts = self.ide_mounts() + ["--mount",
            f"type=bind,source={shared},target=/home/dev/.config/busyport,readonly"]
        self.check_cli([], [
            lookup(result=""), docker("image", "inspect", IDE),
            create("devbox", mounts, IDE, out=NEW), docker("start", NEW),
        ], out=f"Started devbox with {IDE}.\n")

    @unittest.skipUnless(sys.platform.startswith("linux") and shutil.which("ssh-agent"),
                         "requires Linux and OpenSSH")
    def test_git_signing_and_bootstrap(self):
        tools = self.home / "bin"
        for tool in ("git", "ssh-add", "ssh-keygen", "mkdir", "ln", "seq", "wc", "tr",
                     "awk", "grep", "sleep", "bash", "tail"):
            (tools / tool).symlink_to(shutil.which(tool))
        (tools / "ssh-keyscan").symlink_to(shutil.which("true"))
        self.env["GIT_CONFIG_NOSYSTEM"] = "1"
        self.env["GIT_CONFIG_GLOBAL"] = str(self.home / ".local/gitconfig")

        def run(*args, **kwargs):
            return subprocess.run(args, cwd=self.home, env=self.env, check=True,
                                  text=True, capture_output=True, timeout=10, **kwargs)

        agent = shutil.which("ssh-agent")
        for line in run(agent, "-s").stdout.splitlines():
            if line.startswith(("SSH_AUTH_SOCK=", "SSH_AGENT_PID=")):
                name, value = line.split(";")[0].split("=", 1)
                self.env[name] = value
        self.addCleanup(run, agent, "-k")
        run("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", "testkey")
        run("ssh-add", "testkey")
        self.check_cli(["git", "init"], reply="Shared Name\nuser@example.org\ny\n", out=None)
        self.check_cli(["git", "signing", "key"], out=(self.home / "testkey.pub").read_text())
        self.assertIn("key: loaded", self.check_cli(["git", "status"], out=None))
        shared = self.home / ".config/busyport"
        bootstrap = ["bash", ROOT / "docker/entrypoints/onstart.sh", "--no-shell"]
        (self.home / ".local").mkdir()
        run("git", "config", "--global", "include.path", str(self.home / "other"))
        run(*bootstrap)
        self.env["GIT_USER_NAME"] = "Legacy"
        for _ in range(2):
            run(*bootstrap)
        self.assertEqual(run("git", "config", "--global", "--get-all", "include.path").stdout,
                         f"{self.home}/other\n~/.config/busyport/gitconfig\n")
        self.assertEqual(run("git", "config", "user.name").stdout, "Shared Name\n")
        run("git", "init", "-q")
        run("git", "config", "user.name", "Local")
        run("git", "commit", "--allow-empty", "-m", "signed")
        self.assertIn("author Local <user@example.org>", run("git", "cat-file", "-p", "HEAD").stdout)
        run("git", "tag", "test", "-m", "signed")
        allowed = self.home / "allowed_signers"
        allowed.write_text("user@example.org " + (self.home / "testkey.pub").read_text())
        run("git", "config", "gpg.ssh.allowedSignersFile", allowed)
        run("git", "verify-commit", "HEAD")
        run("git", "verify-tag", "test")
        run("ssh-add", "-D")
        self.assertIn("SSH signing key unavailable", run(*bootstrap).stderr)
        with self.assertRaises(subprocess.CalledProcessError):
            run("git", "commit", "--allow-empty", "-m", "missing key")
        self.check_cli(["git", "signing", "disable"], out=None)
        run("git", "commit", "--allow-empty", "-m", "unsigned")
        run("ssh-add", "testkey")
        self.check_cli(["git", "signing", "enable"], reply="1", out=None)
        self.assertIn("commit.gpgsign: true", self.check_cli(["git", "status"], out=None))
        shared.rename(self.home / "unmounted")
        run(*bootstrap)
        self.assertEqual(run("git", "config", "--global", "--includes", "user.name").stdout,
                         "Legacy\n")
        # A second Dev Container sharing the volume must leave the first one's include intact.
        (self.home / "unmounted").rename(shared)
        self.assertEqual(run("git", "config", "--global", "--includes", "user.name").stdout,
                         "Shared Name\n")

    def test_invalid_home_prevents_lock_creation(self):
        for home in ("", "relative"):
            self.env["HOME"] = home
            self.check_cli(["start"], code=1, err="Error: HOME must be an absolute path.\n")
            self.assertFalse((self.home / home / ".config/devbox/busygo.lock").exists())

    def test_bad_arguments_fail_before_docker(self):
        for args, message in (
            (["start", "extra"], "the start command does not accept arguments."),
            (["switch", "rust-v1.4.0"], "use busygo rust to run the dedicated Rust image."),
            (["switch", "preview-rust"], "use busygo rust to run the dedicated Rust image."),
            (["switch", "preview-notes"], "use busygo note to run the dedicated notes image."),
            (["switch", "notes-v2.0.0"], "use busygo note to run the dedicated notes image."),
            (["rust", "switch", "preview-rust"], "use busygo rust to run the dedicated Rust image."),
            (["uninstall", "--force"], "unknown uninstall option: --force"),
        ):
            with self.subTest(args=args):
                self.check_cli(args, code=1, err=f"Error: {message}\n")
        self.check_cli(["unknown"], code=1,
                       err=f"Error: unknown command: unknown (see {self.binary} help).\n")
        self.check_cli(["switch", "../bad"], code=1,
                       err=f"Error: usage: {self.binary} switch TAG (e.g. dev-jfi)\n")

    def test_note_switch_rejects_invalid_tags_before_docker(self):
        for args in ([], ["notes", "extra"], ["latest"], ["preview-ide"], ["preview-rust"],
                     ["notes-dev"], ["notes-v1.2"], ["notes-v1.2."], ["notes-v1.2.3/other"],
                     ["notes-v" + "1" * 128 + ".2.3"]):
            with self.subTest(args=args):
                self.check_cli(["note", "switch", *args], code=1,
                               err=f"Error: usage: {self.binary} note switch notes|preview-notes|notes-vX.Y.Z\n")

    def test_status_missing_and_present(self):
        self.check_cli(["status"], [lookup(result="")], out="No devbox container found.\n")
        table = "NAMES   IMAGE   STATUS\ndevbox   latest   Up\n"
        self.check_cli(["status"], [
            lookup(), docker("container", "ls", "-a", "--filter", "name=^/devbox$",
                             "--format", r"table {{.Names}}\t{{.Image}}\t{{.Status}}", out=table),
        ], out=table)

    def status_format(self, name="devbox", **reply):
        return docker("container", "ls", "-a", "--filter", f"name=^/{name}$",
                      "--format", "{{.State}}\t{{.Image}}\t{{.Status}}", **reply)

    def test_status_json(self):
        self.check_cli(["status", "--json"], [self.status_format(out="")],
                       out='{"version":1,"profiles":[{"profile":"ide","container":"devbox",'
                           '"state":"absent","image":null,"status":null}]}\n')
        self.check_cli(["status", "--json"], [self.status_format(out=(
            f"running\t{IDE}\tUp 5 minutes\n"))],
            out='{"version":1,"profiles":[{"profile":"ide","container":"devbox",'
                f'"state":"running","image":"{IDE}","status":"Up 5 minutes"}}]}}\n')
        self.check_cli(["note", "status", "--json"], [self.status_format("devbox-note", out=(
            f"exited\t{REPO}:notes\tExited (0) 2 hours ago\n"))],
            out='{"version":1,"profiles":[{"profile":"note","container":"devbox-note",'
                f'"state":"exited","image":"{REPO}:notes","status":"Exited (0) 2 hours ago"}}]}}\n')
        self.check_cli(["rust", "status", "--json"], [self.status_format("devbox-rust", out=(
            f"created\t{REPO}:rust\tCreated\n"))],
            out='{"version":1,"profiles":[{"profile":"rust","container":"devbox-rust",'
                f'"state":"created","image":"{REPO}:rust","status":"Created"}}]}}\n')

    def test_status_json_errors_and_arguments(self):
        for args, usage in (
            (["status", "--format", "json"], "status [--all] [--json]"),
            (["status", "--json", "extra"], "status [--all] [--json]"),
            (["status", "--all", "--all"], "status [--all] [--json]"),
            (["rust", "status", "--json", "--json"], "rust status [--json]"),
            (["note", "status", "extra"], "note status [--json]"),
        ):
            with self.subTest(args=args):
                self.check_cli(args, code=1,
                               err=f"Error: usage: {self.binary} {usage}\n")
        for args in (["rust", "status", "--all"], ["note", "status", "--all"]):
            with self.subTest(args=args):
                self.check_cli(args, code=1,
                               err="Error: --all requires busygo status\n")
        self.check_cli(["status", "--json"], [
            self.status_format(code=7, err="boom\n"),
        ], code=7, out="", err="boom\n")
        self.check_cli(["status", "--json"], [
            self.status_format(out="running\tonly-two-fields\n"),
        ], code=1, out="", err="Error: unexpected Docker status output for devbox.\n")

    def test_status_all_json(self):
        self.check_cli(["status", "--all", "--json"], [
            self.status_format(out=""),
            self.status_format("devbox-rust", out=""),
            self.status_format("devbox-note", out=""),
        ], out='{"version":1,"profiles":['
               '{"profile":"ide","container":"devbox","state":"absent","image":null,"status":null},'
               '{"profile":"rust","container":"devbox-rust","state":"absent","image":null,"status":null},'
               '{"profile":"note","container":"devbox-note","state":"absent","image":null,"status":null}'
               ']}\n')
        self.check_cli(["status", "--all", "--json"], [
            self.status_format(out=f"running\t{IDE}\tUp 5 minutes\n"),
            self.status_format("devbox-rust", out=""),
            self.status_format("devbox-note",
                               out=f"exited\t{REPO}:notes\tExited (0) 2 hours ago\n"),
        ], out='{"version":1,"profiles":['
               '{"profile":"ide","container":"devbox","state":"running",'
               f'"image":"{IDE}","status":"Up 5 minutes"}},'
               '{"profile":"rust","container":"devbox-rust","state":"absent","image":null,"status":null},'
               '{"profile":"note","container":"devbox-note","state":"exited",'
               f'"image":"{REPO}:notes","status":"Exited (0) 2 hours ago"}}'
               ']}\n')

    def test_status_all_json_failure_prints_nothing(self):
        self.check_cli(["status", "--all", "--json"], [
            self.status_format(out=f"running\t{IDE}\tUp 5 minutes\n"),
            self.status_format("devbox-rust", code=7, err="boom\n"),
        ], code=7, out="", err="boom\n")

    def test_status_all_human_sections(self):
        self.check_cli(["status", "--all"], [
            lookup(result=""),
            lookup("devbox-rust", result=""),
            lookup("devbox-note", result=""),
        ], out="IDE:\nNo devbox container found.\n\n"
               "Rust:\nNo devbox-rust container found.\n\n"
               "Notes:\nNo devbox-note container found.\n")
        table = "NAMES   IMAGE   STATUS\ndevbox   latest   Up\n"
        self.check_cli(["status", "--all"], [
            lookup(),
            docker("container", "ls", "-a", "--filter", "name=^/devbox$",
                   "--format", r"table {{.Names}}\t{{.Image}}\t{{.Status}}", out=table),
            lookup("devbox-rust", result=""),
            lookup("devbox-note", result=""),
        ], out=f"IDE:\n{table}\n"
               "Rust:\nNo devbox-rust container found.\n\n"
               "Notes:\nNo devbox-note container found.\n")

    def prepare_doctor_paths(self):
        Path(self.workspace).mkdir(parents=True, exist_ok=True)
        Path(self.share).mkdir(parents=True, exist_ok=True)
        self.env_file.chmod(0o600)

    def doctor_version(self, **reply):
        return docker("version", "--format", "{{.Server.Os}}/{{.Server.Arch}}",
                      out="linux/amd64\n", **reply)

    def doctor_lookup(self, name="devbox", out=""):
        return docker("container", "ls", "-a", "--filter", f"name=^/{name}$",
                      "--format", "{{.Image}}", out=out)

    def doctor_image(self, image, out="linux/amd64\n", **reply):
        return docker("image", "inspect", "--format", "{{.Os}}/{{.Architecture}}",
                      image, out=out, **reply)

    def doctor_checks(self, report):
        # The host Docker socket is environment-dependent; only its presence is checked.
        return [(check["id"], check["profile"],
                 "host" if check["id"] == "docker-socket" else check["status"])
                for check in report["checks"]]

    def test_doctor_json_single_profile(self):
        self.prepare_doctor_paths()
        report = json.loads(self.check_cli(["doctor", "--json"], [
            self.doctor_version(), self.doctor_lookup(), self.doctor_image(IDE),
        ], out=None))
        self.assertEqual(report["version"], 1)
        self.assertEqual(self.doctor_checks(report), [
            ("docker", None, "ok"), ("config", None, "ok"), ("ssh-agent", None, "info"),
            ("workspace", "ide", "ok"), ("share", "ide", "ok"), ("env-file", "ide", "ok"),
            ("docker-socket", "ide", "host"), ("image-architecture", "ide", "ok"),
        ])
        self.assertEqual(report["exposures"], [{
            "profile": "ide", "docker_socket": True, "host_share": True,
            "ssh_agent": False, "ai_credentials": True,
        }])
        self.assertNotIn("never-print-this", json.dumps(report))

    def test_doctor_all_json_and_notes_exposures(self):
        self.prepare_doctor_paths()
        report = json.loads(self.check_cli(["doctor", "--all", "--json"], [
            self.doctor_version(),
            self.doctor_lookup(), self.doctor_image(IDE),
            self.doctor_lookup("devbox-rust"), self.doctor_image(f"{REPO}:rust"),
            self.doctor_lookup("devbox-note"), self.doctor_image(f"{REPO}:notes"),
        ], out=None))
        self.assertEqual(self.doctor_checks(report), [
            ("docker", None, "ok"), ("config", None, "ok"), ("ssh-agent", None, "info"),
            ("workspace", "ide", "ok"), ("share", "ide", "ok"), ("env-file", "ide", "ok"),
            ("docker-socket", "ide", "host"), ("image-architecture", "ide", "ok"),
            ("workspace", "rust", "ok"), ("share", "rust", "ok"), ("env-file", "rust", "ok"),
            ("docker-socket", "rust", "host"), ("image-architecture", "rust", "ok"),
            ("notes-workspace", "note", "info"), ("image-architecture", "note", "ok"),
        ])
        self.assertEqual([e["profile"] for e in report["exposures"]], ["ide", "rust", "note"])
        self.assertEqual(report["exposures"][2], {
            "profile": "note", "docker_socket": False, "host_share": False,
            "ssh_agent": False, "ai_credentials": False,
        })
        self.assertTrue(report["exposures"][1]["docker_socket"])
        self.assertTrue(report["exposures"][1]["ai_credentials"])

    def test_doctor_docker_unavailable(self):
        report = json.loads(self.check_cli(["doctor", "--json"], [
            self.doctor_version(code=1, err="Cannot connect to the Docker daemon\n"),
        ], code=1, out=None, err=""))
        checks = { (check["id"], check["profile"]): check for check in report["checks"] }
        self.assertEqual(checks[("docker", None)]["status"], "error")
        self.assertIn("unavailable", checks[("docker", None)]["message"])
        self.assertIn("Cannot connect", checks[("docker", None)]["message"])
        self.assertEqual(checks[("image-architecture", "ide")]["status"], "info")
        self.assertEqual(report["exposures"][0]["profile"], "ide")

    def test_doctor_image_and_environment_findings(self):
        self.prepare_doctor_paths()
        report = json.loads(self.check_cli(["rust", "doctor", "--json"], [
            self.doctor_version(),
            self.doctor_lookup("devbox-rust"),
            self.doctor_image(f"{REPO}:rust", out="linux/arm64\n"),
        ], code=1, out=None, err=""))
        checks = { (check["id"], check["profile"]): check for check in report["checks"] }
        self.assertEqual(checks[("image-architecture", "rust")]["status"], "error")
        self.assertIn("targets linux/arm64", checks[("image-architecture", "rust")]["message"])

        report = json.loads(self.check_cli(["doctor", "--json"], [
            self.doctor_version(), self.doctor_lookup(),
            self.doctor_image(IDE, out="", code=1, err="Error response from daemon: No such image\n"),
        ], out=None))
        checks = { (check["id"], check["profile"]): check for check in report["checks"] }
        self.assertEqual(checks[("image-architecture", "ide")]["status"], "info")
        self.assertIn("not available locally", checks[("image-architecture", "ide")]["message"])

        self.env_file.write_text("TOKEN=never-print-this\n")
        self.env_file.chmod(0o644)
        report = json.loads(self.check_cli(["doctor", "--json"], [
            self.doctor_version(), self.doctor_lookup(), self.doctor_image(IDE),
        ], out=None))
        checks = { (check["id"], check["profile"]): check for check in report["checks"] }
        self.assertEqual(checks[("env-file", "ide")]["status"], "warning")
        self.assertIn("too open", checks[("env-file", "ide")]["message"])
        self.assertTrue(report["exposures"][0]["ai_credentials"])
        self.assertNotIn("never-print-this", json.dumps(report))

        self.env_file.unlink()
        report = json.loads(self.check_cli(["doctor", "--json"], [
            self.doctor_version(), self.doctor_lookup(), self.doctor_image(IDE),
        ], out=None))
        checks = { (check["id"], check["profile"]): check for check in report["checks"] }
        self.assertEqual(checks[("env-file", "ide")]["status"], "warning")
        self.assertIn("not found", checks[("env-file", "ide")]["message"])
        self.assertFalse(report["exposures"][0]["ai_credentials"])

    def test_doctor_human_sections(self):
        self.prepare_doctor_paths()
        out = self.check_cli(["doctor"], [
            self.doctor_version(), self.doctor_lookup(), self.doctor_image(IDE),
        ], out=None)
        self.assertIn("Global:\n", out)
        self.assertIn("IDE (devbox):\n", out)
        self.assertIn("[ok] workspace:", out)
        self.assertIn("Exposures:\n", out)
        self.assertIn("ide: docker socket, host share, AI credentials", out)

    def test_doctor_arguments(self):
        for args, usage in (
            (["doctor", "--format", "json"], "doctor [--all] [--json]"),
            (["doctor", "--json", "extra"], "doctor [--all] [--json]"),
            (["doctor", "--all", "--all"], "doctor [--all] [--json]"),
            (["rust", "doctor", "--json", "--json"], "rust doctor [--json]"),
            (["note", "doctor", "extra"], "note doctor [--json]"),
        ):
            with self.subTest(args=args):
                self.check_cli(args, code=1,
                               err=f"Error: usage: {self.binary} {usage}\n")
        for args in (["rust", "doctor", "--all"], ["note", "doctor", "--all"]):
            with self.subTest(args=args):
                self.check_cli(args, code=1,
                               err="Error: --all requires busygo doctor\n")

    def test_existing_container_commands_and_exit_status(self):
        self.env_file.unlink()  # Resuming does not revalidate the creation settings.
        for command in ("start", "stop", "restart"):
            self.check_cli([command], [lookup(), docker(command, OLD, out=OLD)], out=OLD)
        self.check_cli(["logs", "-f", "--tail", "10"], [
            lookup(), docker("logs", "-f", "--tail", "10", OLD, out="line\n", err="warning\n"),
        ], out="line\n", err="warning\n")
        command = ["printf", "--", "%s", "a b", "", "$HOME; echo hi"]
        self.check_cli(["shell", *command], [
            lookup(), docker("exec", "-i", "-w", "/workspace", "devbox", *command,
                             code=42, err="failed\n"),
        ], code=42, err="failed\n")

    def test_shortcuts_and_terminal(self):
        self.check_cli([], [lookup(), docker("start", OLD)])
        for profile, workdir in (("rust", "/workspace"), ("note", "/notes")):
            name = "devbox-" + profile
            self.check_cli([profile, "start"], [lookup(name), docker("start", OLD)])
            self.check_cli([profile], [
                lookup(name), dict(docker("start", OLD), locked=True),
                dict(docker("exec", "-i", "-w", workdir, name, "zsh"), locked=False),
            ])
        self.check_cli(["shell"], [
            lookup(), docker("exec", "-i", "-t", "-w", "/workspace", "devbox", "zsh"),
        ], tty=True, out=None)

    def test_shared_lock_blocks_mutations_only(self):
        with (self.config.parent / "busygo.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            for args in (["start"], ["rust", "stop"], ["note", "restart"],
                         ["update"], ["switch", "main"], ["recreate"], ["uninstall", "--all"]):
                with self.subTest(args=args):
                    self.check_cli(args, code=1, err="Error: another command is already running.\n")
            self.check_cli(["status"], [lookup(result="")], out="No devbox container found.\n")
            self.check_cli(["status", "--json"], [self.status_format(out="")],
                           out='{"version":1,"profiles":[{"profile":"ide","container":"devbox",'
                               '"state":"absent","image":null,"status":null}]}\n')
            self.check_cli(["doctor", "--json"], [
                self.doctor_version(), self.doctor_lookup(), self.doctor_image(IDE),
            ], out=None)
        self.check_cli(["start"], [lookup(), docker("start", OLD)])

    def test_separate_installations_share_lock_while_waiting_for_confirmation(self):
        copy = self.home / "another busygo"
        shutil.copy2(self.binary, copy)
        for owner, contender in ((self.binary, copy), (copy, self.binary)):
            with self.subTest(owner=owner):
                steps = [
                    docker("container", "ls", "-aq", "--no-trunc", "--filter", "name=^/devbox$"),
                    docker("image", "ls", "--no-trunc", "--format", "{{.ID}}", IDE, out="sha256:a"),
                ]
                (self.home / "replies").write_text(json.dumps(steps))
                with subprocess.Popen([owner, "uninstall"], cwd=self.home, env=self.env,
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                      stderr=subprocess.PIPE) as proc:
                    try:
                        with selectors.DefaultSelector() as selector:
                            selector.register(proc.stdout, selectors.EVENT_READ)
                            self.assertTrue(selector.select(timeout=5), "no uninstall plan")
                            self.assertIn(b"Local image:", proc.stdout.readline())
                        other = subprocess.run([contender, "stop"], cwd=self.home, env=self.env,
                                               capture_output=True, timeout=5)
                        self.assertEqual(other.returncode, 1)
                        self.assertEqual(other.stderr, b"Error: another command is already running.\n")
                        out, err = proc.communicate(b"n\n", timeout=5)
                        self.assertEqual(proc.returncode, 0, err)
                        self.assertIn(b"Cancelled.", out)
                    finally:
                        if proc.poll() is None:
                            proc.kill()

    def test_first_start_pulls_missing_image_and_preserves_literal_paths(self):
        workspace = str(self.home / "$(touch unexpected) = project")
        self.config.write_text("DEVBOX_WORKSPACE=/ignored\nDEVBOX_ENV_FILE=/ignored\n")
        self.env["DEVBOX_WORKSPACE"] = workspace
        self.check_cli([], [
            lookup(result=""), docker("image", "inspect", IDE, code=1),
            docker("pull", IDE, out="pulling\n"),
            create("devbox", self.ide_mounts(workspace=workspace), IDE, out=NEW),
            docker("start", NEW, out=NEW),
        ], out=f"pulling\nStarted devbox with {IDE}.\n")

    def test_rust_uses_own_workspace_and_volumes(self):
        shared = self.home / ".config/busyport"
        shared.mkdir()
        workspace = str(self.home / "Rust Projects")
        self.config.write_text(f"DEVBOX_RUST_WORKSPACE={workspace}")
        extra = [
            "-v", "devbox-rust-toolchains:/home/dev/.rustup",
            "-v", "devbox-rust-registry:/home/dev/.cargo/registry",
            "-v", "devbox-rust-git:/home/dev/.cargo/git",
        ]
        image = f"{REPO}:rust"
        mounts = self.ide_mounts("devbox-rust", workspace, extra)
        mounts += ["--mount", f"type=bind,source={shared},target=/home/dev/.config/busyport,readonly"]
        self.check_cli(["rust", "start"], [
            lookup("devbox-rust", ""), docker("image", "inspect", image),
            create("devbox-rust", mounts, image, out=NEW), docker("start", NEW),
        ], out=f"Started devbox-rust with {image}.\n")

    def test_invalid_configuration_prevents_creation(self):
        self.env["DEVBOX_RUST_WORKSPACE"] = "relative"
        self.check_cli(["rust", "start"], code=1,
                       err="Error: DEVBOX_RUST_WORKSPACE must be an absolute path.\n")
        self.env_file.unlink()
        self.check_cli(["start"], [lookup(result="")], code=1,
                       err=f"Error: environment file not found or unreadable: {self.env_file}\n")

    def test_create_and_start_normalize_docker_failures(self):
        prefix = [lookup(result=""), docker("image", "inspect", IDE)]
        self.check_cli(["start"], prefix + [
            create("devbox", self.ide_mounts(), IDE, code=125, err="cannot create\n"),
        ], code=1, err="cannot create\n")
        self.check_cli(["start"], prefix + [
            create("devbox", self.ide_mounts(), IDE, out=NEW),
            docker("start", NEW, code=125, err="cannot start\n"),
            volume_layout(NEW), docker("rm", "-f", "-v", NEW, code=1),
        ], code=1, err=f"cannot start\nwarning: Could not remove container {NEW}.\n")

    def test_failed_pull_propagates_exit_status(self):
        self.check_cli(["update"], [
            lookup(), inspect("Config.Image", IDE), docker("pull", IDE, code=125, err="offline\n"),
        ], code=125, err="offline\n")

    def fresh_home(self):
        for key in ("DEVBOX_WORKSPACE", "DEVBOX_HOST_HOME", "DEVBOX_ENV_FILE"):
            del self.env[key]
        self.share = str(self.home / "devbox/host-share")
        self.workspace = str(self.home / "devbox/workspaces")
        self.env_file = self.config.parent / ".ai.env"

    def test_first_start_asks_once_and_keeps_notes(self):
        self.fresh_home()
        self.config.write_text("DEVBOX_NOTES_WORKSPACE=/my notes")
        workspace = self.home / "My Projects"
        steps = [lookup(result=""), docker("image", "inspect", IDE),
                 create("devbox", self.ide_mounts(workspace=workspace), IDE, out=NEW),
                 docker("start", NEW)]
        self.check_cli(["start"], steps, reply="~/My Projects",
                       err="Projects directory [~/devbox/workspaces]: ",
                       out=f"Started devbox with {IDE}.\n")
        saved = self.config.read_text()
        self.assertIn(f"DEVBOX_WORKSPACE={workspace}\n", saved)
        self.assertTrue(saved.startswith("DEVBOX_NOTES_WORKSPACE=/my notes\n"))
        self.assertTrue(workspace.is_dir())
        self.assertTrue(Path(self.share).is_dir())
        self.assertEqual(self.env_file.stat().st_mode & 0o777, 0o600)
        self.check_cli(["start"], steps, reply="ignored", out=f"Started devbox with {IDE}.\n")
        self.assertEqual(self.config.read_text(), saved)

    def test_new_noninteractive_defaults_and_resume(self):
        self.fresh_home()
        self.check_cli(["start"], [lookup(), docker("start", OLD)], reply="ignored")
        self.assertFalse(self.config.exists())
        self.check_cli([], [
            lookup(result=""), docker("image", "inspect", IDE),
            create("devbox", self.ide_mounts(), IDE, out=NEW), docker("start", NEW),
        ], out=f"Started devbox with {IDE}.\n")
        self.assertEqual(self.config.stat().st_mode & 0o777, 0o600)
        self.assertTrue(Path(self.workspace).is_dir())

    def test_init_edit_and_show_without_docker(self):
        self.fresh_home()
        self.env_file.write_text("TOKEN=do-not-display\n")
        self.check_cli(["config", "init"], reply="", err="Projects directory [~/devbox/workspaces]: ",
                       out=f"Configuration saved to {self.config}.\n")
        before = self.config.read_bytes()
        self.check_cli(["config", "init"], reply="ignored",
                       out=f"Keeping existing configuration: {self.config}\n")
        self.assertEqual(self.config.read_bytes(), before)
        self.assertEqual(self.env_file.read_text(), "TOKEN=do-not-display\n")
        self.env["DEVBOX_WORKSPACE"] = "/override"
        self.assertIn("DEVBOX_WORKSPACE=/override\n", self.check_cli(["config"], out=None))
        self.env["EDITOR"] = "cat"
        self.check_cli(["config", "edit"], out=before.decode())

    def test_setup_rejects_bad_path_and_checks_docker_first(self):
        self.fresh_home()
        self.check_cli(["start"], [docker("container", "ls", "-aq", "--filter",
                                        "name=^/devbox$", code=1, err="offline\n")],
                       code=1, err="offline\n", reply="ignored")
        self.check_cli(["start"], [lookup(result="")], reply="~/invalid:path", code=1,
                       err="Projects directory [~/devbox/workspaces]: "
                           "Error: expected a path without colons or line breaks.\n")
        self.assertFalse(self.config.exists())
        self.assertFalse(self.env_file.exists())

    def test_notes_prompt_is_interactive_and_saves_only_the_directory(self):
        (self.home / ".config/busyport").mkdir()
        self.check_cli(["note", "start"], [lookup("devbox-note", "")], code=1,
                       err="Error: set DEVBOX_NOTES_WORKSPACE to your notes directory.\n")
        vault = str(self.home / 'my notes, "archive"')
        Path(vault).mkdir()
        self.config.write_text("DEVBOX_WORKSPACE=/keep\n")
        mounts = ["-v", "devbox-note-local:/home/dev/.local",
                  "--mount", f'type=bind,"source={self.home}/my notes, ""archive""",target=/notes']
        image = f"{REPO}:notes"
        self.check_cli(["note", "start"], [
            lookup("devbox-note", ""), docker("image", "inspect", image),
            create("devbox-note", mounts, image, out=NEW), docker("start", NEW),
        ], reply=vault, err="Absolute path to your notes repository: ",
            out=f"Started devbox-note with {image}.\n")
        self.assertEqual(self.config.read_text(),
                         f"DEVBOX_WORKSPACE=/keep\n\nDEVBOX_NOTES_WORKSPACE={vault}\n")

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux agent forwarding")
    def test_linux_ssh_socket(self):
        path = str(self.home / "agent")
        agent = socket.socket(socket.AF_UNIX)
        self.addCleanup(agent.close)
        agent.bind(path)
        self.env["SSH_AUTH_SOCK"] = path
        mounts = self.ide_mounts() + ["--mount", f"type=bind,source={path},target=/ssh-agent",
                                      "-e", "SSH_AUTH_SOCK=/ssh-agent"]
        self.check_cli(["start"], [
            lookup(result=""), docker("image", "inspect", IDE),
            create("devbox", mounts, IDE, out=NEW), docker("start", NEW),
        ], out=f"Started devbox with {IDE}.\n")

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux agent forwarding")
    def test_missing_ssh_socket_warns_on_stderr(self):
        missing = str(self.home / "missing-agent")
        self.env["SSH_AUTH_SOCK"] = missing
        self.check_cli(["start"], [
            lookup(result=""), docker("image", "inspect", IDE),
            create("devbox", self.ide_mounts(), IDE, out=NEW), docker("start", NEW),
        ], out=f"Started devbox with {IDE}.\n",
            err=f"warning: Skipping SSH agent forwarding: socket not found ({missing}).\n")

    @unittest.skipUnless(sys.platform == "darwin", "Docker Desktop on macOS")
    def test_macos_ssh_modes(self):
        agent = "/run/host-services/ssh-auth.sock"
        for mode, flags in (
            ("1", ["--mount", f"type=bind,source={agent},target={agent}",
                   "-e", f"SSH_AUTH_SOCK={agent}"]),
            ("relay", ["-e", "DEVBOX_SSH_RELAY=1", "-e", "SSH_AUTH_SOCK=/tmp/ssh-agent.sock"]),
        ):
            with self.subTest(mode=mode):
                self.env["DEVBOX_SSH_AGENT"] = mode
                self.check_cli(["start"], [
                    lookup(result=""), docker("image", "inspect", IDE),
                    create("devbox", self.ide_mounts() + flags, IDE, out=NEW), docker("start", NEW),
                ], out=f"Started devbox with {IDE}.\n")

    def test_update_unchanged_reuses_container(self):
        image = f"{REPO}:dev-jfi"
        self.check_cli(["update"], [
            lookup(), inspect("Config.Image", image), docker("pull", image),
            inspect("Image", "sha256:a"),
            docker("image", "inspect", "--format", "{{.Id}}", image, out="sha256:a"),
            docker("start", OLD),
        ], out=f"devbox is already using the latest image for {image}.\n")

    def test_purge_eof_cancels_before_removing_anything(self):
        self.check_cli(["uninstall", "--purge"], [
            docker("volume", "ls", "-q", out="devbox-local\ndevbox-local-backup\n"),
            docker("container", "ls", "-aq", "--no-trunc", "--filter", "name=^/devbox$"),
            docker("image", "ls", "--no-trunc", "--format", "{{.ID}}", IDE),
        ], out="Delete volume: devbox-local\n"
               "Host files are preserved. Unsaved work and container-only changes will be lost.\n"
               "Permanently delete the listed resources, including volume data? Type PURGE: Cancelled.\n")

    def test_recreate_preserves_inspect_failure(self):
        self.check_cli(["recreate"], [
            lookup(), inspect("Config.Image", IDE), inspect("Image", "sha256:a"),
            docker("image", "inspect", "--format", "{{.Id}}", IDE, code=125, err="offline\n"),
        ], code=125, err="offline\n")

    def test_recreate_refuses_changed_tag_before_stopping(self):
        self.check_cli(["recreate"], [
            lookup(), inspect("Config.Image", IDE), inspect("Image", "sha256:a"),
            docker("image", "inspect", "--format", "{{.Id}}", IDE, out="sha256:b"),
        ], code=1, err="Error: the local tag has changed; run " +
            self.binary + " update to deploy the new image.\n")

    def test_recreate_and_update_recheck_image_before_replacement(self):
        for action in ("recreate", "update"):
            with self.subTest(action=action):
                steps = [lookup(), inspect("Config.Image", IDE)]
                local = "sha256:a"
                if action == "update":
                    steps.append(docker("pull", IDE))
                    local = "sha256:b"
                steps.extend([
                    inspect("Image", "sha256:a"),
                    docker("image", "inspect", "--format", "{{.Id}}", IDE, out=local),
                    inspect("State.Running", "false"), docker("rename", OLD, BACKUP),
                    create("devbox", self.ide_mounts(), IDE, out=NEW),
                    docker("start", NEW), volume_layout(OLD), docker("rm", "-v", OLD),
                ])
                self.check_cli([action], steps, out=f"Started devbox with {IDE}.\n")

    def test_edited_mounts_are_validated_before_replacement(self):
        del self.env["DEVBOX_WORKSPACE"]
        self.config.write_text("DEVBOX_WORKSPACE=projects\n")
        steps = [lookup(), inspect("Config.Image", IDE), docker("pull", f"{REPO}:main")]
        self.check_cli(["switch", "main"], steps, code=1,
                       err="Error: expected an absolute path: projects\n")
        self.env["DEVBOX_WORKSPACE"] = self.workspace
        self.env["DEVBOX_HOST_HOME"] = "/bad:path"
        self.check_cli(["switch", "main"], steps, code=1,
                       err="Error: expected a path without colons or line breaks.\n")

    def test_invalid_settings_do_not_stop_current_container(self):
        self.env_file.unlink()
        self.check_cli(["switch", "main"], [
            lookup(), inspect("Config.Image", IDE), docker("pull", f"{REPO}:main"),
        ], code=1, err=f"Error: environment file not found or unreadable: {self.env_file}\n")

    def test_note_switch_preserves_vault_and_editor_volume(self):
        vault = self.home / "vault"
        vault.mkdir()
        self.env["DEVBOX_NOTES_WORKSPACE"] = str(vault)
        mounts = ["-v", "devbox-note-local:/home/dev/.local",
                  "--mount", f"type=bind,source={vault},target=/notes"]
        for previous, tag in (("notes", "preview-notes"), ("preview-notes", "notes"),
                              ("notes", "notes-v2.0.0")):
            with self.subTest(tag=tag):
                current = f"{REPO}:{previous}"
                image = f"{REPO}:{tag}"
                layout = volume_layout(OLD)
                layout["out"] = f"{current}\ndevbox-note-local /home/dev/.local\n"
                self.check_cli(["note", "switch", tag], [
                    lookup("devbox-note"), inspect("Config.Image", current), docker("pull", image),
                    inspect("State.Running", "true"), docker("stop", OLD),
                    docker("rename", OLD, f"devbox-note-backup-{OLD}"),
                    create("devbox-note", mounts, image, out=NEW), docker("start", NEW),
                    layout, docker("rm", OLD),
                ], out=f"Started devbox-note with {image}.\n")

    def test_note_update_keeps_preview_tag(self):
        image = f"{REPO}:preview-notes"
        self.check_cli(["note", "update"], [
            lookup("devbox-note"), inspect("Config.Image", image), docker("pull", image),
            inspect("Image", "sha256:a"),
            docker("image", "inspect", "--format", "{{.Id}}", image, out="sha256:a"),
            docker("start", OLD),
        ], out=f"devbox-note is already using the latest image for {image}.\n")

    def test_switch_removes_old_container_only_after_start(self):
        image = f"{REPO}:preview-ide"
        self.check_cli(["switch", "preview-ide"], [
            lookup(), inspect("Config.Image", IDE), docker("pull", image),
            inspect("State.Running", "true"), docker("stop", OLD),
            docker("rename", OLD, BACKUP), create("devbox", self.ide_mounts(), image, out=NEW),
            docker("start", NEW), volume_layout(OLD, "custom /data"), docker("rm", OLD),
        ], out=f"Started devbox with {image}.\n")

    def test_failed_rename_restarts_previous_container(self):
        image = f"{REPO}:dev-jfi"
        self.check_cli(["switch", "dev-jfi"], [
            lookup(), inspect("Config.Image", IDE), docker("pull", image),
            inspect("State.Running", "true"), docker("stop", OLD),
            docker("rename", OLD, BACKUP, code=1, err="name conflict\n"),
            docker("start", OLD),
        ], code=1, err="name conflict\n")

    def test_failed_creation_reports_failed_rollback(self):
        image = f"{REPO}:dev-jfi"
        self.check_cli(["switch", "dev-jfi"], [
            lookup(), inspect("Config.Image", IDE), docker("pull", image),
            inspect("State.Running", "false"), docker("rename", OLD, BACKUP),
            create("devbox", self.ide_mounts(), image, code=1, err="create failed\n"),
            docker("rename", OLD, "devbox", code=1),
        ], code=1, err=f"create failed\nError: could not restore the previous container's name ({BACKUP}).\n")

    def test_failed_start_restores_name_and_previous_running_state(self):
        image = f"{REPO}:dev-jfi"
        for running in (True, False):
            with self.subTest(running=running):
                steps = [lookup(), inspect("Config.Image", IDE), docker("pull", image),
                         inspect("State.Running", str(running).lower())]
                if running:
                    steps.append(docker("stop", OLD))
                steps.extend([
                    docker("rename", OLD, BACKUP),
                    create("devbox", self.ide_mounts(), image, out=NEW),
                    docker("start", NEW, code=1, err="start failed\n"),
                    volume_layout(NEW), docker("rm", "-f", "-v", NEW), docker("rename", OLD, "devbox"),
                ])
                if running:
                    steps.append(docker("start", OLD))
                self.check_cli(["switch", "dev-jfi"], steps, code=1,
                               err="start failed\nwarning: The previous container was restored.\n")


if __name__ == "__main__":
    unittest.main()
