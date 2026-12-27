//! Command-line parsing for BusyGo.
//!
//! Parsing is intentionally small and dependency-free. The parser recognizes
//! an optional profile prefix (`rust` or `note`), a command and command-specific
//! arguments. It only validates syntax; filesystem and Docker checks happen in
//! [`crate::run`] and the profile modules.
//!
//! ```text
//! busygo [rust | note] [command] [arguments...]
//! ```

use std::ffi::OsString;

use anyhow::{Result, bail, ensure};

/// Supported shells for `busygo completion <shell>`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Shell {
    /// Zsh completion script.
    Zsh,
    /// Bash completion script.
    Bash,
}

/// One of BusyGo's three Docker environments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Profile {
    /// The standard development IDE, managed by `busygo` and `busygo start`.
    Ide,
    /// The Rust development IDE, managed with the `busygo rust` prefix.
    Rust,
    /// The Notes workspace, managed with the `busygo note` prefix.
    Note,
}

/// A parsed BusyGo command and its arguments.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Action {
    /// Print the short usage text (`help`, `--help` or `-h`).
    Help,
    /// Print the CLI version (`--version` or `-V`).
    Version,
    List(crate::workspace::List),
    Attach(crate::workspace::Attach),
    /// Print a shell completion script (`completion zsh|bash`).
    Completion(Shell),
    /// Show effective configuration paths (`config`).
    Config,
    /// Initialize missing configuration without starting Docker (`config init`).
    Init,
    /// Open the configuration file in the user's editor (`config edit`).
    Edit,
    /// Manage the shared host Git identity.
    Git(GitAction),
    /// Show one profile's Docker container table or all three profiles.
    ///
    /// With `json`, print a compact machine-readable status object on stdout.
    Status {
        /// Whether to print the JSON representation instead of the table.
        json: bool,
        /// Whether to include IDE, Rust and Notes (default invocation only).
        all: bool,
    },
    /// Start an existing container or create it from the profile image.
    Start,
    /// `busygo rust` / `busygo note`: start the profile and open Zsh.
    Connect,
    /// Stop the profile's existing container.
    Stop,
    /// Restart the profile's existing container with its current settings.
    Restart,
    /// Open a shell or run a command inside the existing container.
    ///
    /// The vector contains the optional command and its arguments; an empty
    /// vector means "start the default Zsh shell".
    Shell(Vec<OsString>),
    /// Pass all arguments verbatim to `docker logs` for the container.
    Logs(Vec<OsString>),
    /// Report diagnostics and per-profile exposures without changing anything.
    Doctor {
        /// Whether to print the JSON representation.
        json: bool,
        /// Whether to include IDE, Rust and Notes (default invocation only).
        all: bool,
    },
    /// Pull the current image and replace the container if it changed.
    Update,
    /// Recreate the container with the current image and settings.
    Recreate,
    /// Pull an IDE or Notes image tag and replace the container (`switch TAG`).
    Switch(String),
    /// Remove one or all profiles; `purge` also removes named volumes.
    Uninstall {
        /// Select all three profiles (IDE-only option in the CLI).
        all: bool,
        /// Also select the profile's named volumes for deletion.
        purge: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GitAction {
    Init,
    Status,
    Edit,
    Enable,
    Disable,
    Key,
}

impl Action {
    /// Returns whether the action may change Docker resources or local setup.
    ///
    /// This is used by [`crate::run`] to decide whether to acquire the shared
    /// mutation lock. Read-only commands and commands that connect to an
    /// existing container run without holding the lock.
    pub(crate) fn mutates(&self) -> bool {
        !matches!(
            self,
            Self::Help
                | Self::List(_)
                | Self::Attach(_)
                | Self::Version
                | Self::Completion(_)
                | Self::Config
                | Self::Git(GitAction::Status | GitAction::Key)
                | Self::Status { .. }
                | Self::Doctor { .. }
                | Self::Shell(_)
                | Self::Logs(_)
        )
    }
}

/// Validates an image tag before passing it to Docker as a tag component.
///
/// A valid tag contains 1 to 128 characters, starts with an ASCII letter,
/// digit or underscore, and continues with ASCII letters, digits, `_`, `.` or
/// `-`. Rejecting slashes and whitespace keeps `switch TAG` limited to a tag
/// name rather than an arbitrary image reference.
fn valid_tag(tag: &str) -> bool {
    (1..=128).contains(&tag.len())
        && tag.bytes().enumerate().all(|(i, b)| {
            b.is_ascii_alphanumeric() || b == b'_' || (i > 0 && matches!(b, b'.' | b'-'))
        })
}

/// Notes releases use the same three numeric components as stable release tags.
fn valid_notes_tag(tag: &str) -> bool {
    if matches!(tag, "notes" | "preview-notes") {
        return true;
    }
    let Some(version) = tag.strip_prefix("notes-v") else {
        return false;
    };
    let mut parts = version.split('.');
    valid_tag(tag)
        && parts.clone().count() == 3
        && parts.all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// Parses command-line arguments for one profile and action.
///
/// `program` is the executable name shown in usage errors. `args` contains
/// only the arguments after the executable name. A leading `rust` or `note`
/// selects a non-default profile; without a following command, that profile
/// maps to [`Action::Connect`] so the shortcut starts the container and opens
/// Zsh. With no arguments at all, the default action is IDE startup.
///
/// The parser rejects missing or extra arguments for `switch` and scalar
/// commands, rejects `--all` outside the default IDE profile, and rejects
/// image tags that belong to the Rust or Notes images on the default profile.
///
/// # Errors
///
/// Returns a user-facing error when a command is unknown, an option is
/// invalid, an unsupported combination is requested, or an image tag is not a
/// valid Docker tag.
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
        "git" if profile == Profile::Ide => {
            let args = args.as_slice();
            Action::Git(match args {
                [a] if a == "init" => GitAction::Init,
                [a] if a == "status" => GitAction::Status,
                [a] if a == "edit" => GitAction::Edit,
                [a, b] if a == "signing" && b == "enable" => GitAction::Enable,
                [a, b] if a == "signing" && b == "disable" => GitAction::Disable,
                [a, b] if a == "signing" && b == "key" => GitAction::Key,
                _ => bail!("usage: {program} git init|status|edit|signing <enable|disable|key>"),
            })
        }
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
        "completion" => {
            let usage = format!("usage: {program} completion zsh|bash");
            ensure!(profile == Profile::Ide && args.len() == 1, "{usage}");
            match args.next().unwrap_or_default().to_string_lossy().as_ref() {
                "zsh" => Action::Completion(Shell::Zsh),
                "bash" => Action::Completion(Shell::Bash),
                _ => bail!("{usage}"),
            }
        }
        "--version" | "-V" => {
            ensure!(args.len() == 0, "usage: {program} --version");
            Action::Version
        }
        "list" | "ls" if profile == Profile::Ide => {
            Action::List(crate::workspace::List::parse(args)?)
        }
        "attach" if profile == Profile::Ide => {
            Action::Attach(crate::workspace::Attach::parse(args)?)
        }
        "shell" => Action::Shell(args.collect()),
        "logs" => Action::Logs(args.collect()),
        "switch" if profile == Profile::Note => {
            let tag = args.next().unwrap_or_default();
            let tag = tag.to_string_lossy();
            ensure!(
                args.len() == 0 && valid_notes_tag(&tag),
                "usage: {program} note switch notes|preview-notes|notes-vX.Y.Z"
            );
            Action::Switch(tag.into_owned())
        }
        "switch" => {
            let tag = args.next().unwrap_or_default();
            let tag = tag.to_string_lossy();
            if profile == Profile::Rust
                || tag == "rust"
                || tag == "preview-rust"
                || tag.starts_with("rust-")
            {
                bail!("use busygo rust to run the dedicated Rust image.");
            }
            if tag == "notes" || tag == "preview-notes" || tag.starts_with("notes-") {
                bail!("use busygo note to run the dedicated notes image.");
            }
            ensure!(
                args.len() == 0 && valid_tag(&tag),
                "usage: {program} switch TAG (e.g. dev-jfi)"
            );
            Action::Switch(tag.into_owned())
        }
        "status" => {
            let (mut json, mut all) = (false, false);
            for option in args {
                match option.to_string_lossy().as_ref() {
                    "--json" if !json => json = true,
                    "--all" if profile != Profile::Ide => {
                        bail!("--all requires busygo status");
                    }
                    "--all" if !all => all = true,
                    _ => {
                        let (prefix, options) = match profile {
                            Profile::Ide => ("", "status [--all] [--json]"),
                            Profile::Rust => ("rust ", "status [--json]"),
                            Profile::Note => ("note ", "status [--json]"),
                        };
                        bail!("usage: {program} {prefix}{options}");
                    }
                }
            }
            Action::Status { json, all }
        }
        "doctor" => {
            let (mut json, mut all) = (false, false);
            for option in args {
                match option.to_string_lossy().as_ref() {
                    "--json" if !json => json = true,
                    "--all" if profile != Profile::Ide => {
                        bail!("--all requires busygo doctor");
                    }
                    "--all" if !all => all = true,
                    _ => {
                        let (prefix, options) = match profile {
                            Profile::Ide => ("", "doctor [--all] [--json]"),
                            Profile::Rust => ("rust ", "doctor [--json]"),
                            Profile::Note => ("note ", "doctor [--json]"),
                        };
                        bail!("usage: {program} {prefix}{options}");
                    }
                }
            }
            Action::Doctor { json, all }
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
    use super::{Action, Profile, Shell, parse, valid_tag};

    /// Checks `completion` accepts only zsh or bash on the default profile.
    #[test]
    fn completion_requires_supported_shell() {
        assert_eq!(
            parse("busygo", vec!["completion".into(), "zsh".into()]).unwrap(),
            (Profile::Ide, Action::Completion(Shell::Zsh))
        );
        assert_eq!(
            parse("busygo", vec!["completion".into(), "bash".into()]).unwrap(),
            (Profile::Ide, Action::Completion(Shell::Bash))
        );
        for args in [
            vec!["completion".into()],
            vec!["completion".into(), "fish".into()],
            vec!["completion".into(), "zsh".into(), "extra".into()],
            vec!["rust".into(), "completion".into(), "zsh".into()],
        ] {
            let error = parse("busygo", args).unwrap_err().to_string();
            assert!(
                error.contains("usage: busygo completion zsh|bash"),
                "{error}"
            );
        }
    }

    /// Checks the Docker tag length and character rules.
    #[test]
    fn tags_follow_docker_boundaries() {
        assert!(valid_tag(&"a".repeat(128)));
        assert!(!valid_tag(&"a".repeat(129)));
        assert!(valid_tag("_dev-1.0"));
        for invalid in ["", "-dev", ".dev", "dev/jfi", "é"] {
            assert!(!valid_tag(invalid), "{invalid}");
        }
    }

    /// Checks `status` parses `--json` and default-profile-only `--all`.
    #[test]
    fn status_parses_output_flags() {
        assert_eq!(
            parse("busygo", vec!["status".into()]).unwrap(),
            (
                Profile::Ide,
                Action::Status {
                    json: false,
                    all: false
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["status".into(), "--all".into(), "--json".into()]
            )
            .unwrap(),
            (
                Profile::Ide,
                Action::Status {
                    json: true,
                    all: true
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["rust".into(), "status".into(), "--json".into()]
            )
            .unwrap(),
            (
                Profile::Rust,
                Action::Status {
                    json: true,
                    all: false
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["note".into(), "status".into(), "--json".into()]
            )
            .unwrap(),
            (
                Profile::Note,
                Action::Status {
                    json: true,
                    all: false
                }
            )
        );
        for args in [
            vec!["status".into(), "--json".into(), "--json".into()],
            vec!["status".into(), "--all".into(), "--all".into()],
            vec!["status".into(), "extra".into()],
        ] {
            assert!(parse("busygo", args).is_err());
        }
        assert_eq!(
            parse(
                "busygo",
                vec!["rust".into(), "status".into(), "--all".into()]
            )
            .unwrap_err()
            .to_string(),
            "--all requires busygo status"
        );
        assert!(
            parse(
                "busygo",
                vec!["rust".into(), "status".into(), "extra".into()]
            )
            .unwrap_err()
            .to_string()
            .contains("usage: busygo rust status [--json]")
        );
    }

    /// Checks `doctor` parses `--json` and default-profile-only `--all`.
    #[test]
    fn doctor_parses_output_flags() {
        assert_eq!(
            parse("busygo", vec!["doctor".into()]).unwrap(),
            (
                Profile::Ide,
                Action::Doctor {
                    json: false,
                    all: false
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["doctor".into(), "--all".into(), "--json".into()]
            )
            .unwrap(),
            (
                Profile::Ide,
                Action::Doctor {
                    json: true,
                    all: true
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["note".into(), "doctor".into(), "--json".into()]
            )
            .unwrap(),
            (
                Profile::Note,
                Action::Doctor {
                    json: true,
                    all: false
                }
            )
        );
        assert_eq!(
            parse(
                "busygo",
                vec!["rust".into(), "doctor".into(), "--all".into()]
            )
            .unwrap_err()
            .to_string(),
            "--all requires busygo doctor"
        );
        assert!(
            parse(
                "busygo",
                vec!["rust".into(), "doctor".into(), "extra".into()]
            )
            .unwrap_err()
            .to_string()
            .contains("usage: busygo rust doctor [--json]")
        );
        assert!(
            parse(
                "busygo",
                vec!["doctor".into(), "--all".into(), "--all".into()]
            )
            .is_err()
        );
    }

    /// Checks that profile shortcuts open Zsh while `start` stays in background.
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
