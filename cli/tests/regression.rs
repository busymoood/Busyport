//! Integration tests that exercise the compiled `busygo` binary.
//!
//! These tests run the simulated-Docker contract suite and the uninstall
//! script against the binary Cargo just built. They do not contact a real
//! Docker daemon and are safe to run on a developer machine.

use std::path::Path;
use std::process::Command;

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

/// Runs the Python contract suite with a fake Docker executable.
#[test]
fn cli_contract() {
    check("python3", &["-B", "tests/busygo/test_contract.py"]);
}

/// Runs the shell uninstall suite with a fake Docker executable.
#[test]
fn uninstall_with_simulated_docker() {
    check("bash", &["tests/busygo/test-busygo-uninstall.sh"]);
}
