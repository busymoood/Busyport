//! One deadline covers stdin, all Git commands and the provider, including blocked pipes.
use anyhow::{Result, bail, ensure};
use nix::{
    sys::signal::{Signal, killpg},
    unistd::{AccessFlags, Pid, access},
};
use signal_hook::{
    consts::{SIGINT, SIGTERM},
    flag,
};
use std::{
    env,
    io::{self, Read, Write},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

pub fn cancellation() -> Result<Arc<AtomicBool>> {
    let cancelled = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        flag::register(signal, cancelled.clone())?;
    }
    Ok(cancelled)
}

pub fn executable(name: &str) -> Result<PathBuf> {
    // Never pick a tool from a relative or empty workspace PATH entry.
    let path = env::var_os("PATH").unwrap_or_else(|| "/bin:/usr/bin".into());
    for dir in env::split_paths(&path).filter(|dir| dir.is_absolute()) {
        let file = dir.join(name);
        if file.is_file() && access(&file, AccessFlags::X_OK).is_ok() {
            return Ok(file);
        }
    }
    bail!("{name} is not installed or is not on PATH.")
}

pub fn check_size(data: &[u8], limit: u64) -> Result<()> {
    ensure!(
        data.len() as u64 <= limit,
        "Context exceeds the {limit}-byte limit. Use a smaller selection, diff or Git range."
    );
    Ok(())
}

fn read(mut stream: impl Read, limit: Option<u64>) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    if let Some(limit) = limit {
        stream.take(limit + 1).read_to_end(&mut data)?;
        check_size(&data, limit)?;
    } else {
        stream.read_to_end(&mut data)?;
    }
    Ok(data)
}

// Drain each pipe concurrently: the child may fill stdout before consuming stdin.
fn worker<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> mpsc::Receiver<Result<T>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(task());
    });
    rx
}

pub struct Deadline<'a> {
    cancelled: &'a AtomicBool,
    seconds: u64,
    end: Instant,
}

impl<'a> Deadline<'a> {
    pub fn new(cancelled: &'a AtomicBool, seconds: u64) -> Result<Self> {
        let end = Instant::now()
            .checked_add(Duration::from_secs(seconds))
            .ok_or_else(|| anyhow::anyhow!("Timeout exceeds the supported range."))?;
        Ok(Self {
            cancelled,
            seconds,
            end,
        })
    }
    fn remaining(&self) -> Result<Duration> {
        ensure!(!self.cancelled.load(Ordering::Relaxed), "cancelled.");
        let left = self.end.saturating_duration_since(Instant::now());
        ensure!(
            !left.is_zero(),
            "AI action timed out after {} seconds.",
            self.seconds
        );
        Ok(left)
    }
    fn receive<T>(&self, rx: mpsc::Receiver<Result<T>>) -> Result<T> {
        loop {
            match rx.recv_timeout(self.remaining()?.min(Duration::from_millis(20))) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Disconnected) => bail!("I/O worker stopped."),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
    pub fn stdin(&self, limit: u64) -> Result<Vec<u8>> {
        self.receive(worker(move || read(io::stdin(), Some(limit))))
    }
    pub fn run(
        &self,
        cmd: &mut Command,
        input: Option<Vec<u8>>,
        limit: Option<u64>,
    ) -> Result<Output> {
        self.remaining()?;
        let mut child = cmd
            .process_group(0)
            .stdout(Stdio::piped())
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stderr(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .spawn()?;
        let result = self.communicate(&mut child, input, limit);
        if result.is_err() {
            // The unreaped group leader still owns this PID, even if a descendant holds a pipe open.
            if let Ok(pid) = i32::try_from(child.id()) {
                let _ = killpg(Pid::from_raw(pid), Signal::SIGKILL);
            }
            let _ = child.wait();
        }
        result
    }
    fn communicate(
        &self,
        child: &mut Child,
        input: Option<Vec<u8>>,
        limit: Option<u64>,
    ) -> Result<Output> {
        let out = child.stdout.take().expect("stdout is piped");
        let stdout = worker(move || read(out, limit));
        let stderr = child
            .stderr
            .take()
            .map(|stream| worker(move || read(stream, None)));
        let writer = child.stdin.take().zip(input).map(|(mut stream, data)| {
            worker(move || match stream.write_all(&data) {
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                result => Ok(result?),
            })
        });
        let stdout = self.receive(stdout)?;
        let stderr = stderr
            .map(|rx| self.receive(rx))
            .transpose()?
            .unwrap_or_default();
        if let Some(rx) = writer {
            self.receive(rx)?;
        }
        loop {
            let remaining = self.remaining()?;
            if let Some(status) = child.try_wait()? {
                return Ok(Output {
                    status,
                    stdout,
                    stderr,
                });
            }
            thread::sleep(remaining.min(Duration::from_millis(2)));
        }
    }
}
