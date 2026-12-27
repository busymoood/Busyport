//! Run Busyport's built-in AI actions without an editor.
mod aichat;
mod cli;
mod git;
mod process;
mod registry;
mod validation;

use aichat::AiChat;
use anyhow::{Context as _, Result, ensure};
use clap::Parser;
use cli::Cli;
use git::Git;
use process::{Deadline, executable};
use registry::{Action, Context};
use std::{
    env,
    io::{self, IsTerminal},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::{AtomicBool, Ordering},
};

fn root() -> Result<PathBuf> {
    let bin = env::current_exe()?.canonicalize()?;
    let dir = bin
        .parent()
        .context("Cannot locate the installation directory.")?;
    // Cargo places local builds two levels below the registry.
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    if matches!(
        dir.file_name().and_then(|s| s.to_str()),
        Some("debug" | "release")
    ) && dir.parent() == Some(source.join("target").as_path())
    {
        return Ok(source.to_owned());
    }
    Ok(dir.to_owned())
}

fn doctor(actions: &[Action], roles: &Path) -> Result<()> {
    let mut failures = Vec::new();
    for name in ["git", "aichat"] {
        match executable(name) {
            Ok(path) => println!("{name}: {}", path.display()),
            Err(error) => failures.push(error.to_string()),
        }
    }
    let chat = AiChat::load(roles)?;
    for action in actions {
        let role = &action.role;
        println!(
            "{role}: {}",
            if chat.roles(role) == roles {
                "bundled"
            } else {
                "user role"
            }
        );
    }
    ensure!(failures.is_empty(), "{}", failures.join(" "));
    Ok(())
}

fn execute(cli: Cli, cancelled: &AtomicBool) -> Result<()> {
    let disabled = matches!(
        env::var("BUSYPORT_AI_DISABLED")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "1" | "true" | "yes" | "on"
    );
    ensure!(
        !disabled || matches!(cli, Cli::Doctor),
        "AI Actions are disabled (BUSYPORT_AI_DISABLED)."
    );
    let root = root()?;
    let roles = root
        .parent()
        .context("Missing configuration directory.")?
        .join("aichat/roles");
    let actions = registry::load(&root, &roles)?;
    match cli {
        Cli::Doctor => {
            println!(
                "AI Actions: {}",
                if disabled { "disabled" } else { "enabled" }
            );
            doctor(&actions, &roles)?;
        }
        Cli::List { json: true } => println!("{}", serde_json::to_string(&actions)?),
        Cli::List { json: false } => {
            for action in actions {
                println!("{:12} {}", action.id, action.label);
            }
        }
        Cli::SuggestRange { cwd } => {
            let deadline = Deadline::new(cancelled, 4)?;
            let git = Git {
                cwd: cwd.as_deref(),
                deadline: &deadline,
            };
            if let Some(range) = git.suggest()? {
                println!("{range}");
            }
        }
        Cli::Run(args) => {
            let action = actions
                .iter()
                .find(|a| a.id == args.id)
                .context("Unknown action. Use busyport-ai list.")?;
            let (limit, seconds) = args.limits(action.context, action.timeout_seconds)?;
            let deadline = Deadline::new(cancelled, seconds)?;
            let data = match action.context {
                Context::GitStagedDiff | Context::GitCommitRange | Context::GitMergeRequest => {
                    Git {
                        cwd: args.cwd.as_deref(),
                        deadline: &deadline,
                    }
                    .collect(&args, action.context, limit)?
                }
                _ => {
                    ensure!(
                        !io::stdin().is_terminal(),
                        "No source context. Pipe the code or text to stdin."
                    );
                    deadline.stdin(limit)?
                }
            };
            let context = args.prepare(data, limit)?;
            let response = AiChat::load(&roles)?.generate(&action.role, context, &deadline)?;
            println!("{}", validation::output(&response, action.validation)?);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = process::cancellation().and_then(|cancelled| {
        let result = execute(cli, &cancelled);
        if cancelled.load(Ordering::Relaxed) {
            eprintln!("busyport-ai: cancelled.");
            return Ok(ExitCode::from(130));
        }
        result.map(|()| ExitCode::SUCCESS)
    });
    result.unwrap_or_else(|err| {
        eprintln!("busyport-ai: {err}");
        ExitCode::FAILURE
    })
}
