//! Integration tests that exercise the compiled `busygo` binary.
//!
//! These tests run the simulated-Docker contract suite and the uninstall
//! script against the binary Cargo just built. They do not contact a real
//! Docker daemon and are safe to run on a developer machine.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs an external test helper from the repository root with the test binary.
fn check(program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("BUSYGO_BIN", env!("CARGO_BIN_EXE_busygo"))
        .status()
        .expect("launch BusyGo integration test");
    assert!(status.success(), "{program} {args:?}: {status}");
}

/// The version command works without Docker or a home directory.
#[test]
fn version_needs_neither_docker_nor_home() {
    let output = Command::new(env!("CARGO_BIN_EXE_busygo"))
        .env_remove("HOME")
        .env("PATH", "")
        .arg("--version")
        .output()
        .expect("run busygo --version");
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        concat!("busygo ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
    assert_eq!(output.stderr, b"");
}

/// Completion scripts work without Docker, a home directory, or PATH.
#[test]
fn completion_needs_neither_docker_nor_home() {
    for (shell, marker) in [
        ("zsh", "compdef _busygo busygo"),
        ("bash", "complete -o default -F _busygo_completion busygo"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_busygo"))
            .env_remove("HOME")
            .env("PATH", "")
            .args(["completion", shell])
            .output()
            .expect("run busygo completion");
        assert!(output.status.success(), "{shell}: {output:?}");
        assert_eq!(output.stderr, b"", "{shell}: unexpected stderr");
        let script = String::from_utf8(output.stdout).expect("completion script is UTF-8");
        assert!(!script.is_empty(), "{shell}: empty completion script");
        assert!(script.contains(marker), "{shell}: missing registration");
    }
}

/// Generated completion scripts pass the shell's syntax checker when present.
#[test]
fn completion_scripts_have_valid_shell_syntax() {
    for shell in ["zsh", "bash"] {
        let available = Command::new("sh")
            .args(["-c", &format!("command -v {shell}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if !available {
            continue;
        }
        let script = Command::new(env!("CARGO_BIN_EXE_busygo"))
            .args(["completion", shell])
            .output()
            .expect("run busygo completion");
        assert!(script.status.success());
        let mut checker = Command::new(shell)
            .arg("-n")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("launch {shell} -n: {error}"));
        checker
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(&script.stdout)
            .expect("write completion script");
        let checked = checker
            .wait_with_output()
            .expect("wait for shell syntax check");
        assert!(
            checked.status.success(),
            "{shell} -n failed: {}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
}

/// Runs the Python contract suite with a fake Docker executable.
#[test]
fn cli_contract() {
    check("python3", &["-B", "tests/busygo/test_contract.py"]);
}

#[test]
fn workspace_contract() {
    check("python3", &["-B", "tests/busygo/test_workspaces.py"]);
}

/// Runs the shell uninstall suite with a fake Docker executable.
#[test]
fn uninstall_with_simulated_docker() {
    check("bash", &["tests/busygo/test-busygo-uninstall.sh"]);
}
