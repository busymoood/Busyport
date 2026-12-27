use nix::{
    sys::signal::{Signal, kill},
    unistd::Pid,
};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::symlink,
    path::PathBuf,
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

fn root() -> PathBuf {
    env::var_os("AI_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| env!("CARGO_MANIFEST_DIR").into())
}

struct Fixture {
    _temp: TempDir,
    repo: PathBuf,
    bin: PathBuf,
    home: PathBuf,
    data: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        Self::setup(false)
    }

    fn setup(custom_registry: bool) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let bin = base.join("ai-actions");
        let repo = base.join("repo");
        let home = base.join("home");
        let data = base.join("data");
        let roles = base.join("aichat/roles");
        for dir in [&bin, &repo, &home, &data, &roles] {
            fs::create_dir_all(dir).unwrap();
        }
        for entry in fs::read_dir(root().join("../aichat/roles")).unwrap() {
            let entry = entry.unwrap();
            symlink(entry.path(), roles.join(entry.file_name())).unwrap();
        }
        fs::copy(root().join("actions.json"), bin.join("actions.json")).unwrap();
        let binary = env::var_os("AI_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_busyport-ai").into());
        if custom_registry {
            fs::copy(binary, bin.join("busyport-ai")).unwrap();
        } else {
            symlink(binary, bin.join("busyport-ai")).unwrap();
        }
        symlink(
            env::var_os("AI_TEST_FAKE").unwrap_or_else(|| env!("CARGO_BIN_EXE_fake-aichat").into()),
            bin.join("aichat"),
        )
        .unwrap();
        Self {
            repo,
            bin,
            home,
            data,
            _temp: temp,
        }
    }

    fn command(&self, name: &str) -> Command {
        let mut cmd = Command::new(name);
        cmd.current_dir(&self.repo)
            .env_clear()
            .env("HOME", &self.home)
            .env(
                "PATH",
                format!("{}:{}", self.bin.display(), env::var("PATH").unwrap()),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("LC_ALL", "C")
            .env("AI_TEST_DATA", &self.data)
            .env("AICHAT_CONFIG_DIR", self.home.join("aichat"));
        cmd
    }
    fn git(&self, args: &[&str]) {
        let out = self.command("git").args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    fn init(&self) {
        self.git(&["init", "-b", "main"]);
        self.git(&["config", "user.name", "Busyport Test"]);
        self.git(&["config", "user.email", "test@example.invalid"]);
        self.git(&["commit", "--allow-empty", "-m", "Initial commit"]);
    }
    fn feature(&self) {
        self.init();
        self.git(&["tag", "v1.0"]);
        self.git(&["checkout", "-b", "feature"]);
        fs::write(self.repo.join("feature.txt"), "committed feature\n").unwrap();
        self.git(&["add", "feature.txt"]);
        self.git(&["commit", "-m", "Feature title", "-m", "Feature rationale."]);
    }
    fn run(&self, args: &[&str], input: &str, vars: &[(&str, &str)]) -> Output {
        let mut child = self
            .command("busyport-ai")
            .args(args)
            .envs(vars.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Err(error) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
            // Invalid arguments can cause the CLI to exit before reading stdin.
            assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
        }
        child.wait_with_output().unwrap()
    }
    fn ok(&self, args: &[&str], input: &str) -> String {
        success(self.run(args, input, &[]))
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.data.join(name)).unwrap()
    }
    fn no_requests(&self) {
        assert!(!self.data.join("requests").exists());
    }
}

fn success(out: Output) -> String {
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}
fn failure(out: Output) -> String {
    assert!(!out.status.success() && out.stdout.is_empty(), "{out:?}");
    String::from_utf8(out.stderr).unwrap()
}
fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn list_doctor_and_disable() {
    let f = Fixture::new();
    let list = parse(&f.ok(&["list", "--json"], ""));
    let ids: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "doxygen",
            "rustdoc",
            "changelog",
            "explain",
            "commit",
            "improve-english",
            "custom",
            "merge-request"
        ]
    );
    assert!(f.ok(&["doctor"], "").contains("busyport-doxygen: bundled"));
    assert!(
        failure(f.run(
            &["run", "explain"],
            "code",
            &[("BUSYPORT_AI_DISABLED", "1")]
        ))
        .contains("disabled")
    );
    f.no_requests();
}

