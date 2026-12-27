//! BusyGo is the host-side command-line tool for running Busyport.
//!
//! The CLI manages three Docker profiles: the standard IDE, the Rust IDE and
//! the dedicated Notes workspace. It reads settings from environment variables
//! and `~/.config/devbox/config`, translates high-level commands into Docker
//! CLI calls, and keeps user data in bind mounts and named volumes.
//!
//! Command-line parsing lives in [`args`], configuration in [`config`],
//! profile-specific mounts in [`profile`], Docker process helpers in
//! [`mod@docker`], container replacement in [`replace`], status rendering in
//! [`status`], read-only diagnostics in [`doctor`] and cleanup in [`uninstall`].

mod args;
mod completion;
mod config;
mod console;
mod docker;
mod doctor;
mod exit;
mod git;
mod json;
mod profile;
mod replace;
mod status;
mod uninstall;
mod workspace;

use std::env;
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::process::{ExitCode, Stdio};

use anyhow::{Context, Result, bail, ensure};
use args::Action;
use config::Config;
use console::Console;
use docker::{create_and_start, docker, query, shell};
use profile::Settings;

/// Acquires the per-user lock that serializes mutating BusyGo commands.
///
/// The lock file lives at `~/.config/devbox/busygo.lock`. Its parent directory
/// is created with mode `0700` and the file with mode `0600`. The returned
/// [`File`] owns the advisory lock: the operating system releases it when the
/// file is dropped or the process exits, including while a shell is connected
/// if the caller already dropped the guard.
///
/// # Errors
///
/// Returns an error if the configuration directory or lock file cannot be
/// opened, or if another BusyGo process already holds the lock.
fn lock(home: &Path) -> Result<File> {
    let dir = home.join(".config/devbox");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .with_context(|| format!("creating {}", dir.display()))?;
    let path = dir.join("busygo.lock");
    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(fs::TryLockError::WouldBlock) => bail!("another command is already running."),
        Err(fs::TryLockError::Error(err)) => {
            Err(err).with_context(|| format!("locking {}", path.display()))
        }
    }
}

/// Parses the command line, loads settings and executes one BusyGo action.
///
/// `--version` and help are handled before requiring `HOME` or starting
/// Docker. Commands that change containers acquire the shared mutation lock.
/// Read-only commands (`status`, `shell`, `logs`, `config`) proceed without
/// it. Starting a new IDE or Rust container for the first time runs the
/// interactive setup if no workspace has been saved yet.
///
/// # Errors
///
/// Returns an error for invalid arguments, missing `HOME`, unreadable or
/// invalid configuration, Docker failures, or unsafe uninstall requests.
fn run(console: &mut Console) -> Result<()> {
    let mut args = env::args_os();
    let program = args.next().context("missing executable name")?;
    let program = program.to_string_lossy();
    let (profile, action) = args::parse(&program, args.collect())?;
    if let Action::Completion(shell) = action {
        console.print(completion::script(shell))?;
        return Ok(());
    }
    if action == Action::Version {
        console.println(format_args!("busygo {}", env!("CARGO_PKG_VERSION")))?;
        return Ok(());
    }
    if action == Action::Help {
        console.print(include_str!("help.txt"))?;
        return Ok(());
    }
    if let Action::List(options) = action {
        return workspace::list(options, console);
    }
    if let Action::Attach(options) = action {
        return workspace::attach(options);
    }
    let home = env::var_os("HOME").context("HOME is unset")?;
    let home = Path::new(&home);
    ensure!(home.is_absolute(), "HOME must be an absolute path.");
    if let Action::Uninstall { all, purge } = action {
        let _guard = lock(home)?;
        return uninstall::uninstall(profile, all, purge, console);
    }
    if let Action::Doctor { json, all } = &action {
        return doctor::run(home, profile, *json, *all, console);
    }
    let guard = action.mutates().then(|| lock(home)).transpose()?;
    if let Action::Git(command) = action {
        return git::run(home, command, console);
    }
    let config = Config::load(home)?;
    match action {
        Action::Config => return config.show(console),
        Action::Init => return config.init(console),
        Action::Edit => return config.edit(),
        _ => {}
    }
    let mut settings = Settings::load(&config, profile)?;
    if let Action::Status { json, all } = &action {
        return status::run(profile, *json, *all, console);
    }
    let name = profile.name();
    let filter = format!("name=^/{name}$");
    let id = query(&["container", "ls", "-aq", "--filter", &filter])
        .context("cannot query Docker; check that Docker is installed and running")?;
    if id.is_empty()
        && profile != args::Profile::Note
        && matches!(
            action,
            Action::Start | Action::Connect | Action::Update | Action::Switch(_)
        )
        && config.needs_setup()
    {
        config.setup(profile, console)?;
        settings = Settings::load(&Config::load(home)?, profile)?;
    }
    match action {
        Action::Start | Action::Connect => {
            if id.is_empty() {
                let image = profile.image();
                let mut create = settings.create_command(&image, console)?;
                if !docker(&["image", "inspect", &image])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()?
                    .success()
                {
                    docker::run(&mut docker(&["pull", &image]))?;
                }
                create_and_start(&mut create, console)?;
                console.println(format_args!("Started {name} with {image}."))?;
            } else {
                docker::run(&mut docker(&["start", &id]))?;
            }
            if action == Action::Connect {
                drop(guard);
                return shell(profile, vec![]);
            }
        }
        Action::Update | Action::Switch(_) | Action::Recreate => {
            replace::replace(&settings, &action, &id, &program, console)?;
        }
        other => {
            ensure!(
                !id.is_empty(),
                "no {name} container found; run {program} start first."
            );
            match other {
                Action::Shell(args) => return shell(profile, args),
                Action::Logs(args) => docker::run(docker(&["logs"]).args(args).arg(id))?,
                Action::Stop => docker::run(&mut docker(&["stop", &id]))?,
                Action::Restart => docker::run(&mut docker(&["restart", &id]))?,
                _ => unreachable!("command already handled"),
            }
        }
    }
    Ok(())
}

/// Runs the CLI and converts its result into a process exit code.
///
/// Commands that already printed their diagnostic return [`exit::Exit`] and
/// keep their explicit process status without another message. Other errors
/// are printed once with the `Error:` prefix and return `1`.
fn main() -> ExitCode {
    let mut console = Console::stdio();
    match run(&mut console) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if let Some(status) = error.downcast_ref::<exit::Exit>() {
                return status.0;
            }
            let _ = console.error(format_args!("{error:#}"));
            ExitCode::FAILURE
        }
    }
}
