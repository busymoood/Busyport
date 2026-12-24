//! Configuration loading, defaults and first-run setup for BusyGo.
//!
//! BusyGo keeps persistent settings in `~/.config/devbox/config`, a plain
//! `KEY=value` file (one literal absolute Unix path per line, no shell
//! expansion). Values exported in the environment take precedence over the
//! file. When a key is missing, platform-aware defaults fill the gap. The
//! configuration file may contain paths only; secret values live in the
//! separate environment file returned by [`Config::env_file`].

use std::collections::HashMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::args::Profile;
use crate::console::Console;
use anyhow::{Context, Result, ensure};

/// Configuration key for the standard IDE projects directory.
const WORKSPACE: &str = "DEVBOX_WORKSPACE";
/// Configuration key for the host directory mounted read-write at `/host-home`.
const SHARE: &str = "DEVBOX_HOST_HOME";
/// Configuration key for the optional Docker `--env-file` used by IDE profiles.
const ENV_FILE: &str = "DEVBOX_ENV_FILE";

/// Loaded BusyGo settings with environment overrides and path defaults.
///
/// The struct borrows `home` from the caller and keeps the parsed configuration
/// values in memory. Methods that change files require the mutation lock to be
/// held by the caller (for example `main::run` obtains it before invoking
/// [`Config::init`] or [`Config::setup`]).
pub(crate) struct Config<'a> {
    /// User's home directory, used for defaults and the relative `~` expansion.
    pub(crate) home: &'a Path,
    /// Absolute path of the `KEY=value` configuration file.
    pub(crate) file: PathBuf,
    /// First nonempty value for each key found in the configuration file.
    values: HashMap<OsString, PathBuf>,
}

/// Validate the literal paths used in IDE and Rust settings and Docker `-v` arguments.
pub(crate) fn validate_path(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute(),
        "expected an absolute path: {}",
        path.display()
    );
    ensure!(
        !path
            .as_os_str()
            .as_bytes()
            .iter()
            .any(|b| matches!(b, b':' | b'\n' | b'\r')),
        "expected a path without colons or line breaks."
    );
    Ok(())
}

impl<'a> Config<'a> {
    /// Reads the configuration file from `home/.config/devbox/config`.
    ///
    /// Missing files are valid and produce an empty configuration. Blank lines,
    /// comments without `=`, and keys with an empty value are ignored. For
    /// duplicate keys, only the first value is retained. The file is read as
    /// bytes so existing Unix paths with non-UTF-8 names remain usable.
    ///
    /// # Errors
    ///
    /// Returns an error if the path exists but is not a file, or if reading it
    /// fails.
    pub(crate) fn load(home: &'a Path) -> Result<Self> {
        let file = home.join(".config/devbox/config");
        let mut values = HashMap::new();
        if file
            .try_exists()
            .with_context(|| format!("checking {}", file.display()))?
        {
            ensure!(file.is_file(), "expected a file: {}", file.display());
            let bytes = fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
            for line in bytes.split(|&b| b == b'\n') {
                if let Some(i) = line.iter().position(|&b| b == b'=')
                    && i + 1 < line.len()
                {
                    values
                        .entry(OsString::from_vec(line[..i].to_vec()))
                        .or_insert_with(|| PathBuf::from(OsStr::from_bytes(&line[i + 1..])));
                }
            }
        }
        Ok(Self { home, file, values })
    }

