use std::path::Path;
use std::process::Command;

fn check(program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("BUSYGO_BIN", env!("CARGO_BIN_EXE_busygo"))
        .status()
        .expect("launch BusyGo integration test");
    assert!(status.success(), "{program} {args:?}: {status}");
}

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

#[test]
fn cli_contract() {
    check("python3", &["-B", "tests/busygo/test_contract.py"]);
}

#[test]
fn uninstall_with_simulated_docker() {
    check("bash", &["tests/busygo/test-busygo-uninstall.sh"]);
}
