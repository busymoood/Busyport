//! Exit statuses for commands whose diagnostic has already been printed.
//!
//! Normal errors bubble up as [`anyhow::Error`] and are printed once by `main`
//! as `Error: ...`. Docker failures and `doctor` reports have already written
//! their own diagnostic, so they carry only the process status through this
//! type instead of producing a second message.

use std::fmt::Display;
use std::process::ExitCode;

/// A process exit status whose diagnostic has already been printed.
#[derive(Debug)]
pub(crate) struct Exit(pub ExitCode);

impl Exit {
    /// Returns the generic silent failure status (1).
    pub(crate) fn failure() -> Self {
        Self(ExitCode::FAILURE)
    }
}

impl Display for Exit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("command reported its error")
    }
}
