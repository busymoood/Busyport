//! Shell completion scripts for BusyGo.
//!
//! The scripts are generated from the command lists below and printed by
//! `busygo completion zsh|bash`. They only rely on shell builtins and the
//! installed completion function, so pressing Tab never starts BusyGo, Docker
//! or any network request.

use crate::args::Shell;

/// Commands accepted on the default IDE profile, including profile shortcuts.
const IDE_COMMANDS: &[&str] = &[
    "list",
    "ls",
    "attach",
    "start",
    "shell",
    "rust",
    "note",
    "config",
    "git",
    "status",
    "doctor",
    "logs",
    "stop",
    "restart",
    "update",
    "recreate",
    "switch",
    "uninstall",
    "completion",
    "help",
    "--version",
    "--help",
    "-V",
    "-h",
];

/// Commands accepted after the `rust` profile prefix.
const RUST_COMMANDS: &[&str] = &[
    "start",
    "shell",
    "status",
    "doctor",
    "logs",
    "stop",
    "restart",
    "update",
    "recreate",
    "uninstall",
    "help",
    "--version",
    "--help",
    "-V",
    "-h",
];

/// Commands accepted after the `note` profile prefix.
const NOTE_COMMANDS: &[&str] = &[
    "start",
    "shell",
    "status",
    "doctor",
    "logs",
    "stop",
    "restart",
    "update",
    "recreate",
    "switch",
    "uninstall",
    "help",
    "--version",
    "--help",
    "-V",
    "-h",
];

const CONFIG_SUBCOMMANDS: &[&str] = &["init", "edit"];
const GIT_SUBCOMMANDS: &[&str] = &["init", "status", "edit", "signing"];
const SIGNING_SUBCOMMANDS: &[&str] = &["enable", "disable", "key"];
const COMPLETION_SHELLS: &[&str] = &["zsh", "bash"];
const IDE_STATUS_OPTIONS: &[&str] = &["--all", "--json"];
const PROFILE_STATUS_OPTIONS: &[&str] = &["--json"];
const IDE_UNINSTALL_OPTIONS: &[&str] = &["--all", "--purge"];
const PROFILE_UNINSTALL_OPTIONS: &[&str] = &["--purge"];
const NOTE_SWITCH_TAGS: &[&str] = &["notes", "preview-notes"];
const LOG_OPTIONS: &[&str] = &[
    "-f",
    "--follow",
    "--details",
    "--since",
    "--tail",
    "--timestamps",
    "-t",
    "--until",
];

/// Returns a completion script for `shell`, ready to be sourced by the user.
pub(crate) fn script(shell: Shell) -> String {
    let template = match shell {
        Shell::Zsh => ZSH_TEMPLATE,
        Shell::Bash => BASH_TEMPLATE,
    };
    let replacements = [
        ("@IDE_COMMANDS@", shell_words(IDE_COMMANDS)),
        ("@RUST_COMMANDS@", shell_words(RUST_COMMANDS)),
        ("@NOTE_COMMANDS@", shell_words(NOTE_COMMANDS)),
        ("@CONFIG_SUBCOMMANDS@", shell_words(CONFIG_SUBCOMMANDS)),
        ("@GIT_SUBCOMMANDS@", shell_words(GIT_SUBCOMMANDS)),
        ("@SIGNING_SUBCOMMANDS@", shell_words(SIGNING_SUBCOMMANDS)),
        ("@COMPLETION_SHELLS@", shell_words(COMPLETION_SHELLS)),
        ("@IDE_STATUS_OPTIONS@", shell_words(IDE_STATUS_OPTIONS)),
        (
            "@PROFILE_STATUS_OPTIONS@",
            shell_words(PROFILE_STATUS_OPTIONS),
        ),
        (
            "@IDE_UNINSTALL_OPTIONS@",
            shell_words(IDE_UNINSTALL_OPTIONS),
        ),
        (
            "@PROFILE_UNINSTALL_OPTIONS@",
            shell_words(PROFILE_UNINSTALL_OPTIONS),
        ),
        ("@NOTE_SWITCH_TAGS@", shell_words(NOTE_SWITCH_TAGS)),
        ("@LOG_OPTIONS@", shell_words(LOG_OPTIONS)),
    ];
    replacements
        .into_iter()
        .fold(template.to_owned(), |rendered, (marker, words)| {
            rendered.replace(marker, &words)
        })
}

