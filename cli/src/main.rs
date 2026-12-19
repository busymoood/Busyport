mod args;

use std::env;
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use args::Action;

fn lock(home: &Path) -> Result<File> {
    let dir = home.join(".config/devbox");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(dir.join("busygo.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(fs::TryLockError::WouldBlock) => bail!("another command is already running."),
        Err(fs::TryLockError::Error(err)) => Err(err.into()),
    }
}

fn run() -> Result<()> {
    let mut args = env::args_os();
    let program = args.next().context("missing executable name")?;
    let (_, action) = args::parse(&program.to_string_lossy(), args.collect())?;
    if action == Action::Help {
        print!("{}", include_str!("help.txt"));
        return Ok(());
    }
    let home = env::var_os("HOME").context("HOME is unset")?;
    let _guard = action
        .mutates()
        .then(|| lock(Path::new(&home)))
        .transpose()?;
    bail!("command not yet ported")
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
