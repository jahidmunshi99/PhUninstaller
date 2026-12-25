//! The one way to run a program of the system: with a list of arguments, a time limit, and its
//! output kept. There is no shell in between.
#![cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]

use std::ffi::OsStr;
use std::io::{self, Read};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// What a program answered.
#[derive(Debug)]
pub struct Output {
    /// How it ended.
    pub status: ExitStatus,
    /// What it wrote as its answer.
    pub stdout: String,
    /// What it wrote as messages.
    pub stderr: String,
}

/// Runs a program and waits for it.
///
/// # Errors
///
/// If it cannot be started, or if it is not done in time. Then it is stopped.
pub fn run<A: AsRef<OsStr>>(
    program: &str,
    args: impl IntoIterator<Item = A>,
    limit: Duration,
) -> io::Result<Output> {
    let mut command = Command::new(program);
    // Without this a black window would flash.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command
        .args(args)
        // The answers are read by a program, so they must not be translated.
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Both are read at the same time, or a program that writes a lot would wait forever.
    let stdout = read_all(child.stdout.take());
    let stderr = read_all(child.stderr.take());
    let end = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= end {
            child.kill()?;
            child.wait()?;
            return Err(io::Error::new(io::ErrorKind::TimedOut, program));
        }
        thread::sleep(Duration::from_millis(5));
    };
    Ok(Output {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

fn read_all(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            // What was read before an error is still useful.
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const LIMIT: Duration = Duration::from_secs(10);

    #[test]
    fn arguments_are_not_read_by_a_shell() {
        let output = run("/bin/echo", ["$HOME; ls", "\"x\""], LIMIT).unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, "$HOME; ls \"x\"\n");
    }

    #[test]
    fn a_program_that_takes_too_long_is_stopped() {
        let start = Instant::now();
        let error = run("/bin/sleep", ["30"], Duration::from_millis(50)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < LIMIT);
    }

    #[test]
    fn a_missing_program_is_an_error() {
        assert!(run("/no/such/program", [""; 0], LIMIT).is_err());
    }
}
