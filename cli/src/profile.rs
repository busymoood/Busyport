//! Profile definitions and Docker container settings.
//!
//! This module maps an [`Profile`] to its container name, image, working
//! directory, named volumes, bind mounts, environment file and SSH forwarding
//! flags. It builds `docker create` commands without executing them so the
//! caller can validate every host input before stopping or replacing a
//! running container.

use std::env;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::args::Profile;
use crate::config::{Config, validate_path};
use crate::console::Console;

/// Registry image shared by all three profiles.
pub(crate) const REPO: &str = "ghcr.io/busymoood/docker-ide";

impl Profile {
    /// Returns the Docker container name used for this profile.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Ide => "devbox",
            Self::Rust => "devbox-rust",
            Self::Note => "devbox-note",
        }
    }

    /// Returns the short profile identifier used by JSON and section headings.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Ide => "ide",
            Self::Rust => "rust",
            Self::Note => "note",
        }
    }

    /// Returns the default image reference for this profile.
    ///
    /// The IDE uses the moving `:latest` tag, Rust uses `:rust`, and Notes uses
    /// `:notes`. The IDE and Notes support `switch` to select another tag.
    pub(crate) fn image(self) -> String {
        let tag = match self {
            Self::Ide => "latest",
            Self::Rust => "rust",
            Self::Note => "notes",
        };
        format!("{REPO}:{tag}")
    }

    /// Returns the default working directory inside the container.
    ///
    /// Notes opens in `/notes`; both IDE profiles open in `/workspace`.
    pub(crate) fn workdir(self) -> &'static str {
        if self == Self::Note {
            "/notes"
        } else {
            "/workspace"
        }
    }

    /// Returns the profile's persistent named Docker volumes and mount targets.
    ///
    /// Each tuple is `(volume name, container path)`. This list is also used
    /// by uninstall to decide which volumes may be purged.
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

/// Resolved host paths and environment settings for one profile.
///
/// [`Settings::load`] combines values from [`Config`] with profile-specific
/// defaults. [`Settings::create_command`] turns those values into a Docker
/// command without executing it.
pub(crate) struct Settings {
    /// Profile these settings belong to.
    pub(crate) profile: Profile,
    /// Path to the configuration file when Notes needs to append a prompt answer.
    file: PathBuf,
    /// Host directory mounted at `/workspace` (or the notes directory at `/notes`).
    workspace: PathBuf,
    /// Host directory mounted at `/host-home` for IDE profiles.
    share: PathBuf,
    git_dir: PathBuf,
    /// Optional environment file passed with `--env-file` for IDE profiles.
    env_file: PathBuf,
    /// Whether a missing default env file is tolerated (macOS convenience).
    optional_env: bool,
}

