//! Read-only diagnostics and exposure reporting for BusyGo profiles.
//!
//! `doctor` never prompts, never writes host files and never acquires the
//! mutation lock. Docker probes capture their own output so a daemon error
//! becomes a finding in the report instead of aborting the command. Secret
//! files are only opened for readability checks; their contents are never read
//! or displayed.

use std::env;
use std::fmt::{Display, Write as _};
use std::fs::{self, File};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;

use crate::args::Profile;
use crate::config::{Config, validate_path};
use crate::docker::docker;
use crate::json::push_string;

/// An exit status whose diagnostic has already been printed in the report.
#[derive(Debug)]
pub(crate) struct Exit(pub ExitCode);

impl Display for Exit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("doctor reported errors")
    }
}

/// Severity of one diagnostic check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Severity {
    Ok,
    Info,
    Warning,
    Error,
}

impl Severity {
    /// Returns the JSON value for this severity.
    fn json(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    /// Returns the short human marker printed in brackets.
    fn marker(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Info => "info",
            Self::Warning => "warn",
            Self::Error => "error",
        }
    }
}

/// One diagnostic check, optionally tied to a profile.
#[derive(Debug, Eq, PartialEq)]
struct Check {
    id: &'static str,
    profile: Option<Profile>,
    severity: Severity,
    message: String,
}

impl Check {
    /// Builds a check with the given identity, severity and message.
    fn new(
        id: &'static str,
        profile: Option<Profile>,
        severity: Severity,
        message: String,
    ) -> Self {
        Self {
            id,
            profile,
            severity,
            message,
        }
    }
}

/// Effective exposure flags for one profile.
#[derive(Debug, Eq, PartialEq)]
struct Exposure {
    profile: Profile,
    docker_socket: bool,
    host_share: bool,
    ssh_agent: bool,
    ai_credentials: bool,
}

/// Collected findings and exposures for one invocation.
#[derive(Debug, Eq, PartialEq)]
struct Report {
    checks: Vec<Check>,
    exposures: Vec<Exposure>,
}

impl Report {
    /// Returns whether any check failed with error severity.
    fn has_errors(&self) -> bool {
        self.checks
            .iter()
            .any(|check| check.severity == Severity::Error)
    }
}

/// Runs `busygo doctor`, printing the report and returning exit status 1 when
/// any check has error severity.
///
/// # Errors
///
/// Returns [`Exit`] after printing a report that contains at least one error,
/// so the process exits with status 1 without an extra `Error:` line.
pub(crate) fn run(home: &Path, profile: Profile, json: bool, all: bool) -> Result<()> {
    let profiles: Vec<Profile> = if all {
        vec![Profile::Ide, Profile::Rust, Profile::Note]
    } else {
        vec![profile]
    };
    let report = collect(home, &profiles);
    if json {
        println!("{}", render_json(&report));
    } else {
        print!("{}", render_human(&report, &profiles));
    }
    if report.has_errors() {
        return Err(anyhow::Error::msg(Exit(ExitCode::FAILURE)));
    }
    Ok(())
}

/// Collects global checks and every requested profile's checks and exposure.
fn collect(home: &Path, profiles: &[Profile]) -> Report {
    let mut checks = Vec::new();
    let server_platform = check_docker(&mut checks);
    let config = match Config::load(home) {
        Ok(config) => {
            checks.push(Check::new(
                "config",
                None,
                Severity::Ok,
                format!("Configuration loaded: {}", config.file.display()),
            ));
            Some(config)
        }
        Err(error) => {
            checks.push(Check::new(
                "config",
                None,
                Severity::Error,
                format!("Configuration is invalid: {error}"),
            ));
            None
        }
    };
    let ssh_available = check_ssh_agent(&mut checks);
    let mut exposures = Vec::new();
    let Some(config) = config else {
        return Report { checks, exposures };
    };
    for &profile in profiles {
        match profile {
            Profile::Ide | Profile::Rust => {
                let workspace = if profile == Profile::Rust {
                    config
                        .get("DEVBOX_RUST_WORKSPACE")
                        .unwrap_or_else(|| config.workspace())
                } else {
                    config.workspace()
                };
                checks.push(check_directory(
                    "workspace",
                    "Workspace",
                    profile,
                    &workspace,
                ));
                checks.push(check_directory(
                    "share",
                    "Host share",
                    profile,
                    &config.share(),
                ));
                checks.push(check_env_file(profile, &config.env_file()));
                checks.push(check_docker_socket(profile));
                checks.push(check_image(profile, server_platform.as_deref()));
            }
            Profile::Note => {
                match config.get("DEVBOX_NOTES_WORKSPACE") {
                    Some(path) => checks.push(check_directory(
                        "notes-workspace",
                        "Notes workspace",
                        profile,
                        &path,
                    )),
                    None => checks.push(Check::new(
                        "notes-workspace",
                        Some(profile),
                        Severity::Info,
                        "Notes workspace is not configured; first start will prompt.".into(),
                    )),
                }
                checks.push(check_image(profile, server_platform.as_deref()));
            }
        }
        exposures.push(Exposure {
            profile,
            docker_socket: profile != Profile::Note,
            host_share: profile != Profile::Note,
            ssh_agent: profile != Profile::Note && ssh_available,
            ai_credentials: profile != Profile::Note && env_file_ready(&config.env_file()),
        });
    }
    Report { checks, exposures }
}

