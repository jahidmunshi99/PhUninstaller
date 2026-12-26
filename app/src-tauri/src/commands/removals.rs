//! Carries out plans, and puts things back. Only ids come from the interface.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::execute::{History, Removals, Returned};
use phu_core::jobs::{JobEvent, JobId, Jobs};
use phu_core::plan::{ItemId, PlanId};
use tauri::State;
use tauri::ipc::Channel;

use super::jobs::sender;
use super::wait_for;

/// Carries out a plan that the user agreed to. What happens comes over `events`.
///
/// # Errors
///
/// `Internal` if the system gives no thread. All other errors come over `events`.
#[tauri::command]
pub fn plan_execute(
    jobs: State<'_, Jobs>,
    removals: State<'_, Arc<Removals>>,
    plan_id: PlanId,
    item_ids: Vec<ItemId>,
    skip_uninstaller: bool,
    events: Channel<JobEvent>,
) -> Result<JobId, EngineError> {
    let removals = Arc::clone(&removals);
    jobs.start(sender(events), move |job| {
        removals.execute(&plan_id, &item_ids, skip_uninstaller, job)
    })
}

/// Everything that was removed.
///
/// # Errors
///
/// See [`Removals::history`].
#[tauri::command]
pub async fn history_list(removals: State<'_, Arc<Removals>>) -> Result<History, EngineError> {
    let removals = Arc::clone(&removals);
    wait_for(move || removals.history()).await?
}

/// Puts items back where they were.
///
/// # Errors
///
/// See [`Removals::put_back`].
#[tauri::command]
pub async fn history_restore(
    removals: State<'_, Arc<Removals>>,
    entry_id: String,
    item_ids: Vec<String>,
) -> Result<Vec<Returned>, EngineError> {
    let removals = Arc::clone(&removals);
    wait_for(move || removals.put_back(&entry_id, &item_ids)).await?
}

/// Deletes items of the quarantine for good. The interface asks the user first.
///
/// # Errors
///
/// See [`Removals::purge`].
#[tauri::command]
pub async fn quarantine_purge(
    removals: State<'_, Arc<Removals>>,
    entry_id: String,
    item_ids: Vec<String>,
) -> Result<Vec<Returned>, EngineError> {
    let removals = Arc::clone(&removals);
    wait_for(move || removals.purge(&entry_id, &item_ids)).await?
}
