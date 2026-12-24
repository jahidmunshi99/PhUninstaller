//! Questions about one app of the list. The interface sends the id, never a path.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::features::apps::{AppDetails, Apps};
use phu_core::model::app::AppId;
use tauri::State;

/// Tells everything about one app.
///
/// # Errors
///
/// See [`Apps::details`].
#[tauri::command(async)]
pub fn apps_details(apps: State<'_, Arc<Apps>>, app_id: AppId) -> Result<AppDetails, EngineError> {
    apps.details(&app_id)
}

/// Shows the folder of an app in the file manager.
///
/// # Errors
///
/// See [`Apps::show_folder`].
#[tauri::command(async)]
pub fn apps_show_folder(apps: State<'_, Arc<Apps>>, app_id: AppId) -> Result<(), EngineError> {
    apps.show_folder(&app_id)
}