/// Runs a Docker probe and returns trimmed stdout or a readable error message.
fn probe(args: &[&str]) -> std::result::Result<String, String> {
    let output = docker(args)
        .output()
        .map_err(|error| format!("cannot run docker: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("docker exited with {}", output.status)
        } else {
            stderr
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Checks that the Docker CLI can reach a daemon and returns its platform.
fn check_docker(checks: &mut Vec<Check>) -> Option<String> {
    match probe(&["version", "--format", "{{.Server.Os}}/{{.Server.Arch}}"]) {
        Ok(platform)
            if !platform.is_empty()
                && platform.contains('/')
                && !platform.chars().any(char::is_whitespace) =>
        {
            checks.push(Check::new(
                "docker",
                None,
                Severity::Ok,
                format!("Docker server reachable ({platform})."),
            ));
            Some(platform)
        }
        Ok(platform) => {
            checks.push(Check::new(
                "docker",
                None,
                Severity::Error,
                format!("Docker returned an unexpected platform: {platform}"),
            ));
            None
        }
        Err(error) => {
            checks.push(Check::new(
                "docker",
                None,
                Severity::Error,
                format!("Docker server is unavailable: {error}"),
            ));
            None
        }
    }
}

/// Reports SSH agent forwarding availability and returns whether it is usable.
#[cfg(target_os = "macos")]
fn check_ssh_agent(checks: &mut Vec<Check>) -> bool {
    match env::var("DEVBOX_SSH_AGENT").as_deref() {
        Ok("1") => {
            checks.push(Check::new(
                "ssh-agent",
                None,
                Severity::Ok,
                "SSH agent forwarding uses Docker Desktop's socket.".into(),
            ));
            true
        }
        Ok("relay") => {
            checks.push(Check::new(
                "ssh-agent",
                None,
                Severity::Ok,
                "SSH agent forwarding uses the TCP relay.".into(),
            ));
            true
        }
        _ => {
            checks.push(Check::new(
                "ssh-agent",
                None,
                Severity::Info,
                "SSH agent forwarding is disabled.".into(),
            ));
            false
        }
    }
}

/// Reports SSH agent forwarding availability and returns whether it is usable.
#[cfg(not(target_os = "macos"))]
fn check_ssh_agent(checks: &mut Vec<Check>) -> bool {
    let Some(socket) = env::var_os("SSH_AUTH_SOCK").filter(|value| !value.is_empty()) else {
        checks.push(Check::new(
            "ssh-agent",
            None,
            Severity::Info,
            "SSH_AUTH_SOCK is not set; SSH agent forwarding is disabled.".into(),
        ));
        return false;
    };
    let path = Path::new(&socket);
    if path
        .metadata()
        .is_ok_and(|metadata| metadata.file_type().is_socket())
    {
        checks.push(Check::new(
            "ssh-agent",
            None,
            Severity::Ok,
            format!("SSH agent socket available: {}", path.display()),
        ));
        true
    } else {
        checks.push(Check::new(
            "ssh-agent",
            None,
            Severity::Warning,
            format!("SSH agent socket not found: {}", path.display()),
        ));
        false
    }
}

/// Checks that a host directory is usable without creating or modifying it.
fn check_directory(id: &'static str, label: &str, profile: Profile, path: &Path) -> Check {
    if validate_path(path).is_err() {
        return Check::new(
            id,
            Some(profile),
            Severity::Error,
            format!("{label} path is invalid: {}", path.display()),
        );
    }
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Check::new(
                id,
                Some(profile),
                Severity::Warning,
                format!("{label} directory does not exist: {}", path.display()),
            );
        }
        Err(error) => {
            return Check::new(
                id,
                Some(profile),
                Severity::Error,
                format!("{label} cannot be inspected ({error}): {}", path.display()),
            );
        }
    };
    if !metadata.is_dir() {
        return Check::new(
            id,
            Some(profile),
            Severity::Error,
            format!("{label} path is not a directory: {}", path.display()),
        );
    }
    if let Err(error) = fs::read_dir(path) {
        return Check::new(
            id,
            Some(profile),
            Severity::Error,
            format!(
                "{label} directory is not readable ({error}): {}",
                path.display()
            ),
        );
    }
    if metadata.permissions().mode() & 0o222 == 0 {
        return Check::new(
            id,
            Some(profile),
            Severity::Warning,
            format!("{label} directory is not writable: {}", path.display()),
        );
    }
    Check::new(
        id,
        Some(profile),
        Severity::Ok,
        format!("{label} directory is ready: {}", path.display()),
    )
}

/// Checks the optional AI environment file without reading its contents.
fn check_env_file(profile: Profile, path: &Path) -> Check {
    if validate_path(path).is_err() {
        return Check::new(
            "env-file",
            Some(profile),
            Severity::Error,
            format!("Environment file path is invalid: {}", path.display()),
        );
    }
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Check::new(
                "env-file",
                Some(profile),
                Severity::Warning,
                format!("Environment file not found: {}", path.display()),
            );
        }
        Err(error) => {
            return Check::new(
                "env-file",
                Some(profile),
                Severity::Error,
                format!(
                    "Environment file cannot be inspected ({error}): {}",
                    path.display()
                ),
            );
        }
    };
    if !metadata.is_file() {
        return Check::new(
            "env-file",
            Some(profile),
            Severity::Error,
            format!("Environment file is not a file: {}", path.display()),
        );
    }
    if File::open(path).is_err() {
        return Check::new(
            "env-file",
            Some(profile),
            Severity::Error,
            format!("Environment file is not readable: {}", path.display()),
        );
    }
    let mode = metadata.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Check::new(
            "env-file",
            Some(profile),
            Severity::Warning,
            format!(
                "Environment file permissions are too open ({mode:04o}): {}",
                path.display()
            ),
        );
    }
    Check::new(
        "env-file",
        Some(profile),
        Severity::Ok,
        format!("Environment file is ready: {}", path.display()),
    )
}

