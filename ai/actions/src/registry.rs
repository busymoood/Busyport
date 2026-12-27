use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::Path};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Context {
    CurrentFunction,
    SelectionOrFunction,
    Selection,
    GitCommitRange,
    GitMergeRequest,
    GitStagedDiff,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Output {
    InsertBefore,
    NewBuffer,
    Stdout,
}

#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Validation {
    Doxygen,
    Rustdoc,
    #[default]
    Text,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub label: String,
    pub role: String,
    pub context: Context,
    output: Output,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "filetypes"
    )]
    filetypes: Option<Vec<String>>,
    #[serde(default)]
    pub validation: Validation,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

// Missing filetypes are omitted from `list --json`; explicit null is invalid.
fn filetypes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<String>>, D::Error> {
    Vec::deserialize(d).map(Some)
}
fn default_timeout() -> u64 {
    90
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    version: u32,
    actions: Vec<Action>,
}

fn token(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
}

pub fn load(root: &Path, roles: &Path) -> Result<Vec<Action>> {
    let data = fs::read(root.join("actions.json")).context("Cannot read the action registry")?;
    let registry: Registry = serde_json::from_slice(&data)?;
    ensure!(
        registry.version == 1,
        "Invalid action registry: expected version 1 and an action list."
    );
    let mut ids = HashSet::new();
    for action in &registry.actions {
        let id = &action.id;
        ensure!(
            token(id) && ids.insert(id),
            "The registry contains an invalid or duplicate action ID."
        );
        ensure!(
            !action.label.trim().is_empty(),
            "{id}: invalid action label."
        );
        ensure!(
            token(&action.role) && roles.join(format!("{}.md", action.role)).is_file(),
            "{id}: missing or invalid bundled role."
        );
        ensure!(
            action.output != Output::InsertBefore
                || (action.context == Context::CurrentFunction
                    && action.validation != Validation::Text),
            "{id}: insertion requires a function and a comment validator."
        );
        ensure!(
            action.filetypes.iter().flatten().all(|s| token(s)),
            "{id}: invalid filetypes."
        );
        ensure!(action.timeout_seconds > 0, "{id}: invalid timeout.");
    }
    Ok(registry.actions)
}
