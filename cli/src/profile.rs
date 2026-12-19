use std::env;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::args::Profile;
use crate::config::Config;

pub(crate) const REPO: &str = "ghcr.io/busymoood/docker-ide";

impl Profile {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Ide => "devbox",
            Self::Rust => "devbox-rust",
            Self::Note => "devbox-note",
        }
    }

    pub(crate) fn image(self) -> String {
        let tag = match self {
            Self::Ide => "latest",
            Self::Rust => "rust",
            Self::Note => "notes",
        };
        format!("{REPO}:{tag}")
    }

    pub(crate) fn workdir(self) -> &'static str {
        if self == Self::Note {
            "/notes"
        } else {
            "/workspace"
        }
    }

    pub(crate) fn volumes(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Ide => &[
                ("devbox-local", "/home/dev/.local"),
                ("devbox-docker", "/home/dev/.docker"),
            ],
            Self::Rust => &[
                ("devbox-rust-local", "/home/dev/.local"),
                ("devbox-rust-docker", "/home/dev/.docker"),
                ("devbox-rust-toolchains", "/home/dev/.rustup"),
                ("devbox-rust-registry", "/home/dev/.cargo/registry"),
                ("devbox-rust-git", "/home/dev/.cargo/git"),
            ],
            Self::Note => &[("devbox-note-local", "/home/dev/.local")],
        }
    }
}

pub(crate) struct Settings {
    pub(crate) profile: Profile,
    file: PathBuf,
    workspace: PathBuf,
    share: PathBuf,
    env_file: PathBuf,
    optional_env: bool,
}

impl Settings {
    pub(crate) fn load(config: &Config<'_>, profile: Profile) -> Result<Self> {
        let standard = || config.workspace();
        let workspace = match profile {
            Profile::Ide => standard(),
            Profile::Rust => {
                let path = config.get("DEVBOX_RUST_WORKSPACE").unwrap_or_else(standard);
                ensure!(
                    path.is_absolute(),
                    "DEVBOX_RUST_WORKSPACE must be an absolute path."
                );
                path
            }
            Profile::Note => config.get("DEVBOX_NOTES_WORKSPACE").unwrap_or_default(),
        };
        Ok(Self {
            profile,
            file: config.file.clone(),
            workspace,
            share: config.share(),
            env_file: config.env_file(),
            optional_env: cfg!(target_os = "macos") && config.get("DEVBOX_ENV_FILE").is_none(),
        })
    }

    fn notes_path(&self) -> Result<PathBuf> {
        let prompt = self.workspace.as_os_str().is_empty();
        let path = if prompt {
            ensure!(
                io::stdin().is_terminal(),
                "set DEVBOX_NOTES_WORKSPACE to your notes directory."
            );
            eprint!("Absolute path to your notes repository: ");
            let mut line = String::new();
            io::stdin().read_line(&mut line)?;
            PathBuf::from(line.trim_matches([' ', '\t', '\n']))
        } else {
            self.workspace.clone()
        };
        ensure!(
            path.is_absolute() && path.is_dir() && !path.as_os_str().as_bytes().contains(&b'\n'),
            "expected an existing absolute notes directory: {}",
            path.display()
        );
        if prompt {
            let mut file = OpenOptions::new()
                .append(true)
                .create(true)
                .mode(0o600)
                .open(&self.file)?;
            writeln!(file, "\nDEVBOX_NOTES_WORKSPACE={}", path.display())?;
        }
        Ok(path)
    }

    // Validate all host inputs before the caller stops an existing container.
    pub(crate) fn create_command(&self, image: &str) -> Result<Command> {
        let mut cmd = Command::new("docker");
        cmd.args([
            "create",
            "--name",
            self.profile.name(),
            "--restart",
            "unless-stopped",
            "--pull",
            "never",
        ]);
        for (name, target) in self.profile.volumes() {
            cmd.arg("-v").arg(format!("{name}:{target}"));
        }
        if self.profile == Profile::Note {
            mount(&mut cmd, &self.notes_path()?, "/notes");
        } else {
            cmd.args(["-v", "/var/run/docker.sock:/var/run/docker.sock"]);
            for (path, target) in [
                (&self.workspace, ":/workspace"),
                (&self.share, ":/host-home"),
            ] {
                let mut value = path.as_os_str().to_owned();
                value.push(target);
                cmd.arg("-v").arg(value);
            }
            if self.env_file.is_file() && File::open(&self.env_file).is_ok() {
                cmd.arg("--env-file").arg(&self.env_file);
            } else if !self.optional_env || self.env_file.symlink_metadata().is_ok() {
                bail!(
                    "environment file not found or unreadable: {}",
                    self.env_file.display()
                );
            }
            if cfg!(target_os = "macos") {
                fs::create_dir_all(&self.workspace)?;
                fs::create_dir_all(&self.share)?;
            }
        }
        ssh(&mut cmd);
        cmd.args([image, "sleep", "infinity"]);
        Ok(cmd)
    }
}

fn mount(cmd: &mut Command, source: &Path, target: &str) {
    let mut value = OsString::from("type=bind,source=");
    value.push(source);
    value.push(",target=");
    value.push(target);
    cmd.arg("--mount").arg(value);
}

fn ssh(cmd: &mut Command) {
    if cfg!(target_os = "macos") {
        match env::var("DEVBOX_SSH_AGENT").as_deref() {
            Ok("1") => {
                let socket = "/run/host-services/ssh-auth.sock";
                mount(cmd, Path::new(socket), socket);
                cmd.arg("-e").arg(format!("SSH_AUTH_SOCK={socket}"));
            }
            Ok("relay") => {
                cmd.args([
                    "-e",
                    "DEVBOX_SSH_RELAY=1",
                    "-e",
                    "SSH_AUTH_SOCK=/tmp/ssh-agent.sock",
                ]);
            }
            _ => {}
        }
    } else if let Some(socket) = env::var_os("SSH_AUTH_SOCK").filter(|s| !s.is_empty()) {
        let path = Path::new(&socket);
        if path.metadata().is_ok_and(|m| m.file_type().is_socket()) {
            mount(cmd, path, "/ssh-agent");
            cmd.args(["-e", "SSH_AUTH_SOCK=/ssh-agent"]);
        } else {
            eprintln!(
                "Skipping SSH agent forwarding: socket not found ({}).",
                path.display()
            );
        }
    }
}
