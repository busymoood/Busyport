//! Helpers for invoking the Docker CLI.
//!
//! BusyGo deliberately speaks to Docker through the active `docker` executable
//! rather than implementing an HTTP client. This keeps Docker contexts, SSH
//! transports, credential helpers and CLI warnings/errors consistent with the
//! user's normal Docker installation. The helpers here standardize process
//! status handling and capture stdout only when a command returns an ID or a
//! status query.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitCode, ExitStatus, Stdio};

use anyhow::{Context, Result};

use crate::args::Profile;

/// Creates a `docker` command with the provided arguments.
///
/// The returned [`Command`] inherits stdin, stdout and stderr unless the caller
/// changes them. Paths and other values are passed as separate arguments, not
/// through a shell, so spaces and special characters are preserved literally.
pub(crate) fn docker(args: &[&str]) -> Command {
    let mut cmd = Command::new("docker");
    cmd.args(args);
    cmd
}

/// Marks a Docker failure whose diagnostic has already been printed.
///
/// Docker inherits stderr for most commands, so it normally writes its own
/// error before exiting non-zero. [`Reported`] carries the process exit code
/// through `anyhow` without printing a second, redundant error message.
#[derive(Debug)]
pub(crate) struct Reported(
    /// Process exit code to return after Docker has printed its diagnostic.
    pub(crate) ExitCode,
);

impl std::fmt::Display for Reported {
    /// Returns a short description for the already-displayed Docker error.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("docker command failed")
    }
}

/// Converts a failure from a helper that already inherited stderr to exit code 1.
///
/// Container creation and initial startup are treated as a single high-level
/// BusyGo operation: if Docker fails there, the CLI reports status `1` rather
/// than a Docker-specific code such as `125`. Non-Docker errors pass through
/// unchanged so their original message and lazy status remain intact.
pub(crate) fn normalize_failure(error: anyhow::Error) -> anyhow::Error {
    if error.is::<Reported>() {
        anyhow::Error::msg(Reported(ExitCode::FAILURE))
    } else {
        error
    }
}

/// Checks a Docker process status and converts failure into [`Reported`].
///
/// A terminated process gets the conventional `128 + signal` status. Codes
/// that do not fit in a byte fall back to `1` rather than wrapping silently.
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

/// Runs a prepared Docker command, passing its streams through to the caller.
///
/// # Errors
///
/// Returns an error if `docker` cannot be spawned or exits unsuccessfully.
/// Docker's own stderr output remains visible to the user.
pub(crate) fn run(cmd: &mut Command) -> Result<()> {
    check(cmd.status().context("running docker")?)
}

/// Runs a Docker command and discards its stdout.
///
/// Used for cleanup and side-effect commands such as `start` or `rm`, where
/// the returned text is not needed. Stderr remains inherited so failures stay
/// explainable.
///
/// # Errors
///
/// Returns an error if `docker` cannot be spawned or exits unsuccessfully.
pub(crate) fn quiet(args: &[&str]) -> Result<()> {
    run(docker(args).stdout(Stdio::null()))
}

/// Runs a Docker command and returns its stdout with trailing newlines removed.
///
/// Stderr is inherited, so Docker diagnostics remain visible. The command is
/// expected to return UTF-8 text; container IDs and inspect fields are plain
/// ASCII in normal Docker usage.
///
/// # Errors
///
/// Returns an error if the command cannot start, exits unsuccessfully, or
/// writes non-UTF-8 data to stdout.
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

/// Runs a simple Docker query and returns its trimmed stdout.
///
/// The arguments should include the subcommand, for example `container ls`.
///
/// # Errors
///
/// Returns an error if Docker cannot run, fails, or returns non-UTF-8 output.
pub(crate) fn query(args: &[&str]) -> Result<String> {
    capture(&mut docker(args))
}

/// Ask Docker to remove anonymous state only for the expected Busyport layout.
/// Keep all volumes on legacy, customized or uninspectable containers.
pub(crate) fn remove_container(id: &str, force: bool) -> Result<()> {
    let format = concat!(
        "{{println .Config.Image}}{{range .Mounts}}{{if eq .Type \"volume\"}}",
        "{{println .Name .Destination}}{{end}}{{end}}"
    );
    let layout = query(&["container", "inspect", "--format", format, id]);
    let mut cmd = docker(&["rm"]);
    if force {
        cmd.arg("-f");
    }
    if layout.as_deref().is_ok_and(has_managed_volumes) {
        cmd.arg("-v");
    }
    run(cmd.arg(id).stdout(Stdio::null()))
}

/// `docker rm -v` preserves named volumes but removes every anonymous volume.
fn has_managed_volumes(layout: &str) -> bool {
    let mut lines = layout.lines();
    if !lines
        .next()
        .is_some_and(|image| image.starts_with(&format!("{}:", crate::profile::REPO)))
    {
        return false;
    }
    let mut state = false;
    for line in lines {
        let Some((name, path)) = line.split_once(' ') else {
            return false;
        };
        if path == "/home/dev/.local/state/opencode" {
            state = true;
        } else if ![Profile::Ide, Profile::Rust]
            .iter()
            .any(|p| p.volumes().contains(&(name, path)))
        {
            return false;
        }
    }
    state
}

/// Creates a container and starts it, removing it if the initial start fails.
///
/// `cmd` is the prepared `docker create ...` command (built by
/// [`crate::profile::Settings::create_command`]). Its stdout yields the new
/// container ID. Starting that ID is a separate Docker call; if it fails, the
/// partially-created container is force-removed, and cleanup errors are only
/// reported as a warning because the original startup error is more useful.
///
/// # Errors
///
/// Returns an error if creation fails, startup fails, or `docker` cannot be
/// launched. A Docker failure is normalized to exit status `1` so the CLI
/// reports one consistent failure code for creating the environment.
pub(crate) fn create_and_start(cmd: &mut Command) -> Result<()> {
    let id = capture(cmd).map_err(normalize_failure)?;
    if let Err(err) = quiet(&["start", &id]) {
        if remove_container(&id, true).is_err() {
            eprintln!("Could not remove container {id}.");
        }
        return Err(normalize_failure(err));
    }
    Ok(())
}

/// Replaces the current process with an interactive Docker exec session.
///
/// `args` is the optional user command. If empty, `zsh` runs in the profile's
/// working directory. A pseudo-TTY (`-t`) is requested only when both stdin
/// and stdout are terminals; redirected pipelines therefore remain usable.
///
/// On success this function never returns to BusyGo: `exec` replaces the
/// process so the container sees the terminal signals directly.
///
/// # Errors
///
/// Returns an error only if replacing the process with `docker exec` fails.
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
