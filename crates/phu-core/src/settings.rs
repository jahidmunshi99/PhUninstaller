//! The user's settings, kept in one small JSON file.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{EngineError, ErrorCode};

const FILE: &str = "settings.json";
const DAMAGED_FILE: &str = "settings.damaged.json";

/// Which colours the window uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeChoice {
    /// The same as the system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// All settings. A field that is missing in the file gets its default, and a field from a newer
/// version is ignored, so that going back to an older version works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Which colours the window uses.
    pub theme: ThemeChoice,
    /// If the leftovers also show folders with an unknown owner.
    pub is_expert: bool,
    /// If PhUninstaller may ask GitHub for a newer version of itself when it starts.
    pub checks_for_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::default(),
            is_expert: false,
            // Without this, most people would never hear of a version that fixes a mistake. It sends
            // nothing about the user and installs nothing. See docs/decisions/0009.
            checks_for_updates: true,
        }
    }
}

/// Reads and writes the settings in one folder.
#[derive(Debug, Clone)]
pub struct SettingsStore {
    folder: PathBuf,
}

impl SettingsStore {
    /// Uses the given folder. It is created when something is saved.
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// Reads the settings. Without a file these are the defaults. A file that is not valid is kept
    /// under another name, and the defaults are used.
    ///
    /// # Errors
    ///
    /// `SettingsUnreadable` if the file exists but the system does not let us read or rename it.
    pub fn load(&self) -> Result<Settings, EngineError> {
        let unreadable =
            |error: io::Error| EngineError::new(ErrorCode::SettingsUnreadable, error.to_string());
        let bytes = match fs::read(self.file()) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Settings::default());
            }
            Err(error) => return Err(unreadable(error)),
        };
        match serde_json::from_slice(&bytes) {
            Ok(settings) => Ok(settings),
            Err(error) => {
                tracing::warn!(%error, "The settings file is damaged. It is kept as {DAMAGED_FILE}");
                fs::rename(self.file(), self.folder.join(DAMAGED_FILE)).map_err(unreadable)?;
                Ok(Settings::default())
            }
        }
    }

    /// Writes the settings. The new file replaces the old one in one step, so a crash cannot leave
    /// half a file.
    ///
    /// # Errors
    ///
    /// `SettingsNotSaved` if the file could not be written. The old file is untouched.
    pub fn save(&self, settings: &Settings) -> Result<(), EngineError> {
        write_in_one_step(&self.folder, &self.file(), settings)
            .map_err(|error| EngineError::new(ErrorCode::SettingsNotSaved, error.to_string()))
    }

    fn file(&self) -> PathBuf {
        self.folder.join(FILE)
    }
}

fn write_in_one_step(folder: &Path, file: &Path, settings: &Settings) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut new = tempfile::NamedTempFile::new_in(folder)?;
    serde_json::to_writer_pretty(&mut new, settings)?;
    new.write_all(b"\n")?;
    new.as_file().sync_all()?;
    new.persist(file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, SettingsStore) {
        let folder = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(folder.path().join("PhUninstaller"));
        (folder, store)
    }

    #[test]
    fn without_a_file_the_defaults_are_used_and_nothing_is_written() {
        let (folder, store) = store();
        assert_eq!(store.load().unwrap(), Settings::default());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn saved_settings_come_back() {
        let (_folder, store) = store();
        for theme in [ThemeChoice::Dark, ThemeChoice::Light, ThemeChoice::System] {
            let settings = Settings {
                theme,
                is_expert: true,
                checks_for_updates: true,
            };
            store.save(&settings).unwrap();
            assert_eq!(store.load().unwrap(), settings);
        }
        assert_eq!(fs::read_dir(&store.folder).unwrap().count(), 1);
    }

    #[test]
    fn a_damaged_file_is_kept_under_another_name() {
        let (_folder, store) = store();
        fs::create_dir_all(&store.folder).unwrap();
        fs::write(store.file(), "{ \"theme\": ").unwrap();
        assert_eq!(store.load().unwrap(), Settings::default());
        let kept = fs::read_to_string(store.folder.join(DAMAGED_FILE)).unwrap();
        assert_eq!(kept, "{ \"theme\": ");
    }

    #[test]
    fn a_file_from_a_newer_version_still_works() {
        let (_folder, store) = store();
        fs::create_dir_all(&store.folder).unwrap();
        fs::write(store.file(), r#"{ "theme": "dark", "later": 1 }"#).unwrap();
        assert_eq!(store.load().unwrap().theme, ThemeChoice::Dark);
    }

    #[test]
    fn a_no_to_the_check_for_new_versions_stays_a_no() {
        let (_folder, store) = store();
        assert!(store.load().unwrap().checks_for_updates);
        fs::create_dir_all(&store.folder).unwrap();
        fs::write(store.file(), r#"{ "checksForUpdates": false }"#).unwrap();
        assert!(!store.load().unwrap().checks_for_updates);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_and_not_the_defaults() {
        let (_folder, store) = store();
        // A folder with the name of the file cannot be read as a file on any system.
        fs::create_dir_all(store.file()).unwrap();
        assert_eq!(
            store.load().unwrap_err().code,
            ErrorCode::SettingsUnreadable
        );
    }

    #[test]
    fn a_failed_save_is_reported() {
        let folder = tempfile::tempdir().unwrap();
        let blocked = folder.path().join("a-file");
        fs::write(&blocked, "").unwrap();
        let error = SettingsStore::new(&blocked)
            .save(&Settings::default())
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::SettingsNotSaved);
    }
}
