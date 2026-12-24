//! Starting and stopping long work.

use std::sync::Arc;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::FeatureId;
use phu_core::features::apps::Apps;
use phu_core::jobs::{JobEvent, JobId, Jobs};
use tauri::State;
use tauri::ipc::Channel;

/// Starts the scan of a feature. Its messages come over `events`.
///
/// # Errors
///
/// `FeatureUnavailable` for a feature that is not built yet.
#[tauri::command]
pub fn job_start(
    jobs: State<'_, Jobs>,
    apps: State<'_, Arc<Apps>>,
    feature: FeatureId,
    events: Channel<JobEvent>,
) -> Result<JobId, EngineError> {
    let send = move |event| {
        // Fails only when the window is gone.
        if let Err(error) = events.send(event) {
            tracing::warn!(%error, "A message of a job was lost");
        }
    };
    match feature {
        FeatureId::Apps => {
            let apps = Arc::clone(&apps);
            jobs.start(send, move |job| apps.scan(job))
        }
        _ => Err(EngineError::new(
            ErrorCode::FeatureUnavailable,
            format!("{feature:?} is not built yet"),
        )),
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
