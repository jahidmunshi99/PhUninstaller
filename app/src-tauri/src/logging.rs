//! The log file. One file a day, seven days.

use std::error::Error;
use std::path::Path;

use tracing_appender::rolling::{RollingFileAppender, Rotation};

const DAYS: usize = 7;

/// Starts writing the log in the given folder.
///
/// # Errors
///
/// If the folder cannot be written, or a log was started before.
pub fn start(folder: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("phuninstaller")
        .filename_suffix("log")
        .max_log_files(DAYS)
        .build(folder)?;
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(file)
        .try_init()
}
