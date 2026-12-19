use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitCode, ExitStatus, Stdio};

use anyhow::{Context, Result};

use crate::args::Profile;

pub(crate) fn docker(args: &[&str]) -> Command {
    let mut cmd = Command::new("docker");
    cmd.args(args);
    cmd
}

// Docker already wrote its diagnostic to the inherited stderr.
#[derive(Debug)]
pub(crate) struct Reported(pub(crate) ExitCode);

impl std::fmt::Display for Reported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("docker command failed")
    }
}

pub(crate) fn normalize_failure(error: anyhow::Error) -> anyhow::Error {
    if error.is::<Reported>() {
        anyhow::Error::msg(Reported(ExitCode::FAILURE))
    } else {
        error
    }
}

fn check(status: ExitStatus) -> Result<()> {
    if !status.success() {
        let code = status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap_or(1));
        return Err(anyhow::Error::msg(Reported(ExitCode::from(
            u8::try_from(code).unwrap_or(1),
        ))));
    }
    Ok(())
}

pub(crate) fn run(cmd: &mut Command) -> Result<()> {
    check(cmd.status().context("running docker")?)
}

pub(crate) fn quiet(args: &[&str]) -> Result<()> {
    run(docker(args).stdout(Stdio::null()))
}

pub(crate) fn capture(cmd: &mut Command) -> Result<String> {
    let output = cmd
        .stderr(Stdio::inherit())
        .output()
        .context("running docker")?;
    check(output.status)?;
    Ok(String::from_utf8(output.stdout)?
        .trim_end_matches('\n')
        .to_owned())
}

pub(crate) fn query(args: &[&str]) -> Result<String> {
    capture(&mut docker(args))
}

pub(crate) fn create_and_start(cmd: &mut Command) -> Result<()> {
    let id = capture(cmd).map_err(normalize_failure)?;
    if let Err(err) = quiet(&["start", &id]) {
        if quiet(&["rm", "-f", &id]).is_err() {
            eprintln!("Could not remove container {id}.");
        }
        return Err(normalize_failure(err));
    }
    Ok(())
}

pub(crate) fn shell(profile: Profile, args: Vec<OsString>) -> Result<()> {
    let mut cmd = docker(&["exec", "-i"]);
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        cmd.arg("-t");
    }
    cmd.args(["-w", profile.workdir(), profile.name()]);
    if args.is_empty() {
        cmd.arg("zsh");
    } else {
        cmd.args(args);
    }
    Err(cmd.exec().into())
}