#[test]
fn registry_extensions_and_validation() {
    let f = Fixture::setup(true);
    let file = f.bin.join("actions.json");
    let mut reg = parse(&fs::read_to_string(&file).unwrap());
    let mut custom = reg["actions"][3].clone();
    custom["id"] = json!("teach");
    custom["role"] = json!("busyport-teach");
    fs::write(
        f.bin.join("../aichat/roles/busyport-teach.md"),
        "Explain as a teacher",
    )
    .unwrap();
    reg["actions"].as_array_mut().unwrap().push(custom.clone());
    fs::write(&file, reg.to_string()).unwrap();
    assert_eq!(parse(&f.ok(&["list", "--json"], ""))[8]["id"], "teach");
    assert_eq!(f.ok(&["run", "teach"], "code"), "A custom action.\n");
    for (field, value) in [
        ("id", json!("teach")),
        ("role", json!("absent")),
        ("output", json!([])),
        ("context", json!("shell")),
        ("timeout_seconds", json!(true)),
        ("extra", json!(1)),
    ] {
        let mut invalid = custom.clone();
        invalid["id"] = json!("unknown");
        invalid[field] = value;
        let mut bad = reg.clone();
        bad["actions"].as_array_mut().unwrap().push(invalid);
        fs::write(&file, bad.to_string()).unwrap();
        failure(f.run(&["list"], "", &[]));
    }
    fs::write(file, r#"{"version":1,"version":1,"actions":[]}"#).unwrap();
    failure(f.run(&["list"], "", &[]));
}

#[test]
fn code_round_trip() {
    let f = Fixture::new();
    let code = "int f(int x) { return x; }\n";
    assert!(f.ok(&["run", "doxygen"], code).starts_with("/**"));
    assert_eq!(f.read("stdin"), code);
    assert!(
        f.ok(&["run", "rustdoc"], "fn value() {}")
            .starts_with("///")
    );
}
#[test]
fn custom_prompt() {
    let f = Fixture::new();
    let prompt = "Résume en français : \"exemple\"";
    let selection = "first line\n{\"prompt\": \"nested\"}\n";
    for (args, input) in [
        (vec!["--prompt", prompt], selection.to_owned()),
        (vec!["--prompt-stdin"], format!("{prompt}\n{selection}")),
    ] {
        assert_eq!(
            f.ok(&[&["run", "custom"][..], &args].concat(), &input),
            "A custom action.\n"
        );
        assert_eq!(
            parse(&f.read("stdin")),
            json!({"prompt":prompt,"selection":selection})
        );
    }
    assert_eq!(f.read("requests"), "busyport-custom\n".repeat(2));
}
#[test]
fn invalid_custom_requests_do_not_reach_provider() {
    let f = Fixture::new();
    for (args, input) in [
        (vec!["custom"], "text"),
        (vec!["custom", "--prompt", "  "], "text"),
        (vec!["custom", "--prompt", "translate"], " "),
        (vec!["custom", "--prompt-stdin"], "\ntext"),
        (vec!["custom", "--prompt-stdin"], "translate"),
        (
            vec!["custom", "--prompt", "translate", "--max-input-bytes", "10"],
            "text",
        ),
        (vec!["explain", "--prompt", "translate"], "text"),
    ] {
        failure(f.run(&[&["run"][..], &args].concat(), input, &[]));
    }
    f.no_requests();
}
#[test]
fn improve_english_round_trip() {
    let f = Fixture::new();
    let source = "## Setup\n\nThe `busyport-ai list` command show the actions.\n";
    let revised = "## Setup\n\nThe `busyport-ai list` command lists the actions.";
    assert_eq!(
        success(f.run(
            &["run", "improve-english"],
            source,
            &[("AI_TEST_OUTPUT", revised)]
        )),
        format!("{revised}\n")
    );
    assert_eq!(f.read("requests"), "busyport-improve-english\n");
    assert_eq!(f.read("stdin"), source);
}
#[test]
fn reject_invalid_outputs() {
    let f = Fixture::new();
    for (action, output) in [
        ("doxygen", "```c\n/** Comment */\n```"),
        ("doxygen", "/** Comment */ int injected; /** Another */"),
        ("doxygen", "/** A *\\\n/ int injected; /** End */"),
        ("doxygen", "/** A *??/\n/ int injected; /** End */"),
        ("rustdoc", "/// Comment\n//// Ordinary comment"),
        ("rustdoc", "/// Comment\n\nfn injected() {}"),
        ("explain", "   "),
        ("explain", "bad\x1b"),
    ] {
        failure(f.run(&["run", action], "context", &[("AI_TEST_OUTPUT", output)]));
    }
}
#[test]
fn empty_and_oversized_input_never_reach_provider() {
    let f = Fixture::new();
    for (source, error) in [(" \n", "empty"), ("abcdef", "5-byte limit")] {
        assert!(
            failure(f.run(&["run", "explain", "--max-input-bytes", "5"], source, &[]))
                .contains(error)
        );
    }
    f.no_requests();
}
#[test]
fn numeric_overflow_is_reported_without_traceback() {
    let f = Fixture::new();
    let huge = "999999999999999999999999999999";
    for (flag, var) in [
        ("--timeout", "BUSYPORT_AI_TIMEOUT_SECONDS"),
        ("--max-input-bytes", "BUSYPORT_AI_MAX_INPUT_BYTES"),
    ] {
        for out in [
            f.run(&["run", "explain", flag, huge], "code", &[]),
            f.run(&["run", "explain"], "code", &[(var, huge)]),
        ] {
            assert_eq!(out.status.code(), Some(1));
            assert!(failure(out).contains("exceeds the supported range"));
        }
    }
    f.no_requests();
}
#[test]
fn timeout_and_redacted_provider_error() {
    let f = Fixture::new();
    assert!(
        failure(f.run(
            &["run", "explain", "--timeout", "1"],
            "code",
            &[("AI_TEST_DELAY", "10")]
        ))
        .contains("timed out")
    );
    let err = failure(f.run(
        &["run", "explain"],
        "code",
        &[("AI_TEST_ERROR", "api_key: private-secret")],
    ));
    assert!(err.contains("authentication failed") && !err.contains("private-secret"));
}

#[test]
fn timeout_covers_blocked_stdin() {
    let f = Fixture::new();
    let mut child = f
        .command("busyport-ai")
        .args(["run", "explain", "--timeout", "1"])
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _open_pipe = child.stdin.take().unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(5) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("deadline did not interrupt stdin");
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(failure(child.wait_with_output().unwrap()).contains("timed out"));
    f.no_requests();
}

#[test]
fn ignores_relative_path_entries() {
    let f = Fixture::new();
    symlink(f.bin.join("aichat"), f.repo.join("aichat")).unwrap();
    let out = Command::new(f.bin.join("busyport-ai"))
        .current_dir(&f.repo)
        .env_clear()
        .env("PATH", ":.:../ai-actions")
        .env("HOME", &f.home)
        .env("AI_TEST_DATA", &f.data)
        .args(["run", "explain"])
        .stdin(Stdio::from(
            fs::File::open(root().join("actions.json")).unwrap(),
        ))
        .output()
        .unwrap();
    assert!(failure(out).contains("aichat is not installed"));
    f.no_requests();
}
#[test]
fn termination_cancels_the_child() {
    let f = Fixture::new();
    let mut child = f
        .command("busyport-ai")
        .args(["run", "explain"])
        .env("AI_TEST_DELAY", "20")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"code").unwrap();
    let start = Instant::now();
    while !f.data.join("stdin").exists() {
        assert!(start.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(10));
    }
    let pid = Pid::from_raw(f.read("pid").parse().unwrap());
    kill(
        Pid::from_raw(child.id().try_into().unwrap()),
        Signal::SIGTERM,
    )
    .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(130));
    assert!(failure(out).contains("cancelled"));
    assert_eq!(kill(pid, None), Err(nix::errno::Errno::ESRCH));
}
#[test]
fn model_override_reaches_aichat() {
    let f = Fixture::new();
    let model = "openai:gpt-4o-mini";
    success(f.run(&["run", "explain"], "code", &[("AICHAT_MODEL", model)]));
    assert_eq!(parse(&f.read("env"))["AICHAT_MODEL"], model);
}
#[test]
#[ignore = "requires installed AIChat"]
fn bundled_providers_offline() {
    let f = Fixture::new();
    let query = |arg: &str| {
        success(
            Command::new("aichat")
                .env_clear()
                .env("PATH", env::var_os("PATH").unwrap())
                .env("HOME", &f.home)
                .env("AICHAT_CONFIG_FILE", root().join("../aichat/config.yaml"))
                .arg(arg)
                .output()
                .unwrap(),
        )
    };
    let info = query("--info");
    assert_eq!(
        info.lines()
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["model", "deepseek:deepseek-flash"]
    );
    let models = query("--list-models");
    for provider in ["deepseek", "openai", "claude", "gemini"] {
        assert!(
            models
                .lines()
                .any(|m| m.starts_with(&format!("{provider}:")))
        );
    }
}
#[test]
fn user_gitcommit_role_and_dotenv() {
    let f = Fixture::new();
    f.init();
    let config = f.home.join("aichat");
    fs::create_dir_all(config.join("roles")).unwrap();
    let role = config.join("roles/gitcommit.md");
    fs::write(&role, "Personal role\n").unwrap();
    fs::write(config.join(".env"),"DEEPSEEK_API_KEY = test-key\nAICHAT_SAVE=true\nAICHAT_FUNCTION_CALLING=true\nAICHAT_LOG_LEVEL=debug\n").unwrap();
    fs::write(f.repo.join("file"), "staged").unwrap();
    f.git(&["add", "file"]);
    fs::write(f.repo.join("file"), "unstaged confidential contents").unwrap();
    for _ in 0..2 {
        assert_eq!(f.ok(&["run", "commit"], ""), "feat(test): add fixture\n");
    }
    assert!(f.read("stdin").contains("+staged") && !f.read("stdin").contains("confidential"));
    assert_eq!(fs::read_to_string(role).unwrap(), "Personal role\n");
    assert_eq!(f.read("role"), "Personal role\n");
    assert_eq!(
        parse(&f.read("env")),
        json!({"AICHAT_SAVE":"false","AICHAT_FUNCTION_CALLING":"false","AICHAT_ENV_FILE":"/dev/null","AICHAT_LOG_LEVEL":"off","AICHAT_CONFIG_DIR":config,"DEEPSEEK_API_KEY":"test-key","AICHAT_MODEL":null})
    );
}
#[test]
fn changelog_and_git_failures() {
    let f = Fixture::new();
    f.init();
    assert!(failure(f.run(&["run", "commit"], "", &[])).contains("empty"));
    assert!(failure(f.run(&["run", "changelog"], "", &[])).contains("No accessible tag"));
    f.git(&["tag", "v1.0"]);
    assert_eq!(f.ok(&["suggest-range"], ""), "v1.0..HEAD\n");
    for range in [
        "v1.0..HEAD",
        "missing..HEAD",
        "--all..HEAD",
        "v1.0...HEAD",
        "v1.0..HEAD; touch surprised",
    ] {
        failure(f.run(&["run", "changelog", &format!("--range={range}")], "", &[]));
    }
    f.no_requests();
    f.git(&[
        "commit",
        "--allow-empty",
        "-m",
        "Feature title",
        "-m",
        "Description with $(touch surprised).",
    ]);
    assert!(
        f.ok(&["run", "changelog", "--cwd", f.repo.to_str().unwrap()], "")
            .starts_with("## [Unreleased]")
    );
    let context = f.read("stdin");
    assert!(
        context.contains("Title: Feature title")
            && context.contains("Description with $(touch surprised).")
    );
    assert!(!context.contains("Initial commit") && !f.repo.join("surprised").exists());
}
#[test]
fn changelog_merges_and_stats_are_opt_in() {
    let f = Fixture::new();
    f.feature();
    f.git(&["checkout", "main"]);
    f.git(&["merge", "--no-ff", "feature", "-m", "Merge feature branch"]);
    f.ok(&["run", "changelog"], "");
    let text = f.read("stdin");
    assert!(
        text.contains("Feature title")
            && !text.contains("Merge feature branch")
            && !text.contains("feature.txt")
    );
    f.ok(&["run", "changelog", "--include-merges", "--stat"], "");
    assert!(
        f.read("stdin").contains("Merge feature branch") && f.read("stdin").contains("feature.txt")
    );
}
#[test]
fn merge_request_uses_explicit_range_and_optional_evidence() {
    let f = Fixture::new();
    f.feature();
    f.git(&["checkout", "-b", "review-fixes"]);
    f.git(&["commit", "--allow-empty", "-m", "Follow-up"]);
    f.git(&["checkout", "feature"]);
    f.git(&[
        "merge",
        "--no-ff",
        "review-fixes",
        "-m",
        "Merge review fixes",
    ]);
    f.git(&["checkout", "main"]);
    fs::write(f.repo.join("target.txt"), "target only\n").unwrap();
    f.git(&["add", "target.txt"]);
    f.git(&["commit", "-m", "Target-only change"]);
    f.git(&["checkout", "feature"]);
    fs::write(f.repo.join("feature.txt"), "working copy only\n").unwrap();
    assert!(failure(f.run(&["run", "merge-request"], "", &[])).contains("--range TARGET..SOURCE"));
    f.no_requests();
    let args = ["run", "merge-request", "--range", "main..HEAD"];
    let draft = "# Summary\n\nAn editable draft.";
    assert_eq!(
        success(f.run(&args, "", &[("AI_TEST_OUTPUT", draft)])),
        format!("{draft}\n")
    );
    let history = f.read("stdin");
    assert!(history.contains("Feature rationale.") && history.contains("Merge review fixes"));
    assert!(!history.contains("Target-only change") && !history.contains("feature.txt"));
    let notes = "Validation: integration tests passed.\n";
    f.ok(&[&args[..], &["--diff", "--context-stdin"]].concat(), notes);
    let context = f.read("stdin");
    assert!(
        context.contains("Git diff from the merge base:") && context.contains("+committed feature")
    );
    assert!(!context.contains("target.txt") && !context.contains("working copy only"));
    assert!(context.ends_with(&format!(
        "Additional context supplied by the user:\n{notes}"
    )));
    assert!(
        failure(f.run(
            &[&args[..], &["--context-stdin", "--max-input-bytes", "512"]].concat(),
            &"a".repeat(512),
            &[]
        ))
        .contains("512-byte limit")
    );
    assert_eq!(f.read("requests"), "busyport-merge-request\n".repeat(2));
}
#[test]
#[ignore = "requires Neovim with installed parsers"]
fn neovim_headless() {
    let f = Fixture::new();
    f.init();
    f.git(&["tag", "v1.0"]);
    f.git(&["commit", "--allow-empty", "-m", "Feature title"]);
    let rtp = root().join("../../configs/neovim");
    let out = f
        .command("nvim")
        .args(["--headless", "-u", "NONE", "-i", "NONE", "-l"])
        .arg(root().join("tests/neovim.lua"))
        .env(
            "AI_TEST_NVIM_RTP",
            if rtp.is_dir() {
                rtp
            } else {
                root().join("../nvim")
            },
        )
        .env(
            "AI_TEST_NVIM_PARSERS",
            env::var_os("AI_TEST_NVIM_PARSERS").unwrap_or_default(),
        )
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}
