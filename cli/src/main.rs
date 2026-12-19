mod args;
mod config;
mod docker;
mod profile;
mod replace;
mod uninstall;

use std::env;
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::process::{ExitCode, Stdio};

use anyhow::{Context, Result, bail, ensure};
use args::Action;
use config::Config;
use docker::{create_and_start, docker, query, shell};
use profile::Settings;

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
    let program = program.to_string_lossy();
    let (profile, action) = args::parse(&program, args.collect())?;
    if action == Action::Version {
        println!("busygo {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if action == Action::Help {
        print!("{}", include_str!("help.txt"));
        return Ok(());
    }
    let home = env::var_os("HOME").context("HOME is unset")?;
    let home = Path::new(&home);
    if let Action::Uninstall { all, purge } = action {
        let _guard = lock(home)?;
        return uninstall::uninstall(profile, all, purge);
    }
    let guard = action.mutates().then(|| lock(home)).transpose()?;
    let config = Config::load(home)?;
    match action {
        Action::Config => return config.show(),
        Action::Init => return config.init(),
        Action::Edit => return config.edit(),
        _ => {}
    }
    let mut settings = Settings::load(&config, profile)?;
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
        config.setup(profile)?;
        settings = Settings::load(&Config::load(home)?, profile)?;
    }
    match action {
        Action::Status if id.is_empty() => println!("No {name} container found."),
        Action::Status => docker::run(&mut docker(&[
            "container",
            "ls",
            "-a",
            "--filter",
            &filter,
            "--format",
            r"table {{.Names}}\t{{.Image}}\t{{.Status}}",
        ]))?,
        Action::Start | Action::Connect => {
            if id.is_empty() {
                let image = profile.image();
                let mut create = settings.create_command(&image)?;
                if !docker(&["image", "inspect", &image])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()?
                    .success()
                {
                    docker::run(&mut docker(&["pull", &image]))?;
                }
                create_and_start(&mut create)?;
                println!("Started {name} with {image}.");
            } else {
                docker::run(&mut docker(&["start", &id]))?;
            }
            if action == Action::Connect {
                drop(guard);
                return shell(profile, vec![]);
            }
        }
        Action::Update | Action::Switch(_) | Action::Recreate => {
            replace::replace(&settings, &action, &id, &program)?;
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

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if let Some(status) = error.downcast_ref::<docker::Reported>() {
                return status.0;
            }
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
