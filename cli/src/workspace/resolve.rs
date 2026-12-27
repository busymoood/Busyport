use std::path::Path;

use anyhow::{Result, bail, ensure};

use super::discovery::Workspace;

/// Exact Docker names outrank ID prefixes and project aliases. Explicit
/// paths select the deepest matching root so nested checkouts work too.
pub(super) fn resolve<'a>(rows: &'a [Workspace], target: &str) -> Result<&'a Workspace> {
    let mut matches: Vec<_> = if target.contains('/') || matches!(target, "." | "..") {
        let path = Path::new(target);
        let canonical = path.canonicalize().ok();
        let mut roots = Vec::new();
        for row in rows {
            if let Some(root) = &row.local
                && (canonical.as_ref().is_some_and(|p| p.starts_with(root))
                    || (canonical.is_none() && path.starts_with(root)))
            {
                roots.push((root.components().count(), row));
            }
        }
        let deepest = roots.iter().map(|(depth, _)| *depth).max().unwrap_or(0);
        roots
            .into_iter()
            .filter(|(depth, _)| *depth == deepest)
            .map(|(_, row)| row)
            .collect()
    } else {
        let mut found: Vec<_> = rows.iter().filter(|w| w.container_name == target).collect();
        if found.is_empty() && target.len() >= 4 {
            found.extend(rows.iter().filter(|w| w.id.starts_with(target)));
        }
        if found.is_empty() {
            found.extend(rows.iter().filter(|w| w.name == target));
        }
        found
    };
    if matches.len() > 1 {
        let choices = matches
            .iter()
            .map(|w| format!("  {}  {}  {}", w.container_name, w.id, w.status))
            .collect::<Vec<_>>()
            .join("\n");
        bail!("multiple workspaces match {target:?}; use a container name or ID:\n{choices}");
    }
    let Some(row) = matches.pop() else {
        bail!("no workspace matches {target:?}; run busygo list --all");
    };
    ensure!(
        row.status == "running",
        "{} is not running (Docker state: {})",
        row.container_name,
        row.status
    );
    Ok(row)
}
