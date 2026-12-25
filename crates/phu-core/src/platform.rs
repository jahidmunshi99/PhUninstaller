//! What the engine asks of the operating system. `phu-platform` answers for each system, and a
//! stand-in answers in tests.

use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::EngineError;
use crate::matching::rules::PlaceKind;
use crate::model::app::{App, Extras, RunState, Signature};
use crate::model::target::Target;
use crate::safety::paths::{Facts, Protection};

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
    /// Apps of the system that are not shown. Their files must not be taken for leftovers.
    pub hidden_apps: Vec<App>,
}

/// A place where apps leave files or keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftoverPlace {
    /// Where it is.
    pub target: Target,
    /// What it holds.
    pub kind: PlaceKind,
}

/// The places of this computer, and what is protected there.
#[derive(Debug, Clone)]
pub struct Surroundings {
    /// Where to look.
    pub places: Vec<LeftoverPlace>,
    /// What the safety rules need to know.
    pub protection: Protection,
}

/// Something in a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundEntry {
    /// Its own name.
    pub name: String,
    /// Where it is.
    pub target: Target,
    /// If it is a folder or a key. A link is never a folder, because it is not followed.
    pub is_folder: bool,
    /// The program it starts, if it is a shortcut or a launch agent.
    pub starts: Option<PathBuf>,
}

/// The app's own uninstaller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Uninstaller {
    /// A program that comes with the app.
    #[serde(rename_all = "camelCase")]
    Command {
        /// The command as text, only to be shown.
        command: String,
        /// If it may ask for administrator rights.
        needs_admin: bool,
    },
    /// The system names a program that does not exist.
    Missing {
        /// The command as text, only to be shown.
        command: String,
    },
    /// Windows removes the package itself.
    Store,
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

    /// The publisher, asked from the signature if the list does not name one.
    fn publisher(&self, app: &App) -> Option<String>;

    /// The names of the programs of an app, without `.exe`.
    fn programs(&self, app: &App) -> Vec<String>;

    /// The app's own uninstaller. `None` if this system has no such thing.
    fn uninstaller(&self, app: &App) -> Option<Uninstaller>;

    /// The places to look for leftovers, and what is protected.
    ///
    /// # Errors
    ///
    /// `PlacesUnknown` if the system does not name its folders. Without them nothing is safe.
    fn surroundings(&self) -> Result<Surroundings, EngineError>;

    /// Lists what is directly in a folder or key. One that does not exist is empty.
    ///
    /// # Errors
    ///
    /// The error of the system if it cannot be read.
    fn look_in(&self, target: &Target, kind: PlaceKind) -> io::Result<Vec<FoundEntry>>;

    /// Tells if a file, folder or key is there. A link counts as itself.
    ///
    /// # Errors
    ///
    /// If the system does not say.
    fn exists(&self, target: &Target) -> io::Result<bool>;

    /// Where a path really is, after every link in the folders above it was followed. Its last part
    /// does not have to exist. `None` if the folder above it does not exist.
    fn real_place(&self, path: &Path) -> Option<String>;

    /// What only the system can tell about a target.
    fn facts(&self, target: &Target) -> Facts;

    /// Tells if removing the target needs administrator rights.
    fn needs_admin(&self, target: &Target) -> bool;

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
