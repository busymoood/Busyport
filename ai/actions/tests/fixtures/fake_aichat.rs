use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
    thread,
    time::Duration,
};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args.len(), 3);
    assert_eq!(args[0], "-r");
    assert_eq!(args[2], "-S");
    let role = &args[1];
    let dir = PathBuf::from(env::var_os("AI_TEST_DATA").unwrap());
    let file = PathBuf::from(env::var_os("AICHAT_ROLES_DIR").unwrap()).join(format!("{role}.md"));
    fs::copy(file, dir.join("role")).unwrap();
    let mut calls = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("requests"))
        .unwrap();
    writeln!(calls, "{role}").unwrap();
    let keys = [
        "AICHAT_SAVE",
        "AICHAT_FUNCTION_CALLING",
        "AICHAT_ENV_FILE",
        "AICHAT_LOG_LEVEL",
        "AICHAT_CONFIG_DIR",
        "AICHAT_MODEL",
        "DEEPSEEK_API_KEY",
    ];
    let values: serde_json::Value = keys
        .into_iter()
        .map(|k| (k, serde_json::json!(env::var(k).ok())))
        .collect();
    fs::write(dir.join("env"), values.to_string()).unwrap();
    fs::write(dir.join("pid"), std::process::id().to_string()).unwrap();
    io::copy(
        &mut io::stdin(),
        &mut fs::File::create(dir.join("stdin")).unwrap(),
    )
    .unwrap();
    if let Ok(delay) = env::var("AI_TEST_DELAY") {
        thread::sleep(Duration::from_secs_f64(delay.parse().unwrap()));
    }
    if let Ok(error) = env::var("AI_TEST_ERROR") {
        eprintln!("{error}");
        return ExitCode::from(7);
    }
    let default = match role.as_str() {
        "busyport-doxygen" => "/** Adds a value.\n * @param[in] x The value.\n */",
        "busyport-rustdoc" => "/// Returns the value.\n///\n/// This is a draft.",
        "busyport-release-notes" => "## [Unreleased]\n\n### Added\n\n- A test fixture.",
        "busyport-explain" => "This code is a test fixture.",
        "gitcommit" => "feat(test): add fixture",
        _ => "A custom action.",
    };
    println!(
        "{}",
        env::var("AI_TEST_OUTPUT").as_deref().unwrap_or(default)
    );
    ExitCode::SUCCESS
}
