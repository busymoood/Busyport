use crate::process::{Deadline, executable};
use anyhow::{Context, Result, bail};
use std::{
    collections::HashMap,
    env,
    ffi::{OsStr, OsString},
    fs, io,
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::Command,
};

type Environment = HashMap<OsString, OsString>;

fn config(home: &Path, env: &Environment) -> PathBuf {
    if let Some(dir) = env.get(OsStr::new("AICHAT_CONFIG_DIR")) {
        return home.join(dir);
    }
    let default = if cfg!(target_os = "macos") {
        "Library/Application Support"
    } else {
        ".config"
    };
    home.join(
        env.get(OsStr::new("XDG_CONFIG_HOME"))
            .map_or(OsStr::new(default), OsString::as_os_str),
    )
    .join("aichat")
}

pub struct AiChat<'a> {
    home: PathBuf,
    env: Environment,
    bundled: &'a Path,
}

impl<'a> AiChat<'a> {
    pub fn load(bundled: &'a Path) -> Result<Self> {
        let home = env::home_dir().context("Cannot locate the home directory.")?;
        let mut env: Environment = env::vars_os().collect();
        let file = env::var_os("AICHAT_ENV_FILE")
            .map(|p| home.join(p))
            .unwrap_or_else(|| config(&home, &env).join(".env"));
        // Match AIChat's simple KEY=value syntax and precedence, then lock down each request.
        match fs::read_to_string(file) {
            Ok(text) => {
                for line in text.lines() {
                    if let Some((key, value)) = line.split_once('=') {
                        let key = key.trim();
                        if !key.is_empty() && !key.starts_with('#') && !line.contains('\0') {
                            env.insert(key.into(), value.trim().into());
                        }
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => bail!("Cannot read the AIChat environment file."),
        }
        for (key, value) in [
            ("AICHAT_ENV_FILE", "/dev/null"),
            ("AICHAT_FUNCTION_CALLING", "false"),
            ("AICHAT_FUNCTIONS_DIR", "/dev/null"),
            ("AICHAT_CMD_PRELUDE", ""),
            ("AICHAT_SAVE", "false"),
            ("AICHAT_SAVE_SESSION", "false"),
            ("AICHAT_LOG_LEVEL", "off"),
            ("AICHAT_DRY_RUN", "false"),
        ] {
            env.insert(key.into(), value.into());
        }
        Ok(Self { home, env, bundled })
    }

    pub fn roles(&self, role: &str) -> PathBuf {
        if role == "gitcommit" {
            let dir = self
                .env
                .get(OsStr::new("AICHAT_ROLES_DIR"))
                .map(|p| self.home.join(p))
                .unwrap_or_else(|| config(&self.home, &self.env).join("roles"));
            if dir.join("gitcommit.md").is_file() {
                return dir;
            }
        }
        self.bundled.to_owned()
    }

    pub fn generate(&self, role: &str, data: Vec<u8>, deadline: &Deadline<'_>) -> Result<String> {
        let mut cmd = Command::new(executable("aichat")?);
        cmd.args(["-r", role, "-S"])
            .current_dir(&self.home)
            .env_clear()
            .envs(&self.env)
            .env("AICHAT_ROLES_DIR", self.roles(role));
        let out = deadline.run(&mut cmd, Some(data), None)?;
        if !out.status.success() {
            // Provider stderr may contain credentials. Only expose the category.
            let detail = String::from_utf8_lossy(&out.stderr).to_ascii_lowercase();
            if ["api key", "api_key", "unauthorized", "credential", "401"]
                .iter()
                .any(|s| detail.contains(s))
            {
                bail!(
                    "AIChat authentication failed. Check the configured provider and credentials."
                );
            }
            if ["config", "unknown role", "no available model"]
                .iter()
                .any(|s| detail.contains(s))
            {
                bail!("AIChat configuration failed. Check the model, configuration and role.");
            }
            let code = out
                .status
                .code()
                .unwrap_or_else(|| -out.status.signal().unwrap_or_default());
            bail!("AIChat failed (exit {code}). Check your model and provider.");
        }
        String::from_utf8(out.stdout).context("AIChat returned invalid UTF-8.")
    }
}