/// Returns whether the environment file exists, is readable and stays private.
fn env_file_ready(path: &Path) -> bool {
    validate_path(path).is_ok()
        && fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
        && File::open(path).is_ok()
}

/// Checks whether the host Docker socket is a socket before it gets mounted.
fn check_docker_socket(profile: Profile) -> Check {
    let path = "/var/run/docker.sock";
    match fs::metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() => Check::new(
            "docker-socket",
            Some(profile),
            Severity::Ok,
            format!("Docker socket available: {path}"),
        ),
        Ok(_) => Check::new(
            "docker-socket",
            Some(profile),
            Severity::Warning,
            format!("Docker socket path is not a socket: {path}"),
        ),
        Err(_) => Check::new(
            "docker-socket",
            Some(profile),
            Severity::Warning,
            format!("Docker socket not found: {path}"),
        ),
    }
}

/// Checks that the effective profile image exists locally and matches the server.
fn check_image(profile: Profile, server_platform: Option<&str>) -> Check {
    let Some(server_platform) = server_platform else {
        return Check::new(
            "image-architecture",
            Some(profile),
            Severity::Info,
            "Image architecture not checked because Docker is unavailable.".into(),
        );
    };
    let name = profile.name();
    let filter = format!("name=^/{name}$");
    let image = match probe(&[
        "container",
        "ls",
        "-a",
        "--filter",
        &filter,
        "--format",
        "{{.Image}}",
    ]) {
        Ok(output) if !output.is_empty() => output,
        _ => profile.image(),
    };
    match probe(&[
        "image",
        "inspect",
        "--format",
        "{{.Os}}/{{.Architecture}}",
        &image,
    ]) {
        Ok(platform) if platform == server_platform => Check::new(
            "image-architecture",
            Some(profile),
            Severity::Ok,
            format!("Image {image} matches server platform {server_platform}."),
        ),
        Ok(platform) => Check::new(
            "image-architecture",
            Some(profile),
            Severity::Error,
            format!(
                "Image {image} targets {platform}, but the Docker server runs {server_platform}."
            ),
        ),
        Err(_) => Check::new(
            "image-architecture",
            Some(profile),
            Severity::Info,
            format!("Image {image} is not available locally; start will pull it."),
        ),
    }
}

/// Returns the human section heading for a profile.
fn heading(profile: Profile) -> &'static str {
    match profile {
        Profile::Ide => "IDE",
        Profile::Rust => "Rust",
        Profile::Note => "Notes",
    }
}

