//! Image updates and safe container replacement.
//!
//! `update`, `switch` and `recreate` share the same replacement algorithm:
//! resolve the target image, decide whether replacement is needed, validate
//! host settings, stop/rename the old container, create and start the new one,
//! then remove the old backup. Any failure before the new container starts
//! triggers a best-effort restoration of the old container's name and running
//! state.

use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::args::Action;
use crate::console::Console;
use crate::docker::{create_and_start, docker, normalize_failure, query, quiet, run};
use crate::profile::{REPO, Settings};

/// Queries one Docker inspect format field for a container.
///
/// # Errors
///
/// Returns an error if Docker cannot run, fails, or returns non-UTF-8 output.
fn inspect(id: &str, format: &str) -> Result<String> {
    query(&["container", "inspect", "--format", format, id])
}

/// Checks whether a container is running the image currently referenced by a tag.
///
/// The container's exact image ID is compared with the local image ID of the
/// tag. This avoids relying on mutable tag names when deciding whether an
/// update can simply resume the existing container.
///
/// # Errors
///
/// Returns an error if either Docker inspect query fails.
fn same_image(id: &str, image: &str) -> Result<bool> {
    let old = inspect(id, "{{.Image}}")?;
    let local = query(&["image", "inspect", "--format", "{{.Id}}", image])?;
    Ok(old == local)
}

/// Executes `update`, `switch` or `recreate` for one profile.
///
/// `action` determines whether the current tag is pulled (`update`), replaced
/// by a new tag (`switch`), or reused only if its local ID still matches the
/// container (`recreate`). `id` is the existing container ID or an empty
/// string. `program` is the executable name used in actionable error messages.
///
/// For `update` and `switch`, a fresh pull that resolves to the container's
/// existing image resumes the stopped container instead of replacing it. For
/// `recreate`, a changed local tag is rejected because deploying it would be
/// an update rather than a settings refresh. A new container is created only
/// after [`Settings::create_command`] validates all mount and environment
/// inputs.
///
/// # Errors
///
/// Returns an error for missing containers on `recreate`, changed image tags,
/// Docker pull/inspect failures, invalid paths or environment files, or a
/// failed create/start/rollback. The old container is preserved when
/// validation fails; writes to mounted data cannot be rolled back.
pub(crate) fn replace(
    settings: &Settings,
    action: &Action,
    id: &str,
    program: &str,
    console: &mut Console,
) -> Result<()> {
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
            same_image(id, &image)?,
            "the local tag has changed; run {program} update to deploy the new image."
        );
    } else {
        run(&mut docker(&["pull", &image]))?;
        if !id.is_empty() && image == current && same_image(id, &image)? {
            quiet(&["start", id])?;
            console.println(format_args!(
                "{name} is already using the latest image for {image}."
            ))?;
            return Ok(());
        }
    }

    let mut create = settings.create_command(&image, console)?;
    if id.is_empty() {
        create_and_start(&mut create, console)?;
    } else {
        swap(name, id, &mut create, console)?;
    }
    console.println(format_args!("Started {name} with {image}."))?;
    Ok(())
}

/// Stops and renames the old container, swaps in a new one, and cleans up.
///
/// A running container is stopped first; a stopped one stays stopped. The old
/// container is renamed to `<name>-backup-<id>` so the new container can take
/// the profile name. If renaming the old container fails, it is restarted when
/// it was initially running. If the new container cannot be created or
/// started, `create_and_start` has already removed any partial new container;
/// this function renames the old one back and restarts it if it was running.
/// Only after a successful swap is the old container removed.
///
/// # Errors
///
/// Returns an error if stopping, renaming, creating, starting or applying the
/// rollback fails. Rollback failures identify the backup name so it can be
/// recovered manually. Docker failures already reported by Docker are
/// normalized to status `1`.
fn swap(name: &str, id: &str, create: &mut Command, console: &mut Console) -> Result<()> {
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
    if let Err(err) = create_and_start(create, console) {
        if run(&mut docker(&["rename", id, name])).is_err() {
            bail!("could not restore the previous container's name ({backup}).");
        }
        if running && quiet(&["start", id]).is_err() {
            bail!("restored {name} but could not restart it ({id}).");
        }
        console.warn("The previous container was restored.")?;
        return Err(err);
    }
    crate::docker::remove_container(id, false)
}
