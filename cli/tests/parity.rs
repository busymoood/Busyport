use std::path::Path;
use std::process::Command;

fn check(program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .env("BUSYGO_BIN", env!("CARGO_BIN_EXE_busygo-rs"))
        .status()
        .expect("launch BusyGo integration test");
    assert!(status.success(), "{program} {args:?}: {status}");
}

#[test]
fn cli_contract() {
    check("python3", &["-B", "tests/busygo/test_contract.py"]);
}

#[test]
fn uninstall_with_simulated_docker() {
    check("bash", &["script/test-busygo-uninstall.sh"]);
}
