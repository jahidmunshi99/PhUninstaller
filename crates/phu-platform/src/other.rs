//! Linux and everything else. The app list for Linux follows in Phase 8.

use std::path::Path;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::model::app::{App, Extras, RunState, Signature};
use phu_core::platform::{AppPlace, AppsFound, FullDiskAccess, Platform, SettingsPage};

/// A system without an app list.
pub struct Other;

impl Platform for Other {
    fn app_places(&self) -> &'static [AppPlace] {
        &[]
    }

    fn apps_in(&self, _place: AppPlace) -> Result<AppsFound, EngineError> {
        Err(not_supported(ErrorCode::AppsUnreadable))
    }

    fn extras(&self, _app: &App) -> Extras {
        Extras::default()
    }

    fn is_shared_folder(&self, _folder: &Path) -> bool {
        true
    }

    fn run_state(&self, _app: &App) -> RunState {
        RunState::Unknown
    }

    fn signature(&self, _app: &App) -> Signature {
        Signature::Unknown
    }

    fn show_in_file_manager(&self, _path: &Path) -> Result<(), EngineError> {
        Err(not_supported(ErrorCode::OpenFailed))
    }

    fn full_disk_access(&self) -> FullDiskAccess {
        FullDiskAccess::NotNeeded
    }

    fn open_settings(&self, _page: SettingsPage) -> Result<(), EngineError> {
        Err(not_supported(ErrorCode::OpenFailed))
    }
}

fn not_supported(code: ErrorCode) -> EngineError {
    EngineError::new(code, "not built for this system yet")
}
