//! Permissions and pages of the system's own settings.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::platform::{FullDiskAccess, Platform, SettingsPage};
use serde::Serialize;
use tauri::State;

use super::wait_for;

/// The answer of [`system_access`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAccess {
    full_disk_access: FullDiskAccess,
}

/// Tells which permissions PhUninstaller has.
///
/// # Errors
///
/// `Internal` if the answer was lost.
#[tauri::command]
pub async fn system_access(
    platform: State<'_, Arc<dyn Platform>>,
) -> Result<SystemAccess, EngineError> {
    let platform = Arc::clone(&platform);
    wait_for(move || SystemAccess {
        full_disk_access: platform.full_disk_access(),
    })
    .await
}

/// Opens one of a fixed list of settings pages.
///
/// # Errors
///
/// See [`Platform::open_settings`].
#[tauri::command]
pub async fn system_open(
    platform: State<'_, Arc<dyn Platform>>,
    page: SettingsPage,
) -> Result<(), EngineError> {
    let platform = Arc::clone(&platform);
    wait_for(move || platform.open_settings(page)).await?
}
