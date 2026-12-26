//! Permissions and pages of the system's own settings.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::platform::{FullDiskAccess, Platform, SettingsPage};
use serde::Serialize;
use tauri::State;

/// The answer of [`system_access`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAccess {
    full_disk_access: FullDiskAccess,
}

/// Tells which permissions PhUninstaller has.
#[tauri::command(async)]
pub fn system_access(platform: State<'_, Arc<dyn Platform>>) -> SystemAccess {
    SystemAccess {
        full_disk_access: platform.full_disk_access(),
    }
}

/// Opens one of a fixed list of settings pages.
///
/// # Errors
///
/// See [`Platform::open_settings`].
#[tauri::command(async)]
pub fn system_open(
    platform: State<'_, Arc<dyn Platform>>,
    page: SettingsPage,
) -> Result<(), EngineError> {
    platform.open_settings(page)
}