/// Formats candidate words as single-quoted shell array elements.
fn shell_words(words: &[&str]) -> String {
    words
        .iter()
        .map(|word| format!("'{word}'"))
        .collect::<Vec<_>>()
        .join(" ")
}

const ZSH_TEMPLATE: &str = r#"#compdef busygo

if ! (( $+functions[compdef] )); then
  autoload -Uz compinit && compinit
fi

_busygo() {
  local -a ide_commands=(@IDE_COMMANDS@)
  local -a rust_commands=(@RUST_COMMANDS@)
  local -a note_commands=(@NOTE_COMMANDS@)
  local -a config_subcommands=(@CONFIG_SUBCOMMANDS@)
  local -a git_subcommands=(@GIT_SUBCOMMANDS@)
  local -a signing_subcommands=(@SIGNING_SUBCOMMANDS@)
  local -a completion_shells=(@COMPLETION_SHELLS@)
  local -a ide_status_options=(@IDE_STATUS_OPTIONS@)
  local -a profile_status_options=(@PROFILE_STATUS_OPTIONS@)
  local -a ide_uninstall_options=(@IDE_UNINSTALL_OPTIONS@)
  local -a profile_uninstall_options=(@PROFILE_UNINSTALL_OPTIONS@)
  local -a note_switch_tags=(@NOTE_SWITCH_TAGS@)
  local -a log_options=(@LOG_OPTIONS@)
  local profile=ide
  local -i cmd_index=2

  if (( CURRENT == 2 )); then
    compadd -- "${ide_commands[@]}"
    return
  fi

  case "${words[2]}" in
    rust)
      profile=rust
      cmd_index=3
      ;;
    note)
      profile=note
      cmd_index=3
      ;;
  esac

  if (( CURRENT == cmd_index )); then
    case "$profile" in
      rust) compadd -- "${rust_commands[@]}" ;;
      note) compadd -- "${note_commands[@]}" ;;
      *) compadd -- "${ide_commands[@]}" ;;
    esac
    return
  fi

  local cmd="${words[cmd_index]}"
  case "$cmd" in
    config)
      if (( CURRENT == cmd_index + 1 )); then
        compadd -- "${config_subcommands[@]}"
      fi
      ;;
    git)
      if (( CURRENT == cmd_index + 1 )); then
        compadd -- "${git_subcommands[@]}"
      elif [[ "${words[cmd_index + 1]}" == signing ]] && (( CURRENT == cmd_index + 2 )); then
        compadd -- "${signing_subcommands[@]}"
      fi
      ;;
    completion)
      if (( CURRENT == cmd_index + 1 )); then
        compadd -- "${completion_shells[@]}"
      fi
      ;;
    switch)
      if [[ "$profile" == note ]] && (( CURRENT == cmd_index + 1 )); then
        compadd -- "${note_switch_tags[@]}"
      fi
      ;;
    status|doctor)
      if [[ "$profile" == ide ]]; then
        compadd -- "${ide_status_options[@]}"
      else
        compadd -- "${profile_status_options[@]}"
      fi
      ;;
    uninstall)
      if [[ "$profile" == ide ]]; then
        compadd -- "${ide_uninstall_options[@]}"
      else
        compadd -- "${profile_uninstall_options[@]}"
      fi
      ;;
    logs)
      if [[ "${words[CURRENT]}" == -* ]]; then
        compadd -- "${log_options[@]}"
      fi
      ;;
    shell)
      if (( CURRENT == cmd_index + 1 )); then
        _command_names -e
      else
        _files
      fi
      ;;
  esac
}

if [[ "${funcstack[1]-}" == _busygo ]]; then
  _busygo "$@"
else
  compdef _busygo busygo
fi
"#;

const BASH_TEMPLATE: &str = r#"# bash completion for busygo

