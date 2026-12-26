//! What changes the system. It is apart from `Platform`, so that code which only looks cannot
//! remove anything by mistake. Nothing here decides: the safety rules come before every call.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::EngineError;
use crate::features::startup::StartupPlace;
use crate::model::app::App;
use crate::model::target::{FileId, RegistryKey};

/// A copy of a registry key with everything in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeyCopy {
    /// Its values.
    pub values: Vec<ValueCopy>,
    /// The keys in it, with their names.
    pub keys: Vec<(String, KeyCopy)>,
}

/// A copy of a registry value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ValueCopy {
    /// Its name. Empty for the default value.
    pub name: String,
    /// The number of its type in Windows.
    pub kind: u32,
    /// Its bytes as Base64.
    pub data: String,
}

/// How the app's own uninstaller ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UninstallEnd {
    /// It is done. If the app is gone must be looked up.
    Ended,
    /// It said itself that it did not remove the app, or the user said no to the question of the
    /// system.
    Refused,
    /// The user did not want to wait for it any longer.
    Cancelled,
}

/// How the helper with administrator rights ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperEnd {
    /// It ran. What it did is in its answer.
    Finished,
    /// The user said no to the question of the system. Nothing was changed.
    Declined,
}

/// The operating system, for changes. Errors carry the kind of problem: `ResourceBusy` if another
/// program uses the item, `PermissionDenied`, `FileTooLarge` or `Unsupported` if the bin cannot
/// take it.
pub trait Actions: Send + Sync {
    /// False in a debug build, so that a program under development cannot remove real files.
    fn is_allowed(&self) -> bool;

    /// Moves a file, folder or link to the bin and tells its new place.
    ///
    /// # Errors
    ///
    /// If it is still where it was. It is never deleted instead.
    fn recycle(&self, path: &Path) -> io::Result<PathBuf>;

    /// Looks in the bin for a file by its id, after a removal that was interrupted.
    fn find_in_bin(&self, id: FileId, original: &Path) -> Option<PathBuf>;

    /// Moves something on its drive in one step, also out of the bin. Makes the folders above the
    /// new place if they are gone.
    ///
    /// # Errors
    ///
    /// `AlreadyExists` if something is at the new place. It is never overwritten.
    fn relocate(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Copies a registry key.
    ///
    /// # Errors
    ///
    /// If any part of it cannot be read.
    fn read_key(&self, key: &RegistryKey) -> io::Result<KeyCopy>;

    /// Deletes a registry key with everything in it.
    ///
    /// # Errors
    ///
    /// If something of it is left.
    fn delete_key(&self, key: &RegistryKey) -> io::Result<()>;

    /// Writes a registry key from its copy.
    ///
    /// # Errors
    ///
    /// `AlreadyExists` if the key is there. It is never changed.
    fn write_key(&self, key: &RegistryKey, copy: &KeyCopy) -> io::Result<()>;

    /// Runs the app's own uninstaller and waits for it. `is_gone` tells if the app is out of the
    /// list.
    ///
    /// # Errors
    ///
    /// `UninstallerFailed` if it did not start.
    fn uninstall(
        &self,
        app: &App,
        is_cancelled: &dyn Fn() -> bool,
        is_gone: &dyn Fn() -> bool,
    ) -> Result<UninstallEnd, EngineError>;

    /// Switches a startup item off or on, in the way of the system. The item itself stays.
    ///
    /// # Errors
    ///
    /// If the system refused it.
    fn switch_startup(&self, place: &StartupPlace, is_on: bool) -> io::Result<()>;

    /// The folder that only the helper can write to. `None` if this system has none.
    fn admin_folder(&self) -> Option<PathBuf>;

    /// Starts the helper with administrator rights and waits for it.
    ///
    /// # Errors
    ///
    /// If it could not be started.
    fn run_helper(&self, request: &Path, hash: &str) -> io::Result<HelperEnd>;
}
