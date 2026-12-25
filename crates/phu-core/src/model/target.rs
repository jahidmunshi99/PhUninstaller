//! What an item of a plan is about.

use std::fmt::{self, Display};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A file, a folder or a registry key. It stays in the engine; the interface gets only its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    /// A file or folder.
    File(PathBuf),
    /// A key of the Windows registry, with everything in it.
    RegistryKey(RegistryKey),
}

/// A key of the Windows registry.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegistryKey {
    /// The part of the registry.
    pub hive: Hive,
    /// If it is in the view for 32-bit programs.
    pub is_32_bit: bool,
    /// The path below the hive, such as `SOFTWARE\Example`.
    pub path: String,
}

/// A part of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Hive {
    /// `HKEY_CURRENT_USER`.
    CurrentUser,
    /// `HKEY_LOCAL_MACHINE`.
    AllUsers,
}

/// Tells one file or folder from every other on this computer, whatever its name is. It stays the
/// same when the file is moved on its drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FileId {
    /// The drive.
    pub drive: u64,
    /// Its number on the drive.
    pub number: u64,
    /// What it is. A folder that became a link is not the same any more.
    pub form: Form,
}

/// What is at a path. A link is never followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    /// A file.
    File,
    /// A folder.
    Folder,
    /// A link or junction, or something else that is not a plain file or folder.
    Other,
}

impl Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path) => path.display().fmt(f),
            Self::RegistryKey(key) => {
                let hive = match key.hive {
                    Hive::CurrentUser => "HKEY_CURRENT_USER",
                    Hive::AllUsers => "HKEY_LOCAL_MACHINE",
                };
                write!(f, "{hive}\\{}", key.path)?;
                if key.is_32_bit {
                    write!(f, " (32-bit)")?;
                }
                Ok(())
            }
        }
    }
}
