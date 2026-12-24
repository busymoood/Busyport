//! Container status rendering in human and machine-readable forms.
//!
//! `status` never changes Docker resources or acquires the mutation lock. The
//! default output keeps the Docker table already used by the CLI; `--json`
//! emits one compact object whose `version` field lets consumers follow future
//! schema additions.

use std::fmt::Write as _;

use anyhow::{Result, bail};

use crate::args::Profile;
use crate::docker::{docker, query, run as docker_run};

/// Fields requested from Docker for the JSON representation.
///
/// The template is a single tab-separated line so one `docker container ls`
/// call is enough to render the status.
const JSON_FORMAT: &str = "{{.State}}\t{{.Image}}\t{{.Status}}";

/// State of one profile's container as reported by `status`.
#[derive(Debug, Eq, PartialEq)]
enum State {
    /// No container exists for the profile.
    Absent,
    /// A container exists; fields hold Docker's raw values.
    Present {
        /// Docker state such as `running`, `exited` or `created`.
        state: String,
        /// Image reference stored on the container.
        image: String,
        /// Human-readable status line such as `Up 5 minutes`.
        status: String,
    },
}

/// Prints the status of `profile` as a table or, with `json`, as JSON.
///
/// With `all`, the IDE, Rust and Notes profiles are reported in that order as
/// either one JSON object or three labelled table sections.
///
/// # Errors
///
/// Returns an error if Docker cannot be queried, exits unsuccessfully, or
/// returns malformed status output in JSON mode. JSON output is only printed
/// after every requested profile has been collected.
pub(crate) fn run(profile: Profile, json: bool, all: bool) -> Result<()> {
    if json {
        show_json(profile, all)
    } else if all {
        for (index, profile) in [Profile::Ide, Profile::Rust, Profile::Note]
            .into_iter()
            .enumerate()
        {
            if index > 0 {
                println!();
            }
            println!("{}:", heading(profile));
            show_table(profile)?;
        }
        Ok(())
    } else {
        show_table(profile)
    }
}

/// Returns the labelled section heading used by `status --all`.
fn heading(profile: Profile) -> &'static str {
    match profile {
        Profile::Ide => "IDE",
        Profile::Rust => "Rust",
        Profile::Note => "Notes",
    }
}

/// Prints the preserved human-readable status output.
fn show_table(profile: Profile) -> Result<()> {
    let name = profile.name();
    let filter = format!("name=^/{name}$");
    let id = query(&["container", "ls", "-aq", "--filter", &filter])?;
    if id.is_empty() {
        println!("No {name} container found.");
        return Ok(());
    }
    docker_run(&mut docker(&[
        "container",
        "ls",
        "-a",
        "--filter",
        &filter,
        "--format",
        r"table {{.Names}}\t{{.Image}}\t{{.Status}}",
    ]))
}

/// Queries the requested profiles and prints one JSON status object.
fn show_json(profile: Profile, all: bool) -> Result<()> {
    let profiles: Vec<Profile> = if all {
        vec![Profile::Ide, Profile::Rust, Profile::Note]
    } else {
        vec![profile]
    };
    let mut statuses = Vec::with_capacity(profiles.len());
    for profile in profiles {
        statuses.push((profile, query_state(profile)?));
    }
    println!("{}", render_json(&statuses));
    Ok(())
}

/// Queries one profile's container state with a single Docker call.
fn query_state(profile: Profile) -> Result<State> {
    let name = profile.name();
    let filter = format!("name=^/{name}$");
    let output = query(&[
        "container",
        "ls",
        "-a",
        "--filter",
        &filter,
        "--format",
        JSON_FORMAT,
    ])?;
    if output.is_empty() {
        return Ok(State::Absent);
    }
    let mut fields = output.splitn(3, '\t');
    let (Some(state), Some(image), Some(status)) = (fields.next(), fields.next(), fields.next())
    else {
        bail!("unexpected Docker status output for {name}.");
    };
    Ok(State::Present {
        state: state.to_owned(),
        image: image.to_owned(),
        status: status.to_owned(),
    })
}

/// Renders the versioned JSON object for the collected profiles.
fn render_json(statuses: &[(Profile, State)]) -> String {
    let mut out = String::from("{\"version\":1,\"profiles\":[");
    for (index, (profile, state)) in statuses.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"profile\":");
        push_json_string(&mut out, profile.label());
        out.push_str(",\"container\":");
        push_json_string(&mut out, profile.name());
        out.push_str(",\"state\":");
        match state {
            State::Absent => out.push_str("\"absent\",\"image\":null,\"status\":null"),
            State::Present {
                state,
                image,
                status,
            } => {
                push_json_string(&mut out, state);
                out.push_str(",\"image\":");
                push_json_string(&mut out, image);
                out.push_str(",\"status\":");
                push_json_string(&mut out, status);
            }
        }
        out.push('}');
    }
    out.push_str("]}");
    out
}

/// Appends a JSON string literal, escaping quotes, backslashes and controls.
fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c <= '\u{1f}' => {
                write!(out, "\\u{:04x}", c as u32).expect("writing to a String cannot fail");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::{State, push_json_string, render_json};
    use crate::args::Profile;

    /// Checks JSON string escaping for quotes, backslashes and control bytes.
    #[test]
    fn escapes_json_string_values() {
        let mut out = String::new();
        push_json_string(&mut out, "a\"b\\c\n\r\t\u{1}é");
        assert_eq!(out, r#""a\"b\\c\n\r\t\u0001é""#);
    }

    /// Checks the JSON object emitted for a missing container.
    #[test]
    fn renders_absent_profile() {
        assert_eq!(
            render_json(&[(Profile::Note, State::Absent)]),
            r#"{"version":1,"profiles":[{"profile":"note","container":"devbox-note","state":"absent","image":null,"status":null}]}"#
        );
    }

    /// Checks the JSON object emitted for a running container.
    #[test]
    fn renders_present_profile() {
        let state = State::Present {
            state: "running".into(),
            image: "ghcr.io/busymoood/docker-ide:latest".into(),
            status: "Up 5 minutes".into(),
        };
        assert_eq!(
            render_json(&[(Profile::Rust, state)]),
            r#"{"version":1,"profiles":[{"profile":"rust","container":"devbox-rust","state":"running","image":"ghcr.io/busymoood/docker-ide:latest","status":"Up 5 minutes"}]}"#
        );
    }

    /// Checks that `--all` renders every profile in fixed order.
    #[test]
    fn renders_all_profiles_in_order() {
        let running = State::Present {
            state: "running".into(),
            image: "ghcr.io/busymoood/docker-ide:latest".into(),
            status: "Up 5 minutes".into(),
        };
        assert_eq!(
            render_json(&[
                (Profile::Ide, running),
                (Profile::Rust, State::Absent),
                (Profile::Note, State::Absent),
            ]),
            r#"{"version":1,"profiles":[{"profile":"ide","container":"devbox","state":"running","image":"ghcr.io/busymoood/docker-ide:latest","status":"Up 5 minutes"},{"profile":"rust","container":"devbox-rust","state":"absent","image":null,"status":null},{"profile":"note","container":"devbox-note","state":"absent","image":null,"status":null}]}"#
        );
    }
}
