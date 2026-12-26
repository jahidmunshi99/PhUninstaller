//! Linux and everything else. The app list for Linux follows in Phase 8.

use std::io;
use std::path::Path;
use std::time::Duration;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::extensions::Browsers;
use phu_core::features::startup::StartupFound;
use phu_core::features::updates::UpdatesFound;
use phu_core::matching::rules::PlaceKind;
use phu_core::model::app::{App, Extras, RunState, Signature};
use phu_core::model::size::Size;
use phu_core::model::target::Target;
use phu_core::platform::{
    AppPlace, AppsFound, CleanupPlace, FoundEntry, FullDiskAccess, Platform, SettingsPage,
    Surroundings, Uninstaller,
};
use phu_core::safety::paths::Facts;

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

    fn publisher(&self, app: &App) -> Option<String> {
        app.publisher.clone()
    }

    fn programs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }

    fn uninstaller(&self, _app: &App) -> Option<Uninstaller> {
        None
    }

    fn surroundings(&self) -> Result<Surroundings, EngineError> {
        Err(not_supported(ErrorCode::PlacesUnknown))
    }

    fn look_in(&self, _target: &Target, _kind: PlaceKind) -> io::Result<Vec<FoundEntry>> {
        Ok(Vec::new())
    }

    fn exists(&self, _target: &Target) -> io::Result<bool> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn real_place(&self, _path: &Path) -> Option<String> {
        None
    }

    fn facts(&self, _target: &Target) -> Facts {
        Facts::default()
    }

    fn needs_admin(&self, _target: &Target) -> bool {
        true
    }

    fn used_programs(&self) -> io::Result<Vec<String>> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn apps_elsewhere(&self) -> io::Result<Vec<App>> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn is_broken(&self, _app: &App) -> bool {
        false
    }

    fn is_program_missing(&self, _program: &Path) -> bool {
        false
    }

    fn cleanup_places(&self) -> Vec<CleanupPlace> {
        Vec::new()
    }

    fn extension_places(&self) -> Vec<CleanupPlace> {
        Vec::new()
    }

    fn browser_extensions(&self) -> Browsers {
        Browsers::default()
    }

    fn startup_items(&self) -> StartupFound {
        StartupFound::default()
    }

    fn age(&self, _path: &Path) -> Option<Duration> {
        None
    }

    fn bin_size(&self) -> Size {
        Size::Unknown
    }

    fn look_for_updates(
        &self,
        _apps: &[App],
        _is_cancelled: &(dyn Fn() -> bool + Sync),
    ) -> UpdatesFound {
        UpdatesFound::default()
    }

    fn fetch(&self, _address: &str) -> io::Result<String> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn open_page(&self, _address: &str) -> Result<(), EngineError> {
        Err(not_supported(ErrorCode::OpenFailed))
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
