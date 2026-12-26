//! The `phu` command. It uses the same engine as the window and has no rules of its own.

mod commands;

use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;

fn main() -> ExitCode {
    let arguments = commands::Arguments::parse();
    // What the window writes to its log.
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_writer(io::stderr)
        .without_time()
        .with_target(false)
        .init();
    let Some(folders) = phu_platform::AppFolders::of_current_user() else {
        eprintln!("phu: the system does not name a home folder");
        return ExitCode::FAILURE;
    };
    let computer = commands::Computer {
        platform: phu_platform::current(),
        actions: Arc::new(phu_platform::Changes),
        data: folders.data,
    };
    let result = commands::run(
        arguments,
        computer,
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
