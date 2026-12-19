use std::ffi::OsString;

use anyhow::{Result, bail, ensure};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Profile {
    Ide,
    Rust,
    Note,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Help,
    Version,
    Config,
    Init,
    Edit,
    Status,
    Start,
    Connect,
    Stop,
    Restart,
    Shell(Vec<OsString>),
    Logs(Vec<OsString>),
    Update,
    Recreate,
    Switch(String),
    Uninstall { all: bool, purge: bool },
}

impl Action {
    pub(crate) fn mutates(&self) -> bool {
        !matches!(
            self,
            Self::Help
                | Self::Version
                | Self::Config
                | Self::Status
                | Self::Shell(_)
                | Self::Logs(_)
        )
    }
}

fn valid_tag(tag: &str) -> bool {
    (1..=128).contains(&tag.len())
        && tag.bytes().enumerate().all(|(i, b)| {
            b.is_ascii_alphanumeric() || b == b'_' || (i > 0 && matches!(b, b'.' | b'-'))
        })
}

pub(crate) fn parse(program: &str, mut args: Vec<OsString>) -> Result<(Profile, Action)> {
    let profile = match args.first().and_then(|a| a.to_str()) {
        Some("rust") => Profile::Rust,
        Some("note") => Profile::Note,
        _ => Profile::Ide,
    };
    if profile != Profile::Ide {
        args.remove(0);
        if args.is_empty() {
            return Ok((profile, Action::Connect));
        }
    }
    let mut args = args.into_iter();
    let command = args.next().unwrap_or_default();
    let command = command.to_string_lossy();
    let action = match command.as_ref() {
        "help" | "--help" | "-h" => Action::Help,
        "config" => {
            let usage = format!("usage: {program} config [init|edit]");
            ensure!(profile == Profile::Ide && args.len() <= 1, "{usage}");
            match args.next() {
                None => Action::Config,
                Some(arg) if arg == "init" => Action::Init,
                Some(arg) if arg == "edit" => Action::Edit,
                _ => bail!("{usage}"),
            }
        }
        "--version" | "-V" => {
            ensure!(args.len() == 0, "usage: {program} --version");
            Action::Version
        }
        "shell" => Action::Shell(args.collect()),
        "logs" => Action::Logs(args.collect()),
        "switch" => {
            let tag = args.next().unwrap_or_default();
            let tag = tag.to_string_lossy();
            if profile == Profile::Rust || tag == "rust" || tag.starts_with("rust-") {
                bail!("use busygo rust to run the dedicated Rust image.");
            }
            if profile == Profile::Note || tag == "notes" || tag.starts_with("notes-") {
                bail!("use busygo note to run the dedicated notes image.");
            }
            ensure!(
                args.len() == 0 && valid_tag(&tag),
                "usage: {program} switch TAG (e.g. dev-jfi)"
            );
            Action::Switch(tag.into_owned())
        }
        "uninstall" => {
            let (mut all, mut purge) = (false, false);
            for option in args {
                match option.to_string_lossy().as_ref() {
                    "--all" if profile == Profile::Ide => all = true,
                    "--all" => bail!("--all requires busygo uninstall"),
                    "--purge" => purge = true,
                    other => bail!("unknown uninstall option: {other}"),
                }
            }
            Action::Uninstall { all, purge }
        }
        other => {
            let (name, action) = match other {
                "" | "start" => ("start", Action::Start),
                "status" => (other, Action::Status),
                "stop" => (other, Action::Stop),
                "restart" => (other, Action::Restart),
                "update" => (other, Action::Update),
                "recreate" => (other, Action::Recreate),
                _ => bail!("unknown command: {other} (see {program} help)."),
            };
            ensure!(
                args.len() == 0,
                "the {name} command does not accept arguments."
            );
            action
        }
    };
    Ok((profile, action))
}

#[cfg(test)]
mod tests {
    use super::{Action, Profile, parse, valid_tag};

    #[test]
    fn tags_follow_docker_boundaries() {
        assert!(valid_tag(&"a".repeat(128)));
        assert!(!valid_tag(&"a".repeat(129)));
        assert!(valid_tag("_dev-1.0"));
        for invalid in ["", "-dev", ".dev", "dev/jfi", "é"] {
            assert!(!valid_tag(invalid), "{invalid}");
        }
    }

    #[test]
    fn profile_shortcut_differs_from_explicit_start() {
        assert_eq!(
            parse("busygo", vec![]).unwrap(),
            (Profile::Ide, Action::Start)
        );
        assert_eq!(
            parse("busygo", vec!["note".into()]).unwrap(),
            (Profile::Note, Action::Connect)
        );
        assert_eq!(
            parse("busygo", vec!["rust".into(), "start".into()]).unwrap(),
            (Profile::Rust, Action::Start)
        );
    }
}
