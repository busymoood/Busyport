//! Uninstall planning and confirmation.
//!
//! Uninstall first discovers and prints every resource it would remove, asks
//! for explicit confirmation, and only then stops/removes containers, deletes
//! unused local image tags and optionally removes the profile's named volumes.
//! Host directories, configuration files and unrelated Docker resources are
//! never selected.

use std::io;

use anyhow::{Context, Result, ensure};

use crate::args::Profile;
use crate::console::Console;
use crate::docker::{docker, query, quiet, run};
use crate::profile::REPO;

/// Resources selected for one or more profiles before confirmation.
#[derive(Default)]
struct Plan {
    /// Docker container IDs to stop and remove.
    containers: Vec<String>,
    /// Local image references paired with their expected image ID.
    images: Vec<(String, String)>,
    /// Named volumes whose deletion was requested and whose names exist.
    volumes: Vec<&'static str>,
}

impl Plan {
    /// Discovers the containers, image tag and volumes belonging to one profile.
    ///
    /// Containers are matched by exact name. If a container exists, its
    /// configured image must belong to the BusyGo registry package and its
    /// image ID is recorded as the expected ID for the local tag. Images used
    /// by another tag, changed since inspection, or shared by another container
    /// are left untracked or skipped later. With `purge`, only named volumes
    /// from [`Profile::volumes`] that appear in `existing` (the current Docker
    /// volume list) are added to the plan. Nothing is removed yet.
    ///
    /// # Errors
    ///
    /// Returns an error for Docker query failures, a container using an
    /// unexpected image reference, or malformed inspect output.
    fn collect(&mut self, profile: Profile, existing: &str, console: &mut Console) -> Result<()> {
        let name = profile.name();
        let id = query(&[
            "container",
            "ls",
            "-aq",
            "--no-trunc",
            "--filter",
            &format!("name=^/{name}$"),
        ])?;
        let (image, expected) = if id.is_empty() {
            (profile.image(), None)
        } else {
            let info = query(&[
                "container",
                "inspect",
                "--format",
                "{{.Config.Image}} {{.Image}}",
                &id,
            ])?;
            let (image, image_id) = info.split_once(' ').context("missing container image ID")?;
            ensure!(
                image.starts_with(&format!("{REPO}:")) && !image_id.is_empty(),
                "refusing to remove {name}: unexpected image {image}"
            );
            console.println(format_args!("Container: {name} ({image})"))?;
            self.containers.push(id);
            (image.to_owned(), Some(image_id.to_owned()))
        };
        let local = query(&["image", "ls", "--no-trunc", "--format", "{{.ID}}", &image])?;
        if !local.is_empty() {
            if expected.is_some_and(|id| id != local) {
                console.println(format_args!(
                    "Keeping {image}: the tag now points to a different image."
                ))?;
            } else {
                console.println(format_args!("Local image: {image}"))?;
                self.images.push((image, local));
            }
        }
        for &(volume, _) in profile.volumes() {
            if existing.lines().any(|line| line == volume) {
                console.println(format_args!("Delete volume: {volume}"))?;
                self.volumes.push(volume);
            }
        }
        Ok(())
    }

    /// Prints the plan and asks the user to confirm or cancel.
    ///
    /// Returns `true` only for the explicit answer: `PURGE` when purging
    /// volumes, or `y`/`Y`/`yes` otherwise. EOF, blank input and any other
    /// answer cancel without removing anything. A warning is printed when the
    /// selected volumes may be shared with Dev Containers.
    ///
    /// # Errors
    ///
    /// Returns an error if writing the prompt or reading stdin fails.
    fn confirmed(&self, purge: bool, console: &mut Console) -> Result<bool> {
        if self.containers.is_empty() && self.images.is_empty() && self.volumes.is_empty() {
            console.println("Nothing to uninstall.")?;
            return Ok(false);
        }
        if self.volumes.iter().any(|v| !v.ends_with("-local")) {
            console.println(
                "Warning: Docker credentials and Rust caches may also be used by Dev Containers.",
            )?;
        }
        console.println(
            "Host files are preserved. Unsaved work and container-only changes will be lost.",
        )?;
        if purge {
            console.print(
                "Permanently delete the listed resources, including volume data? Type PURGE: ",
            )?;
        } else {
            console.print("Keep persistent volumes and uninstall? [y/N] ")?;
        }
        console.flush()?;
        let mut reply = String::new();
        io::stdin().read_line(&mut reply)?;
        // Bash `read` fails at EOF without a newline, even after a partial answer.
        let answer = reply
            .strip_suffix('\n')
            .unwrap_or("")
            .trim_matches([' ', '\t']);
        let confirmed = if purge {
            answer == "PURGE"
        } else {
            matches!(answer, "y" | "Y" | "yes")
        };
        if !confirmed {
            console.println("Cancelled.")?;
        }
        Ok(confirmed)
    }

    /// Removes the resources previously collected in the plan.
    ///
    /// Running containers are stopped before removal. An image is removed only
    /// if no remaining container uses its image ID and the tag still points to
    /// the same ID; otherwise it is kept with an explanation. A failed image or
    /// volume removal does not stop attempts to remove the remaining selected
    /// resources. The final error reports that at least one removal failed.
    ///
    /// # Errors
    ///
    /// Returns an error if a required Docker inspect/list query fails or if
    /// any selected image or volume could not be removed.
    fn remove(self, console: &mut Console) -> Result<()> {
        for id in self.containers {
            if query(&[
                "container",
                "inspect",
                "--format",
                "{{.State.Running}}",
                &id,
            ])? == "true"
            {
                quiet(&["stop", &id])?;
            }
            crate::docker::remove_container(&id, false)?;
        }
        let mut failed = false;
        for (image, id) in self.images {
            let users = query(&[
                "container",
                "ls",
                "-aq",
                "--filter",
                &format!("ancestor={id}"),
            ])?;
            if !users.is_empty()
                || query(&["image", "inspect", "--format", "{{.Id}}", &image])
                    .as_ref()
                    .ok()
                    != Some(&id)
            {
                console.println(format_args!("Keeping {image}: in use or tag changed."))?;
            } else {
                failed |= run(&mut docker(&["image", "rm", &image])).is_err();
            }
        }
        for volume in self.volumes {
            failed |= run(&mut docker(&["volume", "rm", volume])).is_err();
        }
        ensure!(
            !failed,
            "Some resources could not be removed. Check the Docker errors above."
        );
        console.println("Uninstall complete.")?;
        Ok(())
    }
}

/// Runs the complete uninstall flow for a selected profile or all profiles.
///
/// `profile` is the requested profile. `all` selects IDE, Rust and Notes
/// together, and `purge` additionally selects existing named volumes. The
/// caller has already acquired the mutation lock. The plan is fully displayed
/// before the prompt; if the answer cancels, no Docker resource is changed.
///
/// # Errors
///
/// Returns an error while inspecting resources, reading confirmation, or
/// removing a selected resource.
pub(crate) fn uninstall(
    profile: Profile,
    all: bool,
    purge: bool,
    console: &mut Console,
) -> Result<()> {
    let existing = if purge {
        query(&["volume", "ls", "-q"])?
    } else {
        String::new()
    };
    let mut plan = Plan::default();
    for candidate in [Profile::Ide, Profile::Rust, Profile::Note] {
        if all || profile == candidate {
            plan.collect(candidate, &existing, console)?;
        }
    }
    if plan.confirmed(purge, console)? {
        plan.remove(console)?;
    }
    Ok(())
}
