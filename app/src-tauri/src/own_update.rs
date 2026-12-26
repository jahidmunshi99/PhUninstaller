//! Replaces PhUninstaller by its newest release. Tauri's updater does the work: it loads the file
//! from this project's releases and refuses it if it was not signed with the owner's key for exactly
//! the version that was announced. See `docs/decisions/0009-updates-with-one-click.md`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::jobs::JobContext;
use tauri_plugin_updater::{Update, UpdaterBuilder};

/// Without an answer for this long, the download has failed. A slow one may take as long as it needs.
const SILENCE: Duration = Duration::from_secs(30);
/// How often is looked if the user pressed Cancel.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// Loads and installs the newest version. `false` means that the user stopped the download. On
/// Windows the installer goes on alone: this program ends, and the installer starts the new one.
/// On macOS the caller has to start the app again.
///
/// `pause` keeps removals from running. What it returns is held until the end.
///
/// # Errors
///
/// `UpdateFailed` if there is no newer version, or it could not be loaded, checked or installed, and
/// everything that `pause` can say. The old version is still there then.
pub fn install<L>(
    updater: UpdaterBuilder,
    pause: impl FnOnce() -> Result<L, EngineError>,
    job: &JobContext,
) -> Result<bool, EngineError> {
    let updater = updater
        .configure_client(|client| client.connect_timeout(SILENCE).read_timeout(SILENCE))
        // The usual one takes parts of the window apart. If the user then says no to Windows, this
        // program goes on and still needs them.
        .on_before_exit(|| tracing::info!("The installer of the new version starts"))
        .build()
        .map_err(failed)?;
    let loaded = tauri::async_runtime::block_on(async {
        tokio::select! {
            loaded = load(&updater, job) => loaded.map(Some),
            () = cancelled(job) => Ok(None),
        }
    })?;
    let Some((update, file)) = loaded else {
        return Ok(false);
    };
    let _pause = pause()?;
    update.install(file).map_err(failed)?;
    tracing::info!(version = update.version, "The new version is installed");
    Ok(true)
}

async fn load(
    updater: &tauri_plugin_updater::Updater,
    job: &JobContext,
) -> Result<(Update, Vec<u8>), EngineError> {
    let update =
        updater.check().await.map_err(failed)?.ok_or_else(|| {
            EngineError::new(ErrorCode::UpdateFailed, "there is no newer version")
        })?;
    let received = AtomicU64::new(0);
    let file = update
        .download(
            |bytes, size| {
                let bytes = u64::try_from(bytes).unwrap_or_default();
                let sum = received.fetch_add(bytes, Ordering::Relaxed) + bytes;
                if let Some(percent) = size.and_then(|size| (sum * 100).checked_div(size)) {
                    job.progress(percent.min(100));
                }
            },
            || {},
        )
        .await
        .map_err(failed)?;
    Ok((update, file))
}

async fn cancelled(job: &JobContext) {
    while !job.is_cancelled() {
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

fn failed(error: tauri_plugin_updater::Error) -> EngineError {
    tracing::warn!(%error, "PhUninstaller was not updated");
    EngineError::new(ErrorCode::UpdateFailed, error.to_string())
}