/// Renders the versioned JSON report.
fn render_json(report: &Report) -> String {
    let mut out = String::from("{\"version\":1,\"checks\":[");
    for (index, check) in report.checks.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"id\":");
        push_string(&mut out, check.id);
        out.push_str(",\"profile\":");
        match check.profile {
            Some(profile) => push_string(&mut out, profile.label()),
            None => out.push_str("null"),
        }
        out.push_str(",\"status\":");
        push_string(&mut out, check.severity.json());
        out.push_str(",\"message\":");
        push_string(&mut out, &check.message);
        out.push('}');
    }
    out.push_str("],\"exposures\":[");
    for (index, exposure) in report.exposures.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"profile\":");
        push_string(&mut out, exposure.profile.label());
        for (name, value) in [
            ("docker_socket", exposure.docker_socket),
            ("host_share", exposure.host_share),
            ("ssh_agent", exposure.ssh_agent),
            ("ai_credentials", exposure.ai_credentials),
        ] {
            out.push(',');
            push_string(&mut out, name);
            out.push(':');
            out.push_str(if value { "true" } else { "false" });
        }
        out.push('}');
    }
    out.push_str("]}");
    out
}

/// Renders the grouped human report.
fn render_human(report: &Report, profiles: &[Profile]) -> String {
    let mut out = String::from("Global:\n");
    for check in report.checks.iter().filter(|check| check.profile.is_none()) {
        push_check(&mut out, check);
    }
    for &profile in profiles {
        let mut section = String::new();
        for check in report
            .checks
            .iter()
            .filter(|check| check.profile == Some(profile))
        {
            push_check(&mut section, check);
        }
        if !section.is_empty() {
            out.push('\n');
            writeln!(out, "{} ({}):", heading(profile), profile.name())
                .expect("writing to a String cannot fail");
            out.push_str(&section);
        }
    }
    if !report.exposures.is_empty() {
        out.push_str("\nExposures:\n");
        for exposure in &report.exposures {
            let mut parts = Vec::new();
            if exposure.docker_socket {
                parts.push("docker socket");
            }
            if exposure.host_share {
                parts.push("host share");
            }
            if exposure.ssh_agent {
                parts.push("SSH agent");
            }
            if exposure.ai_credentials {
                parts.push("AI credentials");
            }
            let text = if parts.is_empty() {
                "none".to_owned()
            } else {
                parts.join(", ")
            };
            writeln!(out, "  {}: {text}", exposure.profile.label())
                .expect("writing to a String cannot fail");
        }
    }
    out
}

/// Appends one human check line.
fn push_check(out: &mut String, check: &Check) {
    writeln!(
        out,
        "  [{}] {}: {}",
        check.severity.marker(),
        check.id,
        check.message
    )
    .expect("writing to a String cannot fail");
}

#[cfg(test)]
mod tests {
    use super::{Check, Exposure, Report, Severity, render_human, render_json};
    use crate::args::Profile;

    /// Builds a small report covering severities and exposures.
    fn sample() -> Report {
        Report {
            checks: vec![
                Check::new(
                    "docker",
                    None,
                    Severity::Ok,
                    "Docker server reachable (linux/amd64).".into(),
                ),
                Check::new(
                    "workspace",
                    Some(Profile::Ide),
                    Severity::Warning,
                    "Workspace directory does not exist: /tmp/missing".into(),
                ),
            ],
            exposures: vec![
                Exposure {
                    profile: Profile::Ide,
                    docker_socket: true,
                    host_share: true,
                    ssh_agent: false,
                    ai_credentials: true,
                },
                Exposure {
                    profile: Profile::Note,
                    docker_socket: false,
                    host_share: false,
                    ssh_agent: false,
                    ai_credentials: false,
                },
            ],
        }
    }

    /// Checks the JSON report shape for checks and exposures.
    #[test]
    fn renders_json_report() {
        assert_eq!(
            render_json(&sample()),
            r#"{"version":1,"checks":[{"id":"docker","profile":null,"status":"ok","message":"Docker server reachable (linux/amd64)."},{"id":"workspace","profile":"ide","status":"warning","message":"Workspace directory does not exist: /tmp/missing"}],"exposures":[{"profile":"ide","docker_socket":true,"host_share":true,"ssh_agent":false,"ai_credentials":true},{"profile":"note","docker_socket":false,"host_share":false,"ssh_agent":false,"ai_credentials":false}]}"#
        );
    }

    /// Checks the grouped human output and exposure summary.
    #[test]
    fn renders_human_report() {
        assert_eq!(
            render_human(&sample(), &[Profile::Ide, Profile::Note]),
            "Global:\n  [ok] docker: Docker server reachable (linux/amd64).\n\n\
             IDE (devbox):\n  [warn] workspace: Workspace directory does not exist: /tmp/missing\n\n\
             Exposures:\n  ide: docker socket, host share, AI credentials\n  note: none\n"
        );
    }

    /// Checks that only error findings fail the command.
    #[test]
    fn only_errors_fail_the_report() {
        assert!(!sample().has_errors());
        let mut report = sample();
        report
            .checks
            .push(Check::new("config", None, Severity::Error, "broken".into()));
        assert!(report.has_errors());
    }
}
