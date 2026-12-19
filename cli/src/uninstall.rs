use std::io::{self, Write};

use anyhow::{Context, Result, ensure};

use crate::args::Profile;
use crate::docker::{docker, query, quiet, run};
use crate::profile::REPO;

#[derive(Default)]
struct Plan {
    containers: Vec<String>,
    images: Vec<(String, String)>,
    volumes: Vec<&'static str>,
}

impl Plan {
    fn collect(&mut self, profile: Profile, existing: &str) -> Result<()> {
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
            println!("Container: {name} ({image})");
            self.containers.push(id);
            (image.to_owned(), Some(image_id.to_owned()))
        };
        let local = query(&["image", "ls", "--no-trunc", "--format", "{{.ID}}", &image])?;
        if !local.is_empty() {
            if expected.is_some_and(|id| id != local) {
                println!("Keeping {image}: the tag now points to a different image.");
            } else {
                println!("Local image: {image}");
                self.images.push((image, local));
            }
        }
        for &(volume, _) in profile.volumes() {
            if existing.lines().any(|line| line == volume) {
                println!("Delete volume: {volume}");
                self.volumes.push(volume);
            }
        }
        Ok(())
    }

    fn confirmed(&self, purge: bool) -> Result<bool> {
        if self.containers.is_empty() && self.images.is_empty() && self.volumes.is_empty() {
            println!("Nothing to uninstall.");
            return Ok(false);
        }
        if self.volumes.iter().any(|v| !v.ends_with("-local")) {
            println!(
                "Warning: Docker credentials and Rust caches may also be used by Dev Containers."
            );
        }
        println!("Host files are preserved. Unsaved work and container-only changes will be lost.");
        if purge {
            print!("Permanently delete the listed resources, including volume data? Type PURGE: ");
        } else {
            print!("Keep persistent volumes and uninstall? [y/N] ");
        }
        io::stdout().flush()?;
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
            println!("Cancelled.");
        }
        Ok(confirmed)
    }

    fn remove(self) -> Result<()> {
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
            quiet(&["rm", &id])?;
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
                println!("Keeping {image}: in use or tag changed.");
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
        println!("Uninstall complete.");
        Ok(())
    }
}

pub(crate) fn uninstall(profile: Profile, all: bool, purge: bool) -> Result<()> {
    let existing = if purge {
        query(&["volume", "ls", "-q"])?
    } else {
        String::new()
    };
    let mut plan = Plan::default();
    for candidate in [Profile::Ide, Profile::Rust, Profile::Note] {
        if all || profile == candidate {
            plan.collect(candidate, &existing)?;
        }
    }
    if plan.confirmed(purge)? {
        plan.remove()?;
    }
    Ok(())
}