_busygo_completion() {
  local cur="${COMP_WORDS[COMP_CWORD]}"
  local -a candidates=()
  local -a ide_commands=(@IDE_COMMANDS@)
  local -a rust_commands=(@RUST_COMMANDS@)
  local -a note_commands=(@NOTE_COMMANDS@)
  local -a config_subcommands=(@CONFIG_SUBCOMMANDS@)
  local -a git_subcommands=(@GIT_SUBCOMMANDS@)
  local -a signing_subcommands=(@SIGNING_SUBCOMMANDS@)
  local -a completion_shells=(@COMPLETION_SHELLS@)
  local -a ide_status_options=(@IDE_STATUS_OPTIONS@)
  local -a profile_status_options=(@PROFILE_STATUS_OPTIONS@)
  local -a ide_uninstall_options=(@IDE_UNINSTALL_OPTIONS@)
  local -a profile_uninstall_options=(@PROFILE_UNINSTALL_OPTIONS@)
  local -a note_switch_tags=(@NOTE_SWITCH_TAGS@)
  local -a log_options=(@LOG_OPTIONS@)
  local profile=ide
  local cmd_index=1

  if (( COMP_CWORD == 1 )); then
    candidates=("${ide_commands[@]}")
  else
    case "${COMP_WORDS[1]}" in
      rust|note)
        profile="${COMP_WORDS[1]}"
        cmd_index=2
        ;;
    esac

    if (( COMP_CWORD == cmd_index )); then
      case "$profile" in
        rust) candidates=("${rust_commands[@]}") ;;
        note) candidates=("${note_commands[@]}") ;;
        *) candidates=("${ide_commands[@]}") ;;
      esac
    else
      local cmd="${COMP_WORDS[cmd_index]}"
      case "$cmd" in
        config)
          if (( COMP_CWORD == cmd_index + 1 )); then
            candidates=("${config_subcommands[@]}")
          fi
          ;;
        git)
          if (( COMP_CWORD == cmd_index + 1 )); then
            candidates=("${git_subcommands[@]}")
          elif [[ "${COMP_WORDS[cmd_index + 1]}" == signing ]] && (( COMP_CWORD == cmd_index + 2 )); then
            candidates=("${signing_subcommands[@]}")
          fi
          ;;
        completion)
          if (( COMP_CWORD == cmd_index + 1 )); then
            candidates=("${completion_shells[@]}")
          fi
          ;;
        switch)
          if [[ "$profile" == note ]] && (( COMP_CWORD == cmd_index + 1 )); then
            candidates=("${note_switch_tags[@]}")
          fi
          ;;
        status|doctor)
          if [[ "$profile" == ide ]]; then
            candidates=("${ide_status_options[@]}")
          else
            candidates=("${profile_status_options[@]}")
          fi
          ;;
        uninstall)
          if [[ "$profile" == ide ]]; then
            candidates=("${ide_uninstall_options[@]}")
          else
            candidates=("${profile_uninstall_options[@]}")
          fi
          ;;
        logs)
          if [[ "$cur" == -* ]]; then
            candidates=("${log_options[@]}")
          fi
          ;;
        shell)
          if (( COMP_CWORD == cmd_index + 1 )); then
            COMPREPLY=($(compgen -c -- "$cur"))
            return 0
          fi
          return 0
          ;;
      esac
    fi
  fi

  COMPREPLY=($(compgen -W "${candidates[*]}" -- "$cur"))
}