impl Settings {
    /// Loads profile-specific values from a parsed configuration.
    ///
    /// The IDE uses the standard workspace. Rust uses `DEVBOX_RUST_WORKSPACE`
    /// when set (falling back to the standard workspace) and requires that
    /// value to be absolute. Notes uses `DEVBOX_NOTES_WORKSPACE` and leaves it
    /// empty when unset so creation can prompt. On macOS a missing env file is
    /// optional unless the user explicitly configured `DEVBOX_ENV_FILE`.
    ///
    /// # Errors
    ///
    /// Returns an error if the Rust workspace is not absolute.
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
            git_dir: config.home.join(crate::git::DIRECTORY),
            env_file: config.env_file(),
            optional_env: cfg!(target_os = "macos") && config.get("DEVBOX_ENV_FILE").is_none(),
        })
    }

    /// Resolves the Notes directory, prompting and saving it on first use.
    ///
    /// If no `DEVBOX_NOTES_WORKSPACE` is configured, stdin must be a terminal.
    /// The answer is trimmed and must name an existing absolute directory
    /// without line breaks. The chosen path is appended to the configuration
    /// file with mode `0600` so subsequent starts do not prompt again.
    ///
    /// # Errors
    ///
    /// Returns an error when no workspace is configured and stdin is not a
    /// terminal, when the path is not an existing absolute directory, or when
    /// saving the answer fails.
    fn notes_path(&self, console: &mut Console) -> Result<PathBuf> {
        let prompt = self.workspace.as_os_str().is_empty();
        let path = if prompt {
            ensure!(
                io::stdin().is_terminal(),
                "set DEVBOX_NOTES_WORKSPACE to your notes directory."
            );
            console.eprint("Absolute path to your notes repository: ")?;
            console.flush()?;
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

    /// Builds the `docker create` command for this profile without running it.
    ///
    /// Common options set the container name, `--restart unless-stopped` and
    /// `--pull never` so creation never silently pulls a different image. The
    /// profile's named volumes and bind mounts are added next:
    ///
    /// - Notes mounts only its directory at `/notes`.
    /// - IDE and Rust mount `/var/run/docker.sock`, the workspace and the host
    ///   share, pass the env file when present, and add SSH forwarding options.
    ///
    /// On macOS the workspace and share directories are created if missing.
    /// The command ends with the image, `sleep infinity` and never runs Docker
    /// itself; validating all inputs first lets [`crate::replace`] avoid
    /// stopping an existing container when a path or env file is invalid.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid Notes directory, a required unreadable
    /// environment file, or failure to create macOS directories.
    pub(crate) fn create_command(&self, image: &str, console: &mut Console) -> Result<Command> {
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
            mount(&mut cmd, &self.notes_path(console)?, "/notes");
        } else {
            for path in [&self.workspace, &self.share, &self.env_file] {
                validate_path(path)?;
            }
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
            if self.git_dir.is_dir() {
                mount(
                    &mut cmd,
                    &self.git_dir,
                    "/home/dev/.config/busyport,readonly",
                );
            }
            if cfg!(target_os = "macos") {
                fs::create_dir_all(&self.workspace)?;
                fs::create_dir_all(&self.share)?;
            }
        }
        ssh(&mut cmd, console)?;
        cmd.args([image, "sleep", "infinity"]);
        Ok(cmd)
    }
}

/// Appends a Docker bind mount using `--mount` to preserve arbitrary paths.
///
/// The target is a fixed ASCII container path. Using one `OsString` argument
/// retains spaces or other literal characters in the host path without shell
/// quoting.
fn mount(cmd: &mut Command, source: &Path, target: &str) {
    let mut value = OsString::from("type=bind,");
    let bytes = source.as_os_str().as_bytes();
    // Docker parses --mount as CSV. Quote the entire source field, including its key.
    if bytes
        .iter()
        .any(|b| matches!(b, b',' | b'"' | b'\n' | b'\r'))
    {
        let mut field = b"\"source=".to_vec();
        for &byte in bytes {
            if byte == b'"' {
                field.push(b'"');
            }
            field.push(byte);
        }
        field.push(b'"');
        value.push(OsString::from_vec(field));
    } else {
        value.push("source=");
        value.push(source);
    }
    value.push(",target=");
    value.push(target);
    cmd.arg("--mount").arg(value);
}

/// Adds platform-appropriate SSH agent forwarding arguments to a create command.
///
/// On macOS, `DEVBOX_SSH_AGENT=1` mounts Docker Desktop's built-in socket and
/// sets `SSH_AUTH_SOCK` to that path; `DEVBOX_SSH_AGENT=relay` sets
/// the environment expected by the image's TCP relay helper. On other hosts,
/// an accessible Unix socket named by `SSH_AUTH_SOCK` is bind-mounted at
/// `/ssh-agent`; an unset or missing socket only prints a warning, because
/// SSH forwarding is optional for running the container.
fn ssh(cmd: &mut Command, console: &mut Console) -> Result<()> {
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
            console.warn(format_args!(
                "Skipping SSH agent forwarding: socket not found ({}).",
                path.display()
            ))?;
        }
    }
    Ok(())
}
