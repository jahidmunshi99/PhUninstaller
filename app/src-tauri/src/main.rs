//! Starts PhUninstaller. Everything else is in the library, where it can be tested.

// Without this, Windows opens a console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match phuninstaller_lib::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("PhUninstaller could not start: {error}");
            ExitCode::FAILURE
        }
    }
}
