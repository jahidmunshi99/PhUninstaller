//! Plans: what a removal would do. In Phase 3 there is no command that executes one.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::jobs::{JobEvent, JobId, Jobs};
use phu_core::model::app::AppId;
use phu_core::plan::store::Plans;
use phu_core::plan::{Plan, PlanId};
use tauri::State;
use tauri::ipc::Channel;

use super::jobs::sender;

/// Finds everything that belongs to an app. It only reads.
///
/// # Errors
///
/// See [`Plans::create`].
#[tauri::command(async)]
pub fn plan_create(plans: State<'_, Arc<Plans>>, app_id: AppId) -> Result<Plan, EngineError> {
    plans.create(&app_id)
}

/// Starts measuring the items of a plan. The sizes come over `events`.
///
/// # Errors
///
/// `Internal` if the system gives no thread.
#[tauri::command]
pub fn plan_measure(
    jobs: State<'_, Jobs>,
    plans: State<'_, Arc<Plans>>,
    plan_id: PlanId,
    events: Channel<JobEvent>,
) -> Result<JobId, EngineError> {
    let plans = Arc::clone(&plans);
    jobs.start(sender(events), move |job| plans.measure(&plan_id, job))
}
