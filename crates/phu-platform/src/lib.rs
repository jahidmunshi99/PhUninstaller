//! What differs between Windows, macOS and Linux. It reports what the system says and decides
//! nothing. See `docs/07-PLATFORMS.md`.

use std::path::PathBuf;

use serde::Serialize;

const APP_FOLDER: &str = "PhUninstaller";

/// The operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum System {
    /// Windows.
    Windows,
    /// macOS.
    Macos,
    /// Linux and everything else. Not a supported system for the app yet.
    Linux,
}

impl System {
    /// The system this program was built for.
    pub const CURRENT: Self = if cfg!(windows) {
        Self::Windows
    } else if cfg!(target_os = "macos") {
        Self::Macos
    } else {
        Self::Linux
    };
}

/// The folders PhUninstaller itself writes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppFolders {
    /// Settings, and later the journal.
    pub data: PathBuf,
    /// Log files.
    pub logs: PathBuf,
}

impl AppFolders {
    /// The folders of the current user. `None` if the system does not know the user's folders.
    pub fn of_current_user() -> Option<Self> {
        let data = dirs::data_local_dir()?.join(APP_FOLDER);
        let logs = if cfg!(target_os = "macos") {
            dirs::home_dir()?.join("Library/Logs").join(APP_FOLDER)
        } else {
            data.join("logs")
        };
        Some(Self { data, logs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_carry_the_name_of_the_app() {
        // Only asks for the names. Nothing is created or read.
        let folders = AppFolders::of_current_user().unwrap();
        assert!(folders.data.is_absolute());
        assert!(folders.data.ends_with(APP_FOLDER));
        let logs = if cfg!(target_os = "macos") {
            "Library/Logs/PhUninstaller"
        } else {
            "PhUninstaller/logs"
        };
        assert!(folders.logs.ends_with(logs));
    }
}
