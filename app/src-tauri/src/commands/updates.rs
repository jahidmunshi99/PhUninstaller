//! Newer versions. The list comes from `job_start`. Nothing is downloaded or installed here.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::features::updates::{OwnUpdate, Updates};
use phu_core::model::app::AppId;
use tauri::State;

use super::wait_for;

/// Opens the page of an app from the newest check in the browser.
///
/// # Errors
///
/// See [`Updates::open`].
#[tauri::command]
pub async fn update_open(
    updates: State<'_, Arc<Updates>>,
    app_id: AppId,
) -> Result<(), EngineError> {
    let updates = Arc::clone(&updates);
    wait_for(move || updates.open(&app_id)).await?
}

/// Asks GitHub for the newest version of PhUninstaller. The interface calls it when the user presses
/// the button, or at the start if the user has allowed that.
///
/// # Errors
///
/// See [`Updates::own`].
#[tauri::command]
pub async fn own_update(updates: State<'_, Arc<Updates>>) -> Result<OwnUpdate, EngineError> {
    let updates = Arc::clone(&updates);
    wait_for(move || updates.own(env!("CARGO_PKG_VERSION"))).await?
}

/// Opens the page with the releases of PhUninstaller.
///
/// # Errors
///
/// See [`Updates::open_own`].
#[tauri::command]
pub async fn own_update_open(updates: State<'_, Arc<Updates>>) -> Result<(), EngineError> {
    let updates = Arc::clone(&updates);
    wait_for(move || updates.open_own()).await?
}
