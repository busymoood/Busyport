use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::args::Profile;
use crate::docker::{capture, docker, query};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Busyport,
    Devcontainer,
}

#[derive(Debug, Serialize)]
pub(super) struct Workspace {
    pub id: String,
    pub name: String,
    pub container_name: String,
    pub kind: Kind,
    pub status: String,
    pub image: String,
    pub user: Option<String>,
    pub workspace: Option<PathBuf>,
    #[serde(skip)]
    pub local: Option<PathBuf>,
}

// Image metadata is inherited by ordinary Docker containers too. Require
// a project label or a reserved BusyGo name before inspecting a container.
const CANDIDATES: &str = concat!(
    r#"{{if or (.Label "devcontainer.local_folder") (.Label "devcontainer.config_file") "#,
    r#"(eq .Names "devbox") (eq .Names "devbox-rust") (eq .Names "devbox-note")}}{{.ID}}{{end}}"#
);

// Never capture Config.Env, unrelated labels or the full inspect document.
const INSPECT: &str = concat!(
    r#"{"id":{{json .Id}},"name":{{json .Name}},"status":{{json .State.Status}},"#,
    r#""image":{{json .Config.Image}},"user":{{json .Config.User}},"dir":{{json .Config.WorkingDir}},"#,
    r#""folder":{{json (or (index .Config.Labels "devcontainer.local_folder") "")}},"#,
    r#""config":{{json (or (index .Config.Labels "devcontainer.config_file") "")}},"#,
    r#""project":{{json (or (index .Config.Labels "com.docker.compose.project") "")}},"#,
    r#""mounts":[{{range $i,$m := .Mounts}}{{if $i}},{{end}}[{{json .Source}},{{json .Destination}}]{{end}}]}"#
);

#[derive(Deserialize)]
struct Container {
    id: String,
    name: String,
    status: String,
    image: String,
    user: String,
    dir: PathBuf,
    folder: PathBuf,
    config: PathBuf,
    project: String,
    mounts: Vec<(PathBuf, PathBuf)>,
}

fn config_root(config: &Path) -> Option<&Path> {
    let parent = config.parent()?;
    if parent.ends_with(".devcontainer") {
        parent.parent()
    } else {
        Some(parent)
    }
}

impl Container {
    fn workspace(self) -> Option<Workspace> {
        let container_name = self.name.trim_start_matches('/').to_owned();
        let (kind, name, local, dir) = if self.folder.is_absolute() || self.config.is_absolute() {
            let local = if self.folder.is_absolute() {
                Some(self.folder.as_path())
            } else {
                config_root(&self.config)
            };
            let name = local
                .and_then(Path::file_name)
                .and_then(|s| s.to_str())
                .unwrap_or(if self.project.is_empty() {
                    &container_name
                } else {
                    &self.project
                });
            let expected = Path::new("/workspaces").join(name);
            let dir = self
                .mounts
                .iter()
                .find(|(src, _)| Some(src.as_path()) == local)
                .or_else(|| self.mounts.iter().find(|(_, dest)| dest == &expected))
                .map(|(_, dest)| dest.clone())
                .or_else(|| self.dir.is_absolute().then_some(self.dir));
            (
                Kind::Devcontainer,
                name.to_owned(),
                local.map(Path::to_owned),
                dir,
            )
        } else {
            let profile = [Profile::Ide, Profile::Rust, Profile::Note]
                .into_iter()
                .find(|p| p.name() == container_name)?;
            let dir = PathBuf::from(profile.workdir());
            let local = self
                .mounts
                .into_iter()
                .find(|(_, dest)| dest == &dir)
                .map(|(src, _)| src);
            (Kind::Busyport, container_name.clone(), local, Some(dir))
        };
        Some(Workspace {
            id: self.id,
            container_name,
            name,
            kind,
            status: self.status,
            image: self.image,
            user: (!self.user.is_empty()).then_some(self.user),
            workspace: dir,
            local,
        })
    }
}

pub(super) fn discover() -> Result<Vec<Workspace>> {
    let ids = query(&[
        "container",
        "ls",
        "-a",
        "--no-trunc",
        "--format",
        CANDIDATES,
    ])?;
    let ids: Vec<_> = ids.split_whitespace().collect();
    let mut rows = Vec::new();
    for batch in ids.chunks(128) {
        let data = capture(docker(&["container", "inspect", "--format", INSPECT]).args(batch))?;
        for line in data.lines() {
            let container: Container =
                serde_json::from_str(line).context("invalid Docker workspace metadata")?;
            if let Some(row) = container.workspace() {
                rows.push(row);
            }
        }
    }
    rows.sort_by(|a, b| (&a.name, &a.local, &a.id).cmp(&(&b.name, &b.local, &b.id)));
    Ok(rows)
}
