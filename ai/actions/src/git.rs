use crate::{
    cli::{DEFAULT_LIMIT, Run},
    process::{Deadline, check_size, executable},
    registry::Context,
};
use anyhow::{Context as _, Result, bail, ensure};
use std::{
    io::{self, IsTerminal},
    path::Path,
    process::Command,
    str,
};

const DIFF: [&str; 6] = [
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--no-relative",
    "--submodule=short",
    "--ignore-submodules=dirty",
];

pub struct Git<'a> {
    pub cwd: Option<&'a Path>,
    pub deadline: &'a Deadline<'a>,
}

impl Git<'_> {
    fn query(&self, args: &[&str], limit: u64) -> Result<Option<Vec<u8>>> {
        let mut cmd = Command::new(executable("git")?);
        if let Some(dir) = self.cwd {
            cmd.current_dir(dir);
        }
        cmd.args(["--no-pager", "-c", "core.fsmonitor=false"])
            .args(args);
        let out = self.deadline.run(&mut cmd, None, Some(limit))?;
        Ok(out.status.success().then_some(out.stdout))
    }

    fn required(&self, args: &[&str], limit: u64) -> Result<Vec<u8>> {
        self.query(args, limit)?
            .context("Git could not collect the requested context.")
    }

    fn repository(&self) -> Result<()> {
        ensure!(
            self.query(&["rev-parse", "--git-dir"], DEFAULT_LIMIT)?
                .is_some(),
            "The selected directory is not a Git repository."
        );
        Ok(())
    }

    pub fn suggest(&self) -> Result<Option<String>> {
        self.repository()?;
        let Some(tag) = self
            .query(&["describe", "--tags", "--abbrev=0"], DEFAULT_LIMIT)?
            .filter(|v| !v.is_empty())
        else {
            return Ok(None);
        };
        let tag = str::from_utf8(&tag)
            .context("The nearest Git tag is not valid UTF-8. Specify a range explicitly.")?;
        Ok(Some(format!(
            "{}..HEAD",
            tag.strip_suffix('\n').unwrap_or(tag)
        )))
    }

    fn commit(&self, reference: &str) -> Result<String> {
        let data = self
            .query(
                &[
                    "rev-parse",
                    "--verify",
                    "--end-of-options",
                    &format!("{reference}^{{commit}}"),
                ],
                DEFAULT_LIMIT,
            )?
            .context("The Git range contains an invalid commit reference.")?;
        Ok(str::from_utf8(&data)?.trim().to_owned())
    }

    pub fn collect(&self, args: &Run, context: Context, limit: u64) -> Result<Vec<u8>> {
        if context == Context::GitStagedDiff {
            self.repository()?;
            let mut options = vec!["diff", "--cached"];
            options.extend(DIFF);
            options.push("--");
            let data = self.required(&options, limit)?;
            ensure!(
                !data.trim_ascii().is_empty(),
                "The staged diff is empty. Stage changes first."
            );
            return Ok(data);
        }
        let mr = context == Context::GitMergeRequest;
        let range = match &args.range {
            Some(s) => s.clone(),
            None if mr => bail!(
                "Specify the target and source refs with --range TARGET..SOURCE, for example --range origin/main..HEAD."
            ),
            None => self
                .suggest()?
                .context("No accessible tag. Specify a range, for example --range v1.2.0..HEAD.")?,
        };
        let (from, to) = range
            .split_once("..")
            .filter(|(a, b)| {
                [a, b]
                    .iter()
                    .all(|s| !s.is_empty() && !s.starts_with(['-', '.']) && !s.contains(".."))
            })
            .context("Expected a Git range in the form FROM..TO.")?;
        let base = self.commit(from)?;
        let head = self.commit(to)?;
        let mut options = vec![
            "log",
            "--no-color",
            "--no-notes",
            "--no-show-signature",
            "--no-decorate",
            "--pretty=format:Commit: %h%nTitle: %s%nDescription:%n%b%n---%n",
        ];
        if !(mr || args.include_merges) {
            options.push("--no-merges");
        }
        if args.stat {
            options.push("--stat");
        }
        let commits = format!("{base}..{head}");
        options.extend([commits.as_str(), "--"]);
        let history = self.required(&options, limit)?;
        ensure!(
            !history.trim_ascii().is_empty(),
            "The Git range contains no matching commits."
        );
        if !mr {
            return Ok(history);
        }
        let mut data = b"Git commit history:\n".to_vec();
        data.extend(history);
        if args.diff {
            let mut options = vec!["diff"];
            options.extend(DIFF);
            let range = format!("{base}...{head}");
            options.extend([range.as_str(), "--"]);
            let diff = self.required(&options, limit)?;
            data.extend(b"\n\nGit diff from the merge base:\n");
            data.extend_from_slice(if diff.is_empty() {
                b"(no net changes)"
            } else {
                &diff
            });
        }
        if args.context_stdin {
            ensure!(
                !io::stdin().is_terminal(),
                "Pipe additional merge request context to stdin for --context-stdin."
            );
            let extra = self.deadline.stdin(limit)?;
            if !extra.trim_ascii().is_empty() {
                data.extend(b"\n\nAdditional context supplied by the user:\n");
                data.extend(extra);
            }
        }
        check_size(&data, limit)?;
        Ok(data)
    }
}
