use std::ffi::OsString;

use super::discovery::{Kind, discover};
use crate::console::Console;
use anyhow::{Result, bail};

#[derive(Debug, Default, PartialEq, Eq)]
enum Format {
    #[default]
    Table,
    Names,
    Ids,
    Json,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct List {
    all: bool,
    kind: Option<Kind>,
    format: Format,
}

impl List {
    pub(crate) fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Self> {
        let mut options = Self::default();
        let usage =
            "usage: busygo list [-a|--all] [--type busyport|devcontainer] [--json|--names|-q]";
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--all" | "-a") if !options.all => options.all = true,
                Some("--type") if options.kind.is_none() => {
                    options.kind = Some(match args.next().as_deref().and_then(|s| s.to_str()) {
                        Some("busyport") => Kind::Busyport,
                        Some("devcontainer") => Kind::Devcontainer,
                        _ => bail!("{usage}"),
                    });
                }
                other if options.format == Format::Table => {
                    options.format = match other {
                        Some("--names") => Format::Names,
                        Some("-q" | "--quiet") => Format::Ids,
                        Some("--json") => Format::Json,
                        _ => bail!("{usage}"),
                    }
                }
                _ => bail!("{usage}"),
            }
        }
        Ok(options)
    }
}

pub(crate) fn list(options: List, console: &mut Console) -> Result<()> {
    let mut rows = discover()?;
    rows.retain(|w| {
        (options.all || w.status == "running") && options.kind.is_none_or(|k| k == w.kind)
    });
    if options.format == Format::Json {
        console.println(serde_json::to_string(&rows)?)?;
        return Ok(());
    }
    let width = rows
        .iter()
        .map(|w| w.name.chars().count())
        .max()
        .unwrap_or(0)
        .max(4);
    if options.format == Format::Table {
        console.println(format_args!(
            "{:width$} {:12} {:10} {:10} WORKSPACE",
            "NAME", "TYPE", "STATUS", "USER"
        ))?;
    }
    for row in rows {
        let name = clean(&row.name);
        match options.format {
            Format::Names => console.println(name)?,
            Format::Ids => console.println(row.id)?,
            Format::Table => {
                let kind = match row.kind {
                    Kind::Busyport => "busyport",
                    Kind::Devcontainer => "devcontainer",
                };
                let user = clean(row.user.as_deref().unwrap_or("-"));
                let path = row
                    .workspace
                    .as_deref()
                    .and_then(|p| p.to_str())
                    .unwrap_or("-");
                console.println(format_args!(
                    "{name:width$} {kind:12} {:10} {user:10} {}",
                    row.status,
                    clean(path)
                ))?;
            }
            Format::Json => unreachable!(),
        }
    }
    Ok(())
}

fn clean(value: &str) -> String {
    value.replace(char::is_control, "?")
}
