//! Host-side identity setup. Only public keys returned by the SSH agent are saved.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::args::GitAction;
use crate::console::Console;

pub(crate) const DIRECTORY: &str = ".config/busyport";
const SIGNING_KEY: &str = "~/.config/busyport/signing_key.pub";

fn config(file: &Path) -> Command {
    let mut git = Command::new("git");
    git.args(["config", "--file"]).arg(file);
    git
}

fn get(mut git: Command, key: &str) -> Result<String> {
    let output = git
        .args(["--get", key])
        .output()
        .context("running git config")?;
    match output.status.code() {
        Some(0) => Ok(String::from_utf8(output.stdout)?.trim().to_owned()),
        Some(1) => Ok(String::new()),
        _ => bail!("cannot read Git setting {key}"),
    }
}

fn prompt(console: &mut Console, question: &str) -> Result<String> {
    console.print(format_args!("{question} "))?;
    console.flush()?;
    let mut line = String::new();
    ensure!(io::stdin().read_line(&mut line)? > 0, "input cancelled");
    Ok(line.trim().to_owned())
}

fn identity(console: &mut Console, key: &str, label: &str) -> Result<String> {
    let mut git = Command::new("git");
    git.args(["config", "--global", "--includes"]);
    let default = get(git, key)?;
    let answer = prompt(console, &format!("{label} [{default}]:"))?;
    let value = if answer.is_empty() { default } else { answer };
    ensure!(!value.is_empty(), "{label} is required");
    Ok(value)
}

fn agent_keys() -> Result<Vec<String>> {
    let output = Command::new("ssh-add")
        .arg("-L")
        .output()
        .context("running ssh-add")?;
    ensure!(
        output.status.success(),
        "no keys available; check ssh-add -L"
    );
    let keys: Vec<_> = String::from_utf8(output.stdout)?
        .lines()
        .map(str::to_owned)
        .collect();
    ensure!(!keys.is_empty(), "SSH agent has no keys");
    Ok(keys)
}

fn select_key(console: &mut Console) -> Result<String> {
    let keys = agent_keys()?;
    for (i, key) in keys.iter().enumerate() {
        console.println(format_args!("{}. {key}", i + 1))?;
    }
    let answer = prompt(console, "Select SSH signing key [1]:")?;
    let index = if answer.is_empty() {
        1
    } else {
        answer.parse::<usize>()?
    };
    keys.into_iter()
        .nth(index.checked_sub(1).context("invalid key number")?)
        .context("invalid key number")
}

fn public_key(path: &Path) -> Result<String> {
    let text = fs::read_to_string(path).context("select a key with busygo git signing enable")?;
    let key = text.trim();
    ensure!(
        !key.contains('\n')
            && ["ssh-", "ecdsa-", "sk-"]
                .iter()
                .any(|prefix| key.starts_with(prefix))
            && key.split_whitespace().nth(1).is_some(),
        "invalid SSH public key"
    );
    Ok(key.to_owned())
}

fn status(console: &mut Console, file: &Path, key_path: &Path) -> Result<()> {
    console.println(format_args!("Configuration: {}", file.display()))?;
    if !file.is_file() {
        console.println("No shared Git identity. Run busygo git init.")?;
        return Ok(());
    }
    for key in [
        "user.name",
        "user.email",
        "gpg.format",
        "commit.gpgsign",
        "tag.gpgsign",
    ] {
        let value = get(config(file), key)?;
        console.println(format_args!(
            "{key}: {}",
            if value.is_empty() { "unset" } else { &value }
        ))?;
    }
    if get(config(file), "user.signingkey")? == SIGNING_KEY {
        let key = public_key(key_path)?;
        let fingerprint = Command::new("ssh-keygen")
            .arg("-lf")
            .arg(key_path)
            .output()?;
        ensure!(fingerprint.status.success(), "invalid SSH public key");
        console.print(String::from_utf8_lossy(&fingerprint.stdout))?;
        let loaded = match agent_keys() {
            Ok(keys)
                if keys
                    .iter()
                    .any(|k| k.split_whitespace().nth(1) == key.split_whitespace().nth(1)) =>
            {
                "loaded"
            }
            Ok(_) => "missing",
            Err(_) => "agent unavailable or empty",
        };
        console.println(format_args!("SSH signing key: {loaded}"))?;
    }
    Ok(())
}

/// Manage the host configuration independently of Docker and profile settings.
pub(crate) fn run(home: &Path, action: GitAction, console: &mut Console) -> Result<()> {
    let dir = home.join(DIRECTORY);
    let file = dir.join("gitconfig");
    let key_path = dir.join("signing_key.pub");
    if action == GitAction::Status {
        return status(console, &file, &key_path);
    }
    ensure!(
        action == GitAction::Init || file.is_file(),
        "run busygo git init first"
    );
    let mut settings = Vec::new();
    let enable = match action {
        GitAction::Init => {
            ensure!(
                !file.try_exists()?,
                "configuration exists; use busygo git edit"
            );
            settings.push(("user.name", identity(console, "user.name", "Name")?));
            settings.push(("user.email", identity(console, "user.email", "Email")?));
            match prompt(console, "Sign commits and tags with SSH? [y/N]")?
                .to_lowercase()
                .as_str()
            {
                "y" | "yes" => true,
                "" | "n" | "no" => false,
                _ => bail!("expected yes or no"),
            }
        }
        GitAction::Enable => true,
        GitAction::Disable => false,
        GitAction::Edit => {
            let result = config(&file).current_dir(home).arg("--edit").status()?;
            ensure!(result.success(), "Git editor exited with {result}");
            return Ok(());
        }
        GitAction::Key => {
            console.println(public_key(&key_path)?)?;
            return Ok(());
        }
        GitAction::Status => unreachable!("handled above"),
    };
    let key = enable.then(|| select_key(console)).transpose()?;
    if enable {
        settings.push(("gpg.format", "ssh".into()));
        settings.push(("user.signingkey", SIGNING_KEY.into()));
    }
    if enable || action == GitAction::Disable {
        settings.push(("commit.gpgsign", enable.to_string()));
        settings.push(("tag.gpgsign", enable.to_string()));
    }
    fs::create_dir_all(&dir)?;
    // Stage edits so a failed git config or cancelled prompt leaves the original intact.
    let staged = dir.join("gitconfig.lock");
    let mut output = fs::File::create_new(&staged).context("locking shared Git config")?;
    let result = (|| {
        if action != GitAction::Init {
            let mut input = fs::File::open(&file)?;
            output.set_permissions(input.metadata()?.permissions())?;
            io::copy(&mut input, &mut output)?;
        }
        drop(output);
        save(console, &staged, &file, settings, key.as_deref())
    })();
    if result.is_err() {
        let _ = fs::remove_file(staged);
    }
    result
}

fn save(
    console: &mut Console,
    staged: &Path,
    file: &Path,
    settings: Vec<(&str, String)>,
    key: Option<&str>,
) -> Result<()> {
    for (name, value) in settings {
        let result = config(staged)
            .args(["--replace-all", "--", name, &value])
            .status()?;
        ensure!(result.success(), "cannot set {name}");
    }
    if let Some(key) = key {
        let temp = file.with_file_name(format!("signing_key.{}.tmp", std::process::id()));
        writeln!(fs::File::create_new(&temp)?, "{key}")?;
        fs::rename(temp, file.with_file_name("signing_key.pub"))?;
    }
    fs::rename(staged, file)?;
    console.println(format_args!("Saved {}", file.display()))?;
    Ok(())
}
