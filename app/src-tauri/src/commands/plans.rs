//! Plans: what a removal would do. `removals` carries one out.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::execute::Removals;
use phu_core::features::FeatureId;
use phu_core::jobs::{JobEvent, JobId, Jobs};
use phu_core::model::app::AppId;
use phu_core::plan::store::Plans;
use phu_core::plan::{ItemId, Plan, PlanId};
use tauri::State;
use tauri::ipc::Channel;

use super::jobs::sender;
use super::wait_for;

/// Finds everything that belongs to an app. It only reads.
///
/// # Errors
///
/// See [`Plans::create`].
#[tauri::command]
pub async fn plan_create(plans: State<'_, Arc<Plans>>, app_id: AppId) -> Result<Plan, EngineError> {
    let plans = Arc::clone(&plans);
    wait_for(move || plans.create(&app_id)).await?
}

/// Makes a plan of items that the user chose in the newest scan. It only reads.
///
/// # Errors
///
/// See [`Finder::choose`](phu_core::features::finder::Finder::choose).
#[tauri::command]
pub async fn plan_choose(
    removals: State<'_, Arc<Removals>>,
    feature: FeatureId,
    item_ids: Vec<ItemId>,
) -> Result<Plan, EngineError> {
    let removals = Arc::clone(&removals);
    wait_for(move || removals.finder().choose(feature, &item_ids)).await?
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
