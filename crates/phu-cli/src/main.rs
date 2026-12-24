//! The `phu` command. It uses the same engine as the window and has no rules of its own.
//! So far every command only reads.

mod commands;

use std::io;
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let arguments = commands::Arguments::parse();
    let result = commands::run(
        arguments,
        phu_platform::current(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    );
    match result {
        Ok(code) => code,
        // For example `phu list | head`: nobody reads the rest, and that is fine.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("phu: {error}");
            ExitCode::FAILURE
        }
    }
}
