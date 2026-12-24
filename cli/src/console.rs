//! Single owner of the CLI's stdout and stderr message channels.
//!
//! Commands write user-facing text through [`Console`] instead of calling
//! `print!` directly. The standard streams keep their existing roles: results,
//! plans and prompts that were written to stdout stay there, while warnings
//! and errors go to stderr. Tests can supply buffers to inspect both channels
//! without touching the process streams.

use std::fmt::Display;
use std::io::{self, Write};

/// Wrapper around the CLI's output and diagnostic streams.
pub(crate) struct Console<'a> {
    out: Box<dyn Write + 'a>,
    err: Box<dyn Write + 'a>,
}

impl<'a> Console<'a> {
    /// Creates a console writing to the process's standard output and error.
    pub(crate) fn stdio() -> Self {
        Self {
            out: Box::new(io::stdout()),
            err: Box::new(io::stderr()),
        }
    }

    /// Creates a console backed by caller-provided writers for unit tests.
    #[cfg(test)]
    fn with_writers(out: &'a mut dyn Write, err: &'a mut dyn Write) -> Self {
        Self {
            out: Box::new(out),
            err: Box::new(err),
        }
    }

    /// Writes `message` followed by a newline to stdout.
    pub(crate) fn println(&mut self, message: impl Display) -> io::Result<()> {
        writeln!(self.out, "{message}")
    }

    /// Writes `message` to stdout without adding a newline.
    pub(crate) fn print(&mut self, message: impl Display) -> io::Result<()> {
        write!(self.out, "{message}")
    }

    /// Writes `message` to stderr without adding a newline.
    pub(crate) fn eprint(&mut self, message: impl Display) -> io::Result<()> {
        write!(self.err, "{message}")
    }

    /// Writes a `warning: ` diagnostic line to stderr.
    pub(crate) fn warn(&mut self, message: impl Display) -> io::Result<()> {
        writeln!(self.err, "warning: {message}")
    }

    /// Writes the top-level `Error: ` diagnostic line to stderr.
    pub(crate) fn error(&mut self, message: impl Display) -> io::Result<()> {
        writeln!(self.err, "Error: {message}")
    }

    /// Flushes both streams, typically before reading interactive input.
    pub(crate) fn flush(&mut self) -> io::Result<()> {
        self.out.flush()?;
        self.err.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::Console;

    /// Checks that messages reach the expected channel with stable prefixes.
    #[test]
    fn routes_messages_to_channels() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        {
            let mut console = Console::with_writers(&mut out, &mut err);
            console.println("result").unwrap();
            console.print("prompt: ").unwrap();
            console.eprint("question: ").unwrap();
            console.flush().unwrap();
            console.warn("careful").unwrap();
            console.error("broken").unwrap();
        }
        assert_eq!(out, b"result\nprompt: ");
        assert_eq!(err, b"question: warning: careful\nError: broken\n");
    }
}
