//! Runs with administrator rights and does one of a few fixed things. It gets the name of a request
//! file and the hash of its content, and nothing else. See `docs/05-SAFETY-MODEL.md`.
// No black window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use phu_core::elevated;
use phu_core::features::apps::Apps;
use phu_core::safety::text::Style;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // On macOS the app reads this. On Windows a missing answer says enough.
            println!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [request, hash] = &args[..] else {
        return Err("two arguments are needed".into());
    };
    #[cfg(target_os = "macos")]
    become_root()?;
    let platform = phu_platform::current();
    let folder = phu_platform::make_admin_folders()?;
    // The list is read again here, so that a wrong list in the request does no harm.
    let all = Apps::new(Arc::clone(&platform))
        .everything()
        .map_err(|error| error.detail)?;
    let style = if cfg!(windows) {
        Style::Windows
    } else {
        Style::Unix
    };
    elevated::run(
        &PathBuf::from(request),
        hash,
        &folder,
        &elevated::folders(&all, style),
        platform.as_ref(),
        &phu_platform::Changes,
    )?;
    Ok(())
}

/// macOS starts the helper with the rights of root but in the name of the user. Nothing that the
/// user can set, such as `HOME`, may count from here on.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn become_root() -> Result<(), Box<dyn Error>> {
    use rustix::fs::Mode;
    use rustix::process::{geteuid, umask};

    if !geteuid().is_root() {
        return Err("administrator rights are needed".into());
    }
    // SAFETY: no other thread is running yet.
    unsafe { std::env::remove_var("HOME") };
    // Without `HOME`, macOS names the folder of the user who asked.
    let home = std::env::home_dir().ok_or("the user has no home folder")?;
    // SAFETY: as above.
    unsafe { std::env::set_var("HOME", home) };
    umask(Mode::WGRP | Mode::WOTH);
    Ok(())
}
