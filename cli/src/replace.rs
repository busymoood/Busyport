use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::args::Action;
use crate::docker::{create_and_start, docker, normalize_failure, query, quiet, run};
use crate::profile::{REPO, Settings};

fn inspect(id: &str, format: &str) -> Result<String> {
    query(&["container", "inspect", "--format", format, id])
}

fn same_image(id: &str, image: &str) -> Result<bool> {
    let old = inspect(id, "{{.Image}}")?;
    let local = query(&["image", "inspect", "--format", "{{.Id}}", image])?;
    Ok(old == local)
}

pub(crate) fn replace(settings: &Settings, action: &Action, id: &str, program: &str) -> Result<()> {
    let name = settings.profile.name();
    let current = if id.is_empty() {
        settings.profile.image()
    } else {
        inspect(id, "{{.Config.Image}}")?
    };
    let image = match action {
        Action::Switch(tag) => format!("{REPO}:{tag}"),
        _ => current.clone(),
    };
    if *action == Action::Recreate {
        ensure!(
            !id.is_empty(),
            "no {name} container found; run {program} start first."
        );
        ensure!(
            same_image(id, &image).unwrap_or(false),
            "the local tag has changed; run {program} update to deploy the new image."
        );
    } else {
        run(&mut docker(&["pull", &image]))?;
        if !id.is_empty() && image == current && same_image(id, &image)? {
            quiet(&["start", id])?;
            println!("{name} is already using the latest image for {image}.");
            return Ok(());
        }
    }

    let mut create = settings.create_command(&image)?;
    if id.is_empty() {
        create_and_start(&mut create)?;
    } else {
        swap(name, id, &mut create)?;
    }
    println!("Started {name} with {image}.");
    Ok(())
}

fn swap(name: &str, id: &str, create: &mut Command) -> Result<()> {
    let running = inspect(id, "{{.State.Running}}")? == "true";
    let backup = format!("{name}-backup-{id}");
    if running {
        quiet(&["stop", id])?;
    }
    if let Err(err) = run(&mut docker(&["rename", id, &backup])) {
        if running {
            quiet(&["start", id])?;
        }
        return Err(normalize_failure(err));
    }
    if let Err(err) = create_and_start(create) {
        if run(&mut docker(&["rename", id, name])).is_err() {
            bail!("could not restore the previous container's name ({backup}).");
        }
        if running && quiet(&["start", id]).is_err() {
            bail!("restored {name} but could not restart it ({id}).");
        }
        eprintln!("The previous container was restored.");
        return Err(err);
    }
    quiet(&["rm", id])
}
