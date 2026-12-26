//! Installed apps.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::size::Size;

/// The name of one installed app. It stays the same from scan to scan. It is made from the source,
/// the scope and the key, so the same program installed twice is two apps, and it does not show the
/// path to the interface.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AppId(String);

impl AppId {
    /// Makes the id. `key` is what the system itself uses: a registry key, a package name or a path.
    pub fn new(source: AppSource, scope: Scope, key: &str) -> Self {
        let name = format!("{source:?}|{scope:?}|{key}");
        Self(Uuid::new_v5(&Uuid::NAMESPACE_OID, name.as_bytes()).to_string())
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where the system keeps the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppSource {
    /// An `Uninstall` key in the registry.
    WindowsRegistry,
    /// The same, for an app installed by Windows Installer.
    WindowsMsi,
    /// The same, in the part for 32-bit programs.
    WindowsRegistry32,
    /// The same, for a 32-bit app installed by Windows Installer.
    WindowsMsi32,
    /// A package from the Microsoft Store or of the same kind.
    WindowsStore,
    /// An app bundle.
    MacBundle,
    /// An app bundle from the Mac App Store.
    MacAppStore,
}

/// For whom the app is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    /// Only for the user who is signed in.
    CurrentUser,
    /// For everybody on this computer.
    AllUsers,
}

/// The folder of an app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    /// The folder, or the bundle on macOS.
    pub path: PathBuf,
    /// False if it was worked out from the place of the icon or of the uninstaller. Such a folder is
    /// good for the size. It is not evidence that the folder belongs to the app.
    pub is_recorded: bool,
}

/// An installed app as the system describes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    /// Its id.
    pub id: AppId,
    /// The name the system shows.
    pub name: String,
    /// Where the system keeps it.
    pub source: AppSource,
    /// For whom it is installed.
    pub scope: Scope,
    /// Its version, if the system recorded one.
    pub version: Option<String>,
    /// Who made it, if known.
    pub publisher: Option<String>,
    /// The day it was installed, as `2026-12-24`, if known.
    pub installed: Option<String>,
    /// Its folder, if known.
    pub location: Option<Location>,
    /// The folder of another program that a Store package works from. It is not the app's own, but
    /// it must stay while the app is installed.
    pub used_folder: Option<PathBuf>,
    /// The key, package name or bundle identifier that the system uses.
    pub identifier: Option<String>,
    /// The size that the installer wrote down, in bytes. Used only if the folder cannot be measured.
    pub recorded_size: Option<u64>,
    /// Where the icon is, in the words of the system. Only `phu-platform` reads it.
    #[serde(skip)]
    pub icon: Option<String>,
    /// The command that uninstalls it, as the system recorded it. Never run as text.
    #[serde(skip)]
    pub uninstall: Option<String>,
}

/// If the app is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RunState {
    /// At least one program from its folder is running.
    Running,
    /// None is.
    NotRunning,
    /// It could not be found out.
    Unknown,
}

/// Who signed the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Signature {
    /// The signature is valid.
    Signed {
        /// The name in the certificate.
        by: String,
    },
    /// There is no signature, or none that names anybody.
    NotSigned,
    /// There is a signature, but the system does not accept it.
    Invalid,
    /// It could not be checked.
    Unknown,
}

/// What takes a moment to find out, and is read after the list is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extras {
    /// The icon as a PNG picture.
    pub icon: Option<Vec<u8>>,
    /// The publisher, where only the signature names it.
    pub publisher: Option<String>,
    /// The day of the installation, where it is not in the list.
    pub installed: Option<String>,
}

/// What the measured size of a folder says about the app.
pub(crate) fn size_of(app: &App, measured: Size) -> Size {
    // A folder that was only worked out can be a small part of the app.
    let is_guess = app.location.as_ref().is_some_and(|it| !it.is_recorded);
    match (measured, app.recorded_size) {
        (Size::Unknown, Some(bytes)) => Size::Partial { bytes },
        (Size::Known { bytes: seen } | Size::Partial { bytes: seen }, Some(bytes))
            if is_guess && seen < bytes =>
        {
            Size::Partial { bytes }
        }
        _ => measured,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worked_out_folder_never_makes_an_app_smaller_than_recorded() {
        let app = |is_recorded| App {
            id: AppId::new(AppSource::WindowsRegistry, Scope::AllUsers, "Example"),
            name: "Example".into(),
            source: AppSource::WindowsRegistry,
            scope: Scope::AllUsers,
            version: None,
            publisher: None,
            installed: None,
            location: Some(Location {
                path: r"C:\Program Files\Example\images".into(),
                is_recorded,
            }),
            identifier: None,
            used_folder: None,
            recorded_size: Some(900),
            icon: None,
            uninstall: None,
        };
        let known = |bytes| Size::Known { bytes };
        assert_eq!(size_of(&app(false), known(5)), Size::Partial { bytes: 900 });
        assert_eq!(size_of(&app(false), known(950)), known(950));
        assert_eq!(size_of(&app(true), known(5)), known(5));
    }

    #[test]
    fn the_same_program_installed_twice_is_two_apps() {
        let id = |scope| AppId::new(AppSource::WindowsRegistry, scope, "Example");
        assert_eq!(id(Scope::AllUsers), id(Scope::AllUsers));
        assert_ne!(id(Scope::AllUsers), id(Scope::CurrentUser));
        assert_ne!(
            id(Scope::AllUsers),
            AppId::new(AppSource::WindowsRegistry32, Scope::AllUsers, "Example")
        );
    }

    #[test]
    fn an_id_does_not_show_the_path() {
        let id = AppId::new(AppSource::MacBundle, Scope::CurrentUser, "/Users/sam/A.app");
        assert!(!id.as_str().contains("sam"));
    }
}
