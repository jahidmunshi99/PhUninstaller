//! Newer versions. The list comes from `job_start`. Only PhUninstaller itself is ever
//! downloaded and installed, and only when the user asks for it.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::execute::Removals;
use phu_core::features::updates::{OwnUpdate, Updates};
use phu_core::jobs::{JobEvent, JobId, Jobs};
use phu_core::model::app::AppId;
use tauri::ipc::Channel;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_updater::UpdaterExt;

use super::jobs::sender;
use super::wait_for;
use crate::own_update;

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

/// Loads the newest PhUninstaller, checks its signature, installs it and starts it. The address and
/// the key are part of the app, so the interface sends nothing. `progress` counts percent.
///
/// # Errors
///
/// `Internal` if the system gives no thread. All other errors come over `events`.
#[tauri::command]
pub fn own_update_install<R: Runtime>(
    app: AppHandle<R>,
    jobs: State<'_, Jobs>,
    removals: State<'_, Arc<Removals>>,
    events: Channel<JobEvent>,
) -> Result<JobId, EngineError> {
    let removals = Arc::clone(&removals);
    jobs.start(sender(events), move |job| {
        let is_installed = own_update::install(app.updater_builder(), || removals.pause(), job)?;
        if is_installed {
            app.request_restart();
        }
        Ok(())
    })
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
