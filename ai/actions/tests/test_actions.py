import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import unittest


TESTS = Path(__file__).resolve().parent
ROOT = TESTS.parent


class ActionsTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name)
        self.bin = self.base / "bin"
        self.bin.mkdir()
        self.home = self.base / "home"
        self.home.mkdir()
        self.repo = self.base / "repo"
        self.repo.mkdir()
        self.data = self.base / "data"
        self.data.mkdir()
        self.cli = self.bin / "busyport-ai"
        self.cli.symlink_to(ROOT / "busyport-ai")
        fake = self.bin / "aichat"
        shutil.copyfile(TESTS / "fake_aichat.py", fake)
        fake.chmod(0o755)
        self.env = {
            "PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}",
            "HOME": str(self.home),
            "GIT_CONFIG_NOSYSTEM": "1",
            "LC_ALL": "C",
            "AI_TEST_DATA": str(self.data),
            "AICHAT_CONFIG_DIR": str(self.home / "aichat"),
        }

    def run_ai(self, *args, source="", env=None, executable=None):
        return subprocess.run(
            [executable or self.cli, *args],
            input=source, cwd=self.repo, env=self.env | (env or {}),
            text=True, capture_output=True, timeout=10,
        )

    def git(self, *args):
        return subprocess.run(
            ["git", "-C", self.repo, *args], env=self.env, check=True, text=True, capture_output=True,
        ).stdout

    def init_repo(self):
        self.git("init", "-b", "main")
        self.git("config", "user.name", "Busyport Test")
        self.git("config", "user.email", "test@example.invalid")
        self.git("commit", "--allow-empty", "-m", "Initial commit")

    def assert_no_requests(self):
        self.assertFalse((self.data / "requests").exists())

    def test_list_doctor_and_disable(self):
        result = self.run_ai("list", "--json")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual([entry["id"] for entry in json.loads(result.stdout)],
                         ["doxygen", "rustdoc", "changelog", "explain", "commit", "improve-english", "custom", "merge-request"])
        self.assertIn("busyport-doxygen: bundled", self.run_ai("doctor").stdout)
        result = self.run_ai("run", "explain", source="some code", env={"BUSYPORT_AI_DISABLED": "1"})
        self.assertIn("disabled", result.stderr)
        self.assert_no_requests()

    def test_registry_extensions_and_validation(self):
        roots = self.base / "custom"
        cli_dir = roots / "ai-actions"
        cli_dir.mkdir(parents=True)
        shutil.copytree(ROOT.parent / "aichat" / "roles", roots / "aichat" / "roles")
        script = cli_dir / "busyport-ai"
        shutil.copy2(ROOT / "busyport-ai", script)
        registry_path = cli_dir / "actions.json"
        registry = json.loads((ROOT / "actions.json").read_text())
        custom = registry["actions"][3] | {"id": "teach", "role": "busyport-teach"}
        (roots / "aichat" / "roles" / "busyport-teach.md").write_text("Explain this as a teacher.")
        registry["actions"].append(custom)
        registry_path.write_text(json.dumps(registry))
        listing = self.run_ai("list", "--json", executable=script)
        self.assertIn("teach", [entry["id"] for entry in json.loads(listing.stdout)])
        self.assertEqual(self.run_ai("run", "teach", source="code", executable=script).stdout, "A custom action.\n")
        for invalid in (
            custom,
            custom | {"id": "unknown", "role": "absent"},
            custom | {"id": "unknown", "output": []},
            custom | {"id": "unknown", "context": "shell"},
            custom | {"id": "unknown", "timeout_seconds": True},
        ):
            registry_path.write_text(json.dumps(registry | {"actions": [*registry["actions"], invalid]}))
            self.assertNotEqual(self.run_ai("list", executable=script).returncode, 0)

    def test_code_round_trip(self):
        result = self.run_ai("run", "doxygen", source="int f(int x) { return x; }\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(result.stdout.startswith("/**"))
        self.assertEqual((self.data / "stdin").read_text(), "int f(int x) { return x; }\n")
        self.assertEqual(result.stderr, "")
        self.assertTrue(self.run_ai("run", "rustdoc", source="fn value() {}").stdout.startswith("///"))

    def test_custom_prompt(self):
        prompt = 'Résume en français : "exemple"'
        selection = 'first line\n{"prompt": "nested"}\n'
        for flags, source in [
            (["--prompt", prompt], selection),
            (["--prompt-stdin"], prompt + "\n" + selection),
        ]:
            result = self.run_ai("run", "custom", *flags, source=source)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads((self.data / "stdin").read_text()),
                             {"prompt": prompt, "selection": selection})
            self.assertEqual(result.stdout, "A custom action.\n")
        self.assertEqual((self.data / "requests").read_text().splitlines(), ["busyport-custom"] * 2)

    def test_invalid_custom_requests_do_not_reach_provider(self):
        for args, source in [
            (["custom"], "text"),
            (["custom", "--prompt", "   "], "text"),
            (["custom", "--prompt", "translate"], "  "),
            (["custom", "--prompt-stdin"], "\ntext"),
            (["custom", "--prompt-stdin"], "translate"),
            (["custom", "--prompt", "translate", "--max-input-bytes", "10"], "text"),
            (["explain", "--prompt", "translate"], "text"),
        ]:
            with self.subTest(args=args):
                self.assertNotEqual(self.run_ai("run", *args, source=source).returncode, 0)
        self.assert_no_requests()

    def test_improve_english_round_trip(self):
        source = "## Setup\n\nThe `busyport-ai list` command show the actions.\n"
        revised = "## Setup\n\nThe `busyport-ai list` command lists the actions."
        result = self.run_ai("run", "improve-english", source=source, env={"AI_TEST_OUTPUT": revised})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, revised + "\n")
        self.assertEqual((self.data / "requests").read_text(), "busyport-improve-english\n")
        self.assertEqual((self.data / "stdin").read_text(), source)

    def test_reject_invalid_outputs(self):
        for action, output in (
            ("doxygen", "```c\n/** Comment */\n```"),
            ("doxygen", "/** Comment */ int injected; /** Another */"),
            ("doxygen", "/** A *\\\n/ int injected; /** End */"),
            ("doxygen", "/** A *??/\n/ int injected; /** End */"),
            ("rustdoc", "/// Comment\n//// Ordinary comment"),
            ("rustdoc", "/// Comment\n\nfn injected() {}"),
            ("explain", "   "),
        ):
            with self.subTest(output=output):
                result = self.run_ai("run", action, source="context", env={"AI_TEST_OUTPUT": output})
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")

    def test_empty_and_oversized_input_never_reach_provider(self):
        for source in (" \n", "abcdef"):
            result = self.run_ai("run", "explain", "--max-input-bytes", "5", source=source)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("empty" if source.isspace() else "5-byte limit", result.stderr)
        self.assert_no_requests()

    def test_numeric_overflow_is_reported_without_traceback(self):
        huge = "9" * 30
        for option, variable in (("--timeout", "BUSYPORT_AI_TIMEOUT_SECONDS"),
                                 ("--max-input-bytes", "BUSYPORT_AI_MAX_INPUT_BYTES")):
            for args, env in (([option, huge], {}), ([], {variable: huge})):
                result = self.run_ai("run", "explain", *args, source="code", env=env)
                self.assertEqual(result.returncode, 1)
                self.assertIn("exceeds the supported range", result.stderr)
                self.assertNotIn("Traceback", result.stderr)
        self.assert_no_requests()

    def test_timeout_and_redacted_provider_error(self):
        result = self.run_ai("run", "explain", "--timeout", "1", source="code", env={"AI_TEST_DELAY": "10"})
        self.assertIn("timed out", result.stderr)
        result = self.run_ai("run", "explain", source="code", env={"AI_TEST_ERROR": "api_key: private-secret"})
        self.assertIn("authentication failed", result.stderr)
        self.assertNotIn("private-secret", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_termination_cancels_the_child(self):
        process = subprocess.Popen(
            [self.cli, "run", "explain"], cwd=self.repo, env=self.env | {"AI_TEST_DELAY": "20"},
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        try:
            process.stdin.write(b"code")
            process.stdin.close()
            process.stdin = None
            deadline = time.monotonic() + 5
            while not (self.data / "stdin").exists() and time.monotonic() < deadline:
                time.sleep(0.01)
            self.assertTrue((self.data / "stdin").exists())
            process.terminate()
            stdout, stderr = process.communicate(timeout=5)
            self.assertEqual(process.returncode, 130)
            self.assertEqual(stdout, b"")
            self.assertIn(b"cancelled", stderr)
        finally:
            if process.poll() is None:
                process.kill()
                process.communicate()

    def test_model_override_reaches_aichat(self):
        model = "openai:gpt-4o-mini"
        result = self.run_ai("run", "explain", source="code", env={"AICHAT_MODEL": model})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads((self.data / "env").read_text())["AICHAT_MODEL"], model)

    @unittest.skipUnless(shutil.which("aichat"), "AIChat is not installed")
    def test_bundled_providers_offline(self):
        env = {"HOME": str(self.home), "AICHAT_CONFIG_FILE": str(ROOT.parent / "aichat/config.yaml")}
        binary = shutil.which("aichat")
        info = subprocess.check_output([binary, "--info"], env=env, text=True)
        self.assertEqual(info.splitlines()[0].split(), ["model", "deepseek:deepseek-flash"])
        models = subprocess.check_output([binary, "--list-models"], env=env, text=True).splitlines()
        for provider in ("deepseek", "openai", "claude", "gemini"):
            self.assertTrue(any(model.startswith(provider + ":") for model in models), provider)

    def test_user_gitcommit_role_and_dotenv(self):
        self.init_repo()
        config = Path(self.env["AICHAT_CONFIG_DIR"])
        roles = config / "roles"
        roles.mkdir(parents=True)
        role = roles / "gitcommit.md"
        role.write_text("Personal role\n")
        (config / ".env").write_text(
            "DEEPSEEK_API_KEY = test-key\nAICHAT_SAVE=true\nAICHAT_FUNCTION_CALLING=true\nAICHAT_LOG_LEVEL=debug\n"
        )
        (self.repo / "file").write_text("staged")
        self.git("add", "file")
        (self.repo / "file").write_text("unstaged confidential contents")
        for _ in range(2):
            self.assertEqual(self.run_ai("run", "commit").stdout, "feat(test): add fixture\n")
        self.assertIn("+staged", (self.data / "stdin").read_text())
        self.assertNotIn("confidential", (self.data / "stdin").read_text())
        self.assertEqual(role.read_text(), "Personal role\n")
        self.assertEqual((self.data / "role").read_text(), role.read_text())
        self.assertEqual(json.loads((self.data / "env").read_text()), {
            "AICHAT_SAVE": "false", "AICHAT_FUNCTION_CALLING": "false", "AICHAT_ENV_FILE": os.devnull,
            "AICHAT_LOG_LEVEL": "off", "AICHAT_CONFIG_DIR": str(config), "DEEPSEEK_API_KEY": "test-key",
            "AICHAT_MODEL": None,
        })

    def test_changelog_and_git_failures(self):
        self.init_repo()
        self.assertIn("empty", self.run_ai("run", "commit").stderr)
        self.assertIn("No accessible tag", self.run_ai("run", "changelog").stderr)
        self.git("tag", "v1.0")
        self.assertEqual(self.run_ai("suggest-range").stdout, "v1.0..HEAD\n")
        for git_range in ("v1.0..HEAD", "missing..HEAD", "--all..HEAD", "v1.0...HEAD", "v1.0..HEAD; touch surprised"):
            result = self.run_ai("run", "changelog", "--range=" + git_range)
            self.assertNotEqual(result.returncode, 0)
        self.assert_no_requests()
        self.assertFalse((self.repo / "surprised").exists())
        self.git("commit", "--allow-empty", "-m", "Feature title", "-m", "Description with $(touch surprised).")
        result = self.run_ai("run", "changelog", "--cwd", str(self.repo))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(result.stdout.startswith("## [Unreleased]"))
        context = (self.data / "stdin").read_text()
        self.assertIn("Title: Feature title", context)
        self.assertIn("Description with $(touch surprised).", context)
        self.assertNotIn("Initial commit", context)
        self.assertFalse((self.repo / "surprised").exists())

    def test_changelog_merges_and_stats_are_opt_in(self):
        self.init_repo()
        self.git("tag", "v1.0")
        self.git("checkout", "-b", "feature")
        (self.repo / "new-feature.txt").write_text("feature\n")
        self.git("add", "new-feature.txt")
        self.git("commit", "-m", "New feature")
        self.git("checkout", "main")
        self.git("merge", "--no-ff", "feature", "-m", "Merge feature branch")
        result = self.run_ai("run", "changelog")
        self.assertEqual(result.returncode, 0, result.stderr)
        context = (self.data / "stdin").read_text()
        self.assertIn("New feature", context)
        self.assertNotIn("Merge feature branch", context)
        self.assertNotIn("new-feature.txt", context)
        result = self.run_ai("run", "changelog", "--include-merges", "--stat")
        self.assertEqual(result.returncode, 0, result.stderr)
        context = (self.data / "stdin").read_text()
        self.assertIn("Merge feature branch", context)
        self.assertIn("new-feature.txt", context)

    def test_merge_request_uses_explicit_range_and_optional_evidence(self):
        self.init_repo()
        self.git("tag", "v1.0")
        self.git("checkout", "-b", "feature")
        (self.repo / "feature.txt").write_text("committed feature\n")
        self.git("add", "feature.txt")
        self.git("commit", "-m", "Feature title", "-m", "Feature rationale.")
        self.git("checkout", "-b", "review-fixes")
        self.git("commit", "--allow-empty", "-m", "Follow-up")
        self.git("checkout", "feature")
        self.git("merge", "--no-ff", "review-fixes", "-m", "Merge review fixes")
        self.git("checkout", "main")
        (self.repo / "target.txt").write_text("target only\n")
        self.git("add", "target.txt")
        self.git("commit", "-m", "Target-only change")
        self.git("checkout", "feature")
        (self.repo / "feature.txt").write_text("working copy only\n")

        self.assertIn("--range TARGET..SOURCE", self.run_ai("run", "merge-request").stderr)
        self.assert_no_requests()
        run = ("run", "merge-request", "--range", "main..HEAD")
        draft = "# Summary\n\nAn editable draft."
        result = self.run_ai(*run, env={"AI_TEST_OUTPUT": draft})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, draft + "\n")
        self.assertEqual((self.data / "requests").read_text(), "busyport-merge-request\n")
        history = (self.data / "stdin").read_text()
        self.assertIn("Feature rationale.", history)
        self.assertIn("Merge review fixes", history)
        self.assertNotIn("Target-only change", history)
        self.assertNotIn("feature.txt", history)

        notes = "Validation: integration tests passed.\n"
        result = self.run_ai(*run, "--diff", "--context-stdin", source=notes)
        self.assertEqual(result.returncode, 0, result.stderr)
        context = (self.data / "stdin").read_text()
        self.assertIn("Git diff from the merge base:", context)
        self.assertIn("+committed feature", context)
        self.assertNotIn("target.txt", context)
        self.assertNotIn("working copy only", context)
        self.assertTrue(context.endswith("Additional context supplied by the user:\n" + notes))

        result = self.run_ai(*run, "--context-stdin", "--max-input-bytes", "512", source="a" * 512)
        self.assertIn("512-byte limit", result.stderr)
        self.assertEqual((self.data / "requests").read_text().splitlines(), ["busyport-merge-request"] * 2)

    def test_neovim_headless(self):
        self.init_repo()
        self.git("tag", "v1.0")
        self.git("commit", "--allow-empty", "-m", "Feature title")
        rtp = ROOT.parent.parent / "configs" / "neovim"
        if not rtp.is_dir():
            rtp = ROOT.parent / "nvim"
        env = self.env | {"AI_TEST_NVIM_RTP": str(rtp), "AI_TEST_NVIM_PARSERS": os.environ.get("AI_TEST_NVIM_PARSERS", "")}
        result = subprocess.run(
            ["nvim", "--headless", "-u", "NONE", "-i", "NONE", "-l", str(TESTS / "neovim.lua")],
            cwd=self.repo, env=env, text=True, capture_output=True, timeout=60,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