    /// Returns the effective value for `key`, if any.
    ///
    /// A nonempty environment variable wins over the configuration file. An
    /// empty environment variable is treated as unset so scripts can clear a
    /// value without editing the file.
    pub(crate) fn get(&self, key: &str) -> Option<PathBuf> {
        env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| self.values.get(OsStr::new(key)).cloned())
    }

    /// Returns whether first-run setup has not saved a workspace yet.
    ///
    /// A workspace supplied only through the environment is intentionally not
    /// considered saved; it remains temporary until `config init` or setup
    /// writes the configuration file.
    pub(crate) fn needs_setup(&self) -> bool {
        !self.values.contains_key(OsStr::new(WORKSPACE))
    }

    /// Returns the effective projects directory.
    ///
    /// The default is `~/devbox/workspaces`. Existing Linux configurations
    /// that already have a workspace keep this same default for missing keys.
    pub(crate) fn workspace(&self) -> PathBuf {
        self.get(WORKSPACE)
            .unwrap_or_else(|| self.home.join("devbox/workspaces"))
    }

    /// Returns the effective host directory mounted at `/host-home`.
    ///
    /// New installations use `~/devbox/host-share`. On Linux, an existing
    /// configuration without `DEVBOX_HOST_HOME` keeps the v1 fallback
    /// `/home/ubuntu` so upgrades do not silently change its mount.
    pub(crate) fn share(&self) -> PathBuf {
        self.get(SHARE).unwrap_or_else(|| {
            if cfg!(target_os = "linux") && !self.needs_setup() {
                "/home/ubuntu".into()
            } else {
                self.home.join("devbox/host-share")
            }
        })
    }

    /// Returns the effective environment file passed to Docker as `--env-file`.
    ///
    /// New installations use `~/.config/devbox/.ai.env`. On Linux, an existing
    /// configuration without `DEVBOX_ENV_FILE` keeps the v1 compatibility
    /// fallback `~/Projects/.ai.env`. The file itself is never printed by
    /// `config`; only its path is shown.
    pub(crate) fn env_file(&self) -> PathBuf {
        self.get(ENV_FILE).unwrap_or_else(|| {
            self.home
                .join(if cfg!(target_os = "linux") && !self.needs_setup() {
                    "Projects/.ai.env"
                } else {
                    ".config/devbox/.ai.env"
                })
        })
    }

    /// Prints the configuration file location and effective paths.
    ///
    /// Environment overrides are reflected in the shown values. Optional Rust
    /// and Notes workspaces are printed only when configured. Secret file
    /// contents are never read or displayed.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to stdout fails.
    pub(crate) fn show(&self, console: &mut Console) -> Result<()> {
        console.println(format_args!("Configuration: {}", self.file.display()))?;
        for (key, path) in [
            (WORKSPACE, self.workspace()),
            (SHARE, self.share()),
            (ENV_FILE, self.env_file()),
        ] {
            console.println(format_args!("{key}={}", path.display()))?;
        }
        for key in ["DEVBOX_RUST_WORKSPACE", "DEVBOX_NOTES_WORKSPACE"] {
            if let Some(path) = self.get(key) {
                console.println(format_args!("{key}={}", path.display()))?;
            }
        }
        Ok(())
    }

    /// Implements `busygo config init`.
    ///
    /// If the file has no workspace yet, this prompts when a terminal is
    /// attached and `DEVBOX_WORKSPACE` is not exported, prepares directories
    /// and the environment file, and saves the missing keys. If a workspace
    /// already exists, the file is left untouched.
    /// The caller must hold the shared mutation lock.
    ///
    /// # Errors
    ///
    /// Returns an error if prompting is cancelled, path validation fails, a
    /// directory or file cannot be created, or the configuration cannot be
    /// saved.
    pub(crate) fn init(&self, console: &mut Console) -> Result<()> {
        if self.needs_setup() {
            let workspace =
                self.prepare(self.workspace(), self.get(WORKSPACE).is_none(), console)?;
            self.save_workspace(workspace)?;
            console.println(format_args!(
                "Configuration saved to {}.",
                self.file.display()
            ))?;
        } else {
            console.println(format_args!(
                "Keeping existing configuration: {}",
                self.file.display()
            ))?;
        }
        Ok(())
    }

    /// Implements `busygo config edit`.
    ///
    /// Opens the configuration file using the first nonempty value among
    /// `VISUAL` and `EDITOR`, falling back to `vi`. If the chosen value names
    /// an existing file it is executed directly; otherwise it is split on
    /// whitespace into a program and arguments so values such as `code --wait`
    /// work. Editing this file never exposes the separate `.ai.env` secrets.
    ///
    /// # Errors
    ///
    /// Returns an error if no configuration file exists yet, the editor name
    /// is invalid, the editor cannot be launched, or it exits unsuccessfully.
    pub(crate) fn edit(&self) -> Result<()> {
        ensure!(self.file.is_file(), "run busygo config init first.");
        let editor = ["VISUAL", "EDITOR"]
            .into_iter()
            .filter_map(env::var_os)
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| "vi".into());
        let mut cmd = if Path::new(&editor).is_file() {
            Command::new(editor)
        } else {
            let mut words = editor
                .to_str()
                .context("invalid editor name")?
                .split_whitespace();
            let mut cmd = Command::new(words.next().context("empty editor name")?);
            cmd.args(words);
            cmd
        };
        let status = cmd
            .arg(&self.file)
            .status()
            .context("launching editor; set VISUAL or EDITOR")?;
        ensure!(status.success(), "editor exited with {status}");
        Ok(())
    }

    /// Runs first-launch preparation before a container is created.
    ///
    /// If a workspace is already configured (the Rust profile first checks
    /// `DEVBOX_RUST_WORKSPACE`, then the shared workspace), only host folders
    /// and the environment file are prepared; the saved file is not rewritten.
    /// Otherwise BusyGo prompts for a projects directory when stdin is a
    /// terminal and stores the resulting paths in the configuration file.
    /// Launching with only an environment variable leaves it temporary because
    /// this method returns before saving in that case.
    ///
    /// The caller must hold the shared mutation lock.
    ///
    /// # Errors
    ///
    /// Returns an error if prompting is cancelled or preparation/saving fails.
    pub(crate) fn setup(&self, profile: Profile, console: &mut Console) -> Result<()> {
        let configured = if profile == Profile::Rust {
            self.get("DEVBOX_RUST_WORKSPACE")
        } else {
            None
        }
        .or_else(|| self.get(WORKSPACE));
        if let Some(path) = configured {
            self.prepare(path, false, console)?;
            return Ok(());
        }
        let workspace = self.prepare(self.workspace(), true, console)?;
        self.save_workspace(workspace)
    }

    /// Prompts if requested, validates paths and creates host prerequisites.
    ///
    /// The workspace prompt is shown only with `prompt == true` and a terminal
    /// on stdin. An empty answer accepts the default. A leading `~` expands
    /// against `home`; other relative input is resolved from the current
    /// directory, while absolute paths are kept as-is. Colons and line breaks
    /// are rejected because these paths are passed through Docker's
    /// `KEY=value`-compatible mount arguments and the config file.
    ///
    /// The environment file is created empty with mode `0600` only when it is
    /// not configured and does not already exist. Existing files are never
    /// truncated. Workspace and share directories are created recursively with
    /// mode `0700` if missing.
    ///
    /// # Errors
    ///
    /// Returns an error for cancelled input, relative/invalid paths, unreadable
    /// environment files, or filesystem creation failures.
    fn prepare(
        &self,
        mut workspace: PathBuf,
        prompt: bool,
        console: &mut Console,
    ) -> Result<PathBuf> {
        if prompt && io::stdin().is_terminal() {
            console.eprint("Projects directory [~/devbox/workspaces]: ")?;
            console.flush()?;
            let mut answer = String::new();
            ensure!(io::stdin().read_line(&mut answer)? != 0, "setup cancelled.");
            let answer = answer.trim_end_matches(['\n', '\r']);
            if !answer.is_empty() {
                let path = Path::new(answer);
                workspace = if let Ok(relative) = path.strip_prefix("~") {
                    self.home.join(relative)
                } else {
                    env::current_dir()?.join(path)
                };
            }
        }
        let share = self.share();
        let env_file = self.env_file();
        for path in [&workspace, &share, &env_file] {
            validate_path(path)?;
        }
        if self.get(ENV_FILE).is_none() {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&env_file)
            {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => {
                    return Err(e).with_context(|| format!("creating {}", env_file.display()));
                }
            }
        }
        ensure!(
            env_file.is_file() && File::open(&env_file).is_ok(),
            "environment file not found or unreadable: {}",
            env_file.display()
        );
        for dir in [&workspace, &share] {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .with_context(|| format!("creating {}", dir.display()))?;
        }
        Ok(workspace)
    }

    /// Appends missing persistent keys to the configuration file.
    ///
    /// Existing keys are never replaced. A blank line separates new entries
    /// from existing content. The file is created with mode `0600` if needed.
    /// The caller must hold the shared mutation lock.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened or written.
    fn save_workspace(&self, workspace: PathBuf) -> Result<()> {
        let mut data = Vec::new();
        if self
            .file
            .try_exists()
            .with_context(|| format!("checking {}", self.file.display()))?
        {
            data.push(b'\n');
        }
        for (key, value) in [
            (WORKSPACE, workspace),
            (SHARE, self.share()),
            (ENV_FILE, self.env_file()),
        ] {
            if !self.values.contains_key(OsStr::new(key)) {
                write!(data, "{key}=")?;
                data.extend_from_slice(value.as_os_str().as_bytes());
                data.push(b'\n');
            }
        }
        OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(&self.file)
            .with_context(|| format!("opening {}", self.file.display()))?
            .write_all(&data)
            .with_context(|| format!("saving {}", self.file.display()))
    }
}
