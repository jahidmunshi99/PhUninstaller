//! Everything the interface may ask. Commands check the input, call `phu-core` and return its
//! answer; they hold no rules of their own.

pub mod apps;
pub mod info;
pub mod jobs;
pub mod plans;
pub mod removals;
pub mod settings;
pub mod startup;
pub mod system;
pub mod updates;

use phu_core::error::{EngineError, ErrorCode};

/// Runs work that waits for the disk or for another program. Tauri has only one thread for each
/// processor to answer all commands, so a few slow answers there would hold up the whole window.
async fn wait_for<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, EngineError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| EngineError::new(ErrorCode::Internal, error.to_string()))
}
