//! Switches what starts by itself. The list comes from `job_start`.

use std::sync::Arc;

use phu_core::error::EngineError;
use phu_core::execute::Removals;
use phu_core::features::startup::Switched;
use phu_core::plan::ItemId;
use tauri::State;

/// Switches one item of the newest list, and returns the state that the system says after that.
///
/// # Errors
///
/// See [`Removals::switch_startup`].
#[tauri::command(async)]
pub fn startup_set(
    removals: State<'_, Arc<Removals>>,
    item_id: ItemId,
    is_on: bool,
) -> Result<Switched, EngineError> {
    removals.switch_startup(&item_id, is_on)
}