complete -o default -F _busygo_completion busygo
"#;

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::{
        COMPLETION_SHELLS, CONFIG_SUBCOMMANDS, GIT_SUBCOMMANDS, IDE_COMMANDS, IDE_STATUS_OPTIONS,
        IDE_UNINSTALL_OPTIONS, NOTE_COMMANDS, NOTE_SWITCH_TAGS, PROFILE_STATUS_OPTIONS,
        PROFILE_UNINSTALL_OPTIONS, RUST_COMMANDS, SIGNING_SUBCOMMANDS, Shell, script,
    };
    use crate::args::{Profile, parse};

    /// Builds an argument vector with an optional profile prefix.
    fn words(prefix: Option<&str>, words: &[&str]) -> Vec<OsString> {
        prefix
            .into_iter()
            .chain(words.iter().copied())
            .map(OsString::from)
            .collect()
    }

    /// Replaces commands that require an argument with a valid example.
    fn sample_command(command: &str) -> Vec<&str> {
        match command {
            "attach" => vec!["attach", "."],
            "git" => vec!["git", "status"],
            "completion" => vec!["completion", "zsh"],
            "switch" => vec!["switch", "main"],
            other => vec![other],
        }
    }

    /// Every advertised command is accepted by the parser for its profile.
    #[test]
    fn listed_commands_parse_for_their_profiles() {
        for command in IDE_COMMANDS {
            match *command {
                "rust" => {
                    assert!(parse("busygo", words(Some("rust"), &["start"])).is_ok());
                }
                "note" => {
                    assert!(parse("busygo", words(Some("note"), &["start"])).is_ok());
                }
                _ => {
                    let args = sample_command(command);
                    let result = parse("busygo", words(None, &args));
                    assert!(result.is_ok(), "IDE command {command:?}: {result:?}");
                }
            }
        }
        for (profile, name, commands) in [
            (Profile::Rust, "rust", RUST_COMMANDS),
            (Profile::Note, "note", NOTE_COMMANDS),
        ] {
            for command in commands {
                let args = if profile == Profile::Note && *command == "switch" {
                    vec!["switch", "notes"]
                } else {
                    sample_command(command)
                };
                let result = parse("busygo", words(Some(name), &args));
                assert!(result.is_ok(), "{name} command {command:?}: {result:?}");
                assert_eq!(result.unwrap().0, profile);
            }
        }
    }

    /// Advertised subcommands and options are accepted where they apply.
    #[test]
    fn listed_subcommands_and_options_parse() {
        for subcommand in CONFIG_SUBCOMMANDS {
            assert!(parse("busygo", words(None, &["config", subcommand])).is_ok());
        }
        for subcommand in GIT_SUBCOMMANDS {
            let args = if *subcommand == "signing" {
                vec!["git", "signing", "enable"]
            } else {
                vec!["git", subcommand]
            };
            assert!(parse("busygo", words(None, &args)).is_ok());
        }
        for subcommand in SIGNING_SUBCOMMANDS {
            assert!(
                parse("busygo", words(None, &["git", "signing", subcommand])).is_ok(),
                "git signing {subcommand}"
            );
        }
        for shell in COMPLETION_SHELLS {
            assert!(parse("busygo", words(None, &["completion", shell])).is_ok());
        }
        for tag in NOTE_SWITCH_TAGS {
            assert!(parse("busygo", words(Some("note"), &["switch", tag])).is_ok());
        }
        for command in ["status", "doctor"] {
            for option in IDE_STATUS_OPTIONS {
                assert!(parse("busygo", words(None, &[command, option])).is_ok());
            }
            for (profile, prefix) in [("rust", "rust"), ("note", "note")] {
                for option in PROFILE_STATUS_OPTIONS {
                    let args = words(Some(prefix), &[command, option]);
                    assert!(
                        parse("busygo", args).is_ok(),
                        "{profile} {command} {option}"
                    );
                }
                let args = words(Some(prefix), &[command, "--all"]);
                assert!(
                    parse("busygo", args).is_err(),
                    "{profile} {command} must reject --all"
                );
            }
        }
        for option in IDE_UNINSTALL_OPTIONS {
            assert!(parse("busygo", words(None, &["uninstall", option])).is_ok());
        }
        for option in PROFILE_UNINSTALL_OPTIONS {
            assert!(parse("busygo", words(Some("rust"), &["uninstall", option])).is_ok());
            assert!(parse("busygo", words(Some("note"), &["uninstall", option])).is_ok());
        }
    }

    /// Each shell script registers the completion function for `busygo`.
    #[test]
    fn scripts_register_busygo_completion() {
        assert!(
            script(Shell::Zsh).contains("compdef _busygo busygo"),
            "zsh script must register _busygo"
        );
        assert!(
            script(Shell::Bash).contains("complete -o default -F _busygo_completion busygo"),
            "bash script must register _busygo_completion"
        );
        for marker in [
            "@IDE_COMMANDS@",
            "@RUST_COMMANDS@",
            "@NOTE_COMMANDS@",
            "@CONFIG_SUBCOMMANDS@",
            "@GIT_SUBCOMMANDS@",
            "@SIGNING_SUBCOMMANDS@",
            "@COMPLETION_SHELLS@",
            "@IDE_STATUS_OPTIONS@",
            "@PROFILE_STATUS_OPTIONS@",
            "@IDE_UNINSTALL_OPTIONS@",
            "@PROFILE_UNINSTALL_OPTIONS@",
            "@NOTE_SWITCH_TAGS@",
            "@LOG_OPTIONS@",
        ] {
            for shell in [Shell::Zsh, Shell::Bash] {
                assert!(
                    !script(shell).contains(marker),
                    "unreplaced marker {marker} in {shell:?} script"
                );
            }
        }
    }
}
