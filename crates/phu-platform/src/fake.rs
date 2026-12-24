//! A made-up system for tests. It never looks at the real one.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use phu_core::error::{EngineError, ErrorCode};
use phu_core::model::app::{App, AppId, AppSource, Extras, Location, RunState, Scope, Signature};
use phu_core::platform::{AppPlace, AppsFound, FullDiskAccess, Platform, SettingsPage};

/// A made-up Windows with the apps that a test gives it.
#[derive(Default)]
pub struct FakePlatform {
    /// The apps for all users.
    pub all_users: Vec<App>,
    /// The apps of the user.
    pub current_user: Vec<App>,
    /// Entries that are not shown, in the part for all users.
    pub hidden: u64,
    /// Places that cannot be read.
    pub broken: Vec<AppPlace>,
    /// Folders that belong to more than one app.
    pub shared: HashSet<PathBuf>,
    /// What was opened in the file manager.
    pub opened: Mutex<Vec<PathBuf>>,
}

/// A made-up app.
pub fn app(name: &str, scope: Scope, folder: Option<&Path>) -> App {
    App {
        id: AppId::new(AppSource::WindowsRegistry, scope, name),
        name: name.into(),
        source: AppSource::WindowsRegistry,
        scope,
        version: Some("1.0".into()),
        publisher: Some("Example".into()),
        installed: Some("2026-12-24".into()),
        location: folder.map(|path| Location {
            path: path.into(),
            is_recorded: true,
        }),
        identifier: Some(name.into()),
        recorded_size: None,
        icon: None,
    }
}

impl Platform for FakePlatform {
    fn app_places(&self) -> &'static [AppPlace] {
        &[AppPlace::RegistryAllUsers, AppPlace::RegistryCurrentUser]
    }

    fn apps_in(&self, place: AppPlace) -> Result<AppsFound, EngineError> {
        if self.broken.contains(&place) {
            return Err(EngineError::new(ErrorCode::AppsUnreadable, "made up"));
        }
        let is_all_users = place == AppPlace::RegistryAllUsers;
        Ok(AppsFound {
            apps: if is_all_users {
                self.all_users.clone()
            } else {
                self.current_user.clone()
            },
            hidden: if is_all_users { self.hidden } else { 0 },
            unreadable: 0,
        })
    }

    fn extras(&self, _app: &App) -> Extras {
        Extras {
            icon: Some(b"png".to_vec()),
            ..Extras::default()
        }
    }

    fn is_shared_folder(&self, folder: &Path) -> bool {
        self.shared.contains(folder)
    }

    fn run_state(&self, _app: &App) -> RunState {
        RunState::NotRunning
    }

    fn signature(&self, _app: &App) -> Signature {
        Signature::Signed {
            by: "Example Ltd".into(),
        }
    }

    fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError> {
        self.opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(path.into());
        Ok(())
    }

    fn full_disk_access(&self) -> FullDiskAccess {
        FullDiskAccess::NotNeeded
    }

    fn open_settings(&self, _page: SettingsPage) -> Result<(), EngineError> {
        Err(EngineError::new(ErrorCode::OpenFailed, "made up"))
    }
}
