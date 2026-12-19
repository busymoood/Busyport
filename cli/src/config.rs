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
use anyhow::{Context, Result, ensure};

const WORKSPACE: &str = "DEVBOX_WORKSPACE";
const SHARE: &str = "DEVBOX_HOST_HOME";
const ENV_FILE: &str = "DEVBOX_ENV_FILE";

pub(crate) struct Config<'a> {
    home: &'a Path,
    pub(crate) file: PathBuf,
    values: HashMap<OsString, PathBuf>,
}

impl<'a> Config<'a> {
    pub(crate) fn load(home: &'a Path) -> Result<Self> {
        let file = home.join(".config/devbox/config");
        let mut values = HashMap::new();
        if file.try_exists()? {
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

    pub(crate) fn get(&self, key: &str) -> Option<PathBuf> {
        env::var_os(key)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| self.values.get(OsStr::new(key)).cloned())
    }

    pub(crate) fn needs_setup(&self) -> bool {
        !self.values.contains_key(OsStr::new(WORKSPACE))
    }

    pub(crate) fn workspace(&self) -> PathBuf {
        self.get(WORKSPACE)
            .unwrap_or_else(|| self.home.join("devbox/workspaces"))
    }

    pub(crate) fn share(&self) -> PathBuf {
        self.get(SHARE).unwrap_or_else(|| {
            if cfg!(target_os = "linux") && !self.needs_setup() {
                "/home/ubuntu".into()
            } else {
                self.home.join("devbox/host-share")
            }
        })
    }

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

    pub(crate) fn show(&self) -> Result<()> {
        let mut out = io::stdout().lock();
        writeln!(out, "Configuration: {}", self.file.display())?;
        for (key, path) in [
            (WORKSPACE, self.workspace()),
            (SHARE, self.share()),
            (ENV_FILE, self.env_file()),
        ] {
            writeln!(out, "{key}={}", path.display())?;
        }
        for key in ["DEVBOX_RUST_WORKSPACE", "DEVBOX_NOTES_WORKSPACE"] {
            if let Some(path) = self.get(key) {
                writeln!(out, "{key}={}", path.display())?;
            }
        }
        Ok(())
    }

    pub(crate) fn init(&self) -> Result<()> {
        if self.needs_setup() {
            let workspace = self.prepare(self.workspace(), self.get(WORKSPACE).is_none())?;
            self.save_workspace(workspace)?;
            println!("Configuration saved to {}.", self.file.display());
        } else {
            println!("Keeping existing configuration: {}", self.file.display());
        }
        Ok(())
    }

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

    // Called with the mutation lock held. Environment-only launches stay temporary.
    pub(crate) fn setup(&self, profile: Profile) -> Result<()> {
        let configured = if profile == Profile::Rust {
            self.get("DEVBOX_RUST_WORKSPACE")
        } else {
            None
        }
        .or_else(|| self.get(WORKSPACE));
        if let Some(path) = configured {
            self.prepare(path, false)?;
            return Ok(());
        }
        let workspace = self.prepare(self.workspace(), true)?;
        self.save_workspace(workspace)
    }

    fn prepare(&self, mut workspace: PathBuf, prompt: bool) -> Result<PathBuf> {
        if prompt && io::stdin().is_terminal() {
            eprint!("Projects directory [~/devbox/workspaces]: ");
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

    fn save_workspace(&self, workspace: PathBuf) -> Result<()> {
        let mut data = Vec::new();
        if self.file.try_exists()? {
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
            .open(&self.file)?
            .write_all(&data)
            .with_context(|| format!("saving {}", self.file.display()))
    }
}
