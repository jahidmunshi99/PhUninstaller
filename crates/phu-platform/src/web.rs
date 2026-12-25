//! The one way to the internet: the `curl` that comes with the system. So PhUninstaller needs no
//! network code of its own, and the system keeps the encryption up to date.

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use crate::process::run;

/// For the slowest answer, the whole list of Homebrew.
const SECONDS: u64 = 60;
/// Homebrew's list has about 15 million bytes.
const MOST_BYTES: &str = "100000000";

/// Reads a text. Only `https` is used, also if the server sends us somewhere else.
///
/// # Errors
///
/// `NotFound` if the server says so, and others if there is no answer.
pub fn fetch(address: &str) -> io::Result<String> {
    if !address.starts_with("https://") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not https"));
    }
    let seconds = SECONDS.to_string();
    let mut args = vec![
        // Must be the first. It leaves out the user's own settings for curl.
        "-q",
        "--silent",
        "--location",
        "--globoff",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-redirs",
        "10",
        "--max-time",
        &seconds,
        "--max-filesize",
        MOST_BYTES,
        // Says nothing about the user.
        "--user-agent",
        "PhUninstaller",
        "--write-out",
        "%{stderr}%{http_code}",
    ];
    // The curl of Windows does not know this one everywhere.
    if cfg!(target_os = "macos") {
        args.push("--compressed");
    }
    args.extend(["--url", address]);
    let answer = run(&program()?, args, Duration::from_secs(SECONDS + 5))?;
    read(answer.status.success(), &answer.stderr, answer.stdout)
}

fn read(is_done: bool, code: &str, text: String) -> io::Result<String> {
    match code.trim() {
        "200" if is_done => Ok(text),
        "404" => Err(io::ErrorKind::NotFound.into()),
        // No address here: a log file may be sent to somebody.
        code => Err(io::Error::other(format!("the server answered {code}"))),
    }
}

fn program() -> io::Result<String> {
    if !cfg!(windows) {
        return Ok("/usr/bin/curl".into());
    }
    let windows = std::env::var_os("SystemRoot")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no SystemRoot"))?;
    let path = PathBuf::from(windows).join("System32").join("curl.exe");
    path.into_os_string()
        .into_string()
        .map_err(|_| io::Error::other("SystemRoot has a strange name"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_answer_counts() {
        assert_eq!(read(true, "200", "x".into()).unwrap(), "x");
        let error = |is_done, code| read(is_done, code, "x".into()).unwrap_err().kind();
        assert_eq!(error(true, "404"), io::ErrorKind::NotFound);
        // The text was cut off, there was no answer, the server is busy.
        for (is_done, code) in [(false, "200"), (false, "000"), (true, "503"), (true, "")] {
            assert_eq!(error(is_done, code), io::ErrorKind::Other);
        }
    }

    #[test]
    fn other_kinds_of_addresses_are_refused() {
        for address in ["http://example.com", "file:///etc/passwd", "-o", ""] {
            assert_eq!(
                fetch(address).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
    }
}
