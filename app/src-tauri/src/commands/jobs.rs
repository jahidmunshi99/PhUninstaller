//! Starting and stopping long work.

use std::sync::Arc;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::execute::Removals;
use phu_core::features::FeatureId;
use phu_core::features::apps::Apps;
use phu_core::features::updates::Updates;
use phu_core::jobs::{JobEvent, JobId, Jobs};
use phu_core::settings::SettingsStore;
use tauri::State;
use tauri::ipc::Channel;

/// Starts the scan of a feature. Its messages come over `events`.
///
/// # Errors
///
/// `FeatureUnavailable` for a feature that has no scan.
#[tauri::command]
pub fn job_start(
    jobs: State<'_, Jobs>,
    apps: State<'_, Arc<Apps>>,
    removals: State<'_, Arc<Removals>>,
    updates: State<'_, Arc<Updates>>,
    settings: State<'_, SettingsStore>,
    feature: FeatureId,
    events: Channel<JobEvent>,
) -> Result<JobId, EngineError> {
    match feature {
        FeatureId::Apps => {
            let apps = Arc::clone(&apps);
            jobs.start(sender(events), move |job| apps.scan(job))
        }
        FeatureId::Leftovers | FeatureId::Cleanup | FeatureId::Extensions => {
            let finder = Arc::clone(removals.finder());
            // Settings that cannot be read are no yes.
            let is_expert = settings.load().is_ok_and(|it| it.is_expert);
            jobs.start(sender(events), move |job| {
                finder.scan(feature, is_expert, job)
            })
        }
        FeatureId::Startup => {
            let removals = Arc::clone(&removals);
            jobs.start(sender(events), move |job| removals.list_startup(job))
        }
        FeatureId::Updates => {
            let updates = Arc::clone(&updates);
            jobs.start(sender(events), move |job| updates.scan(job))
        }
        FeatureId::History => Err(EngineError::new(
            ErrorCode::FeatureUnavailable,
            format!("{feature:?} has no scan"),
        )),
    }
}

/// Sends the messages of a job to the window.
pub(super) fn sender(events: Channel<JobEvent>) -> impl Fn(JobEvent) + Send + Sync {
    move |event| {
        // Fails only when the window is gone.
        if let Err(error) = events.send(event) {
            tracing::warn!(%error, "A message of a job was lost");
        }
    }
}

/// Asks a job to stop.
///
/// # Errors
///
/// `JobNotFound` if the job has already ended.
#[tauri::command]
pub fn job_cancel(jobs: State<'_, Jobs>, job_id: JobId) -> Result<(), EngineError> {
    jobs.cancel(&job_id)
}
