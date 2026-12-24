//! Starting and stopping long work.

use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::FeatureId;
use phu_core::jobs::{JobEvent, JobId, Jobs};
use tauri::State;
use tauri::ipc::Channel;

/// Starts the scan of a feature. Its messages come over `events`.
///
/// # Errors
///
/// `FeatureUnavailable` for a feature that is not built yet. In Phase 1 that is every feature.
#[tauri::command]
pub fn job_start(feature: FeatureId, events: Channel<JobEvent>) -> Result<JobId, EngineError> {
    // The first scan arrives in Phase 2 and will send its messages here.
    drop(events);
    Err(EngineError::new(
        ErrorCode::FeatureUnavailable,
        format!("{feature:?} is not built yet"),
    ))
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
