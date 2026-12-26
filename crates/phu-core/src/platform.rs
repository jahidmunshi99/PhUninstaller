//! What the engine asks of the operating system. `phu-platform` answers for each system, and a
//! stand-in answers in tests.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

use crate::error::EngineError;
use crate::features::extensions::Browsers;
use crate::features::found::Category;
use crate::features::startup::StartupFound;
use crate::features::updates::UpdatesFound;
use crate::matching::rules::PlaceKind;
use crate::model::app::{App, Extras, RunState, Signature};
use crate::model::size::Size;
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
    /// Names of folders that belong to the system or to many apps. They are never leftovers.
    pub known: &'static [&'static str],
}

/// A place with files that can be cleared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupPlace {
    /// What it holds.
    pub category: Category,
    /// Where it is.
    pub folder: PathBuf,
    /// How much of it can go.
    pub reach: Reach,
    /// What it is called, if its own name says too little.
    pub name: Option<String>,
    /// Names in it that stay. A `*` at the end stands for anything.
    pub except: &'static [&'static str],
}

/// How much of a place can go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// The folder as a whole.
    Itself,
    /// Everything directly in it, one by one.
    Inside,
    /// The same, if nothing in it changed for this long.
    OlderThan(Duration),
    /// What is directly in it and has one of these endings.
    Named {
        /// The endings in small letters, without a dot.
        endings: &'static [&'static str],
        /// If folders do not count.
        only_files: bool,
    },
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
    /// The programs that start by themselves.
    Startup,
}

/// The operating system. Everything here only reads, or opens a window for the user.
pub trait Platform: Send + Sync {
    /// Lets everything else on the computer go before this thread, for the rest of its life. For
    /// work that reads whole folders, so that the window and other programs stay quick.
    fn work_in_background(&self) {}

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

    /// The programs that run now, and those that the system starts by itself, as whole paths.
    ///
    /// # Errors
    ///
    /// If the system does not say. Then nothing can be called a leftover.
    fn used_programs(&self) -> io::Result<Vec<String>>;

    /// Apps outside the places of the list, so that their files are not taken for leftovers.
    ///
    /// # Errors
    ///
    /// If the system cannot search for apps now.
    fn apps_elsewhere(&self) -> io::Result<Vec<App>>;

    /// Tells if an app is only an entry in the list, and its program and folder are gone. A drive
    /// that is not connected is no reason.
    fn is_broken(&self, app: &App) -> bool;

    /// Tells if a program does not exist on a drive that is connected.
    fn is_program_missing(&self, program: &Path) -> bool;

    /// The places with files that can be cleared.
    fn cleanup_places(&self) -> Vec<CleanupPlace>;

    /// The places with old installers and with plug-ins.
    fn extension_places(&self) -> Vec<CleanupPlace>;

    /// The extensions of all browsers that PhUninstaller knows.
    fn browser_extensions(&self) -> Browsers;

    /// Everything that starts with the computer or when the user signs in, with its state.
    fn startup_items(&self) -> StartupFound;

    /// How long ago anything in a file or folder changed. `None` if that is unknown.
    fn age(&self, path: &Path) -> Option<Duration>;

    /// How much is in the bin of the system.
    fn bin_size(&self) -> Size;

    /// Asks the sources of this system for the newest versions. Uses the internet.
    fn look_for_updates(
        &self,
        apps: &[App],
        is_cancelled: &(dyn Fn() -> bool + Sync),
    ) -> UpdatesFound;

    /// Reads a text from the internet. The address must begin with `https`.
    ///
    /// # Errors
    ///
    /// `NotFound` if the server says so, and others if there is no answer.
    fn fetch(&self, address: &str) -> io::Result<String>;

    /// Opens a page in the browser. Only for an address that `is_web_page` allows.
    ///
    /// # Errors
    ///
    /// `OpenFailed` if the browser did not open.
    fn open_page(&self, address: &str) -> Result<(), EngineError>;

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
