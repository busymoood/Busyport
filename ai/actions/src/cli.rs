use crate::registry::Context;
use anyhow::{Result, bail, ensure};
use clap::{Args, Parser};
use std::{env, path::PathBuf};

pub const DEFAULT_LIMIT: u64 = 128 * 1024;

#[derive(Parser)]
#[command(about = "Run Busyport's built-in AI actions without an editor.")]
pub enum Cli {
    /// List available actions
    List {
        #[arg(long)]
        json: bool,
    },
    /// Check the installation without contacting a provider
    Doctor,
    /// Print the nearest reachable tag range, if any
    SuggestRange {
        #[arg(long)]
        cwd: Option<PathBuf>,
    },
    /// Generate a result
    Run(Run),
}

#[derive(Args)]
pub struct Run {
    pub id: String,
    #[arg(long)]
    pub cwd: Option<PathBuf>,
    #[arg(long)]
    pub range: Option<String>,
    /// Instruction for the custom action
    #[arg(long, conflicts_with = "prompt_stdin")]
    pub prompt: Option<String>,
    /// Read the custom instruction from the first line of stdin
    #[arg(long)]
    pub prompt_stdin: bool,
    #[arg(long)]
    pub stat: bool,
    #[arg(long)]
    pub include_merges: bool,
    /// Include the committed diff for merge-request
    #[arg(long)]
    pub diff: bool,
    /// Read additional merge-request context from stdin
    #[arg(long)]
    pub context_stdin: bool,
    #[arg(long,value_name="SECONDS",value_parser=positive)]
    timeout: Option<String>,
    #[arg(long,value_name="BYTES",value_parser=positive)]
    max_input_bytes: Option<String>,
}

// Keep overflow distinct from syntax errors (exit 1 vs. clap's exit 2).
fn positive(s: &str) -> Result<String, &'static str> {
    let s = s.trim();
    let s = s.strip_prefix('+').unwrap_or(s);
    if s.bytes().all(|c| c.is_ascii_digit()) && s.bytes().any(|c| c != b'0') {
        Ok(s.to_owned())
    } else {
        Err("expected a positive integer")
    }
}
fn configured(name: &str, value: Option<&str>, default: u64, label: &str) -> Result<u64> {
    let inherited = env::var(name).ok();
    let Some(s) = value.or(inherited.as_deref()) else {
        return Ok(default);
    };
    let s = positive(s).map_err(|_| anyhow::anyhow!("{name} must be a positive integer."))?;
    s.parse::<u64>()
        .ok()
        .filter(|n| *n < i64::MAX as u64)
        .ok_or_else(|| anyhow::anyhow!("{label} exceeds the supported range."))
}

impl Run {
    pub fn limits(&self, context: Context, timeout: u64) -> Result<(u64, u64)> {
        if self.id == "custom" {
            ensure!(
                self.prompt_stdin || self.prompt.as_ref().is_some_and(|s| !s.trim().is_empty()),
                "Custom Prompt requires a non-empty --prompt or --prompt-stdin."
            );
        } else if self.prompt.is_some() || self.prompt_stdin {
            bail!("--prompt and --prompt-stdin require the custom action.");
        }
        ensure!(
            matches!(context, Context::GitCommitRange | Context::GitMergeRequest)
                || !(self.range.is_some() || self.stat || self.include_merges),
            "--range, --stat and --include-merges require a Git commit range action."
        );
        ensure!(
            context == Context::GitMergeRequest || !(self.diff || self.context_stdin),
            "--diff and --context-stdin require a merge request action."
        );
        Ok((
            configured(
                "BUSYPORT_AI_MAX_INPUT_BYTES",
                self.max_input_bytes.as_deref(),
                DEFAULT_LIMIT,
                "Input byte limit",
            )?,
            configured(
                "BUSYPORT_AI_TIMEOUT_SECONDS",
                self.timeout.as_deref(),
                timeout,
                "Timeout",
            )?,
        ))
    }

    pub fn prepare(&self, data: Vec<u8>, limit: u64) -> Result<Vec<u8>> {
        let text = std::str::from_utf8(&data)
            .map_err(|_| anyhow::anyhow!("The context must be valid UTF-8."))?;
        if self.id != "custom" {
            ensure!(!text.trim().is_empty(), "The input context is empty.");
            return Ok(data);
        }
        let (prompt, selection) = if self.prompt_stdin {
            text.split_once('\n').unwrap_or((text, ""))
        } else {
            (self.prompt.as_deref().unwrap_or_default(), text)
        };
        ensure!(!prompt.trim().is_empty(), "The custom prompt is empty.");
        // Spaces count toward the original byte limit.
        let data = format!(
            "{{\"prompt\": {}, \"selection\": {}}}",
            serde_json::to_string(prompt)?,
            serde_json::to_string(selection)?
        );
        ensure!(
            data.len() as u64 <= limit,
            "Custom prompt and selection exceed the {limit}-byte limit."
        );
        ensure!(!selection.trim().is_empty(), "The input context is empty.");
        Ok(data.into_bytes())
    }
}
