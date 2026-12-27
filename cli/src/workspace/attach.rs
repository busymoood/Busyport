use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Result, bail, ensure};

use super::discovery::{Workspace, discover};
use super::resolve::resolve;
use crate::docker::{docker, interactive_exec};

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Attach {
    target: String,
    user: Option<OsString>,
    shell: Option<OsString>,
    workdir: Option<OsString>,
}

impl Attach {
    pub(crate) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Self> {
        let usage = "usage: busygo attach TARGET [-u USER] [-s SHELL] [-w /PATH]";
        let target = args
            .next()
            .and_then(|s| s.into_string().ok())
            .unwrap_or_default();
        ensure!(!target.is_empty() && !target.starts_with('-'), "{usage}");
        let mut options = Self {
            target,
            user: None,
            shell: None,
            workdir: None,
        };
        while let Some(arg) = args.next() {
            let slot = match arg.to_str() {
                Some("--user" | "-u") => &mut options.user,
                Some("--shell" | "-s") => &mut options.shell,
                Some("--workdir" | "-w") => &mut options.workdir,
                _ => bail!("{usage}"),
            };
            let value = args.next().unwrap_or_default();
            ensure!(
                slot.is_none() && !value.is_empty() && !value.as_encoded_bytes().starts_with(b"-"),
                "{usage}"
            );
            *slot = Some(value);
        }
        if let Some(dir) = &options.workdir {
            ensure!(
                Path::new(dir).is_absolute(),
                "--workdir must be an absolute container path"
            );
        }
        Ok(options)
    }

    fn configure(&self, cmd: &mut Command, row: &Workspace) {
        if let Some(user) = &self.user {
            cmd.arg("-u").arg(user);
        }
        if let Some(dir) = self
            .workdir
            .as_deref()
            .map(Path::new)
            .or(row.workspace.as_deref())
        {
            cmd.arg("-w").arg(dir);
        }
        cmd.arg(&row.id);
    }

    // Probe without consuming piped input. Never retry a user's actual shell
    // based on its exit code: it may have already run commands.
    fn command(&self, row: &Workspace) -> Result<Command> {
        let mut cmd = interactive_exec();
        self.configure(&mut cmd, row);
        if let Some(shell) = &self.shell {
            cmd.arg(shell);
            return Ok(cmd);
        }
        for shell in ["zsh", "bash", "sh"] {
            let mut probe = docker(&["exec"]);
            self.configure(&mut probe, row);
            let status = probe
                .args([shell, "-c", ":"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()?;
            if status.success() {
                cmd.arg(shell);
                return Ok(cmd);
            }
        }
        bail!(
            "cannot run zsh, bash or sh in {}; verify the user and working directory or specify --shell",
            row.container_name
        )
    }
}

pub(crate) fn attach(options: Attach) -> Result<()> {
    let rows = discover()?;
    let row = resolve(&rows, &options.target)?;
    Err(options.command(row)?.exec().into())
}
