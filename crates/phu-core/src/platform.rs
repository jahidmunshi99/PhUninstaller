//! What the engine asks of the operating system. `phu-platform` answers for each system, and a
//! stand-in answers in tests.

use std::path::Path;

use serde::Serialize;

use crate::error::EngineError;
use crate::model::app::{App, Extras, RunState, Signature};

/// One of the places where a system lists its apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AppPlace {
    /// The registry for all users.
    RegistryAllUsers,
    /// The registry for 32-bit programs, for all users.
    RegistryAllUsers32,
    /// The registry of the user who is signed in.
    RegistryCurrentUser,
    /// The Microsoft Store packages.
    StorePackages,
    /// `/Applications`.
    Applications,
    /// `~/Applications`.
    UserApplications,
}

/// Everything found in one place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppsFound {
    /// The apps to show.
    pub apps: Vec<App>,
    /// How many entries belong to the system and are not shown.
    pub hidden: u64,
    /// How many entries could not be read.
    pub unreadable: u64,
}

/// If PhUninstaller may read the protected folders of macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FullDiskAccess {
    /// This system has no such permission.
    NotNeeded,
    /// It was given.
    Granted,
    /// It was not given.
    Missing,
    /// It could not be found out.
    Unknown,
}

/// A page of the system's settings that PhUninstaller may open. There are no others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    /// The list of apps with Full Disk Access, on macOS.
    FullDiskAccess,
}

/// The operating system. Everything here only reads, or opens a window for the user.
pub trait Platform: Send + Sync {
    /// The places that this system has.
    fn app_places(&self) -> &'static [AppPlace];

    /// Reads one place. A place that does not exist is empty; one that cannot be read is an error.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if the system does not let us read the place.
    fn apps_in(&self, place: AppPlace) -> Result<AppsFound, EngineError>;

    /// Finds the icon and other things that take a moment.
    fn extras(&self, app: &App) -> Extras;

    /// Tells if the folder belongs to more than one app or to the system, so that its size says
    /// nothing about one app.
    fn is_shared_folder(&self, folder: &Path) -> bool;

    /// Tells if the app is running.
    fn run_state(&self, app: &App) -> RunState;

    /// Checks who signed the app.
    fn signature(&self, app: &App) -> Signature;

    /// Shows a file or folder in the file manager.
    ///
    /// # Errors
    ///
    /// `OpenFailed` if the file manager did not open.
    fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError>;

    /// Tells if protected folders can be read.
    fn full_disk_access(&self) -> FullDiskAccess;

    /// Opens a page of the system's settings.
    ///
    /// # Errors
    ///
    /// `OpenFailed` if this system has no such page or did not open it.
    fn open_settings(&self, page: SettingsPage) -> Result<(), EngineError>;
}
