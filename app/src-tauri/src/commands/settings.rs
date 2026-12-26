//! Reading and saving the settings.

use phu_core::error::EngineError;
use phu_core::settings::{Settings, SettingsStore, ThemeChoice};
use serde::Deserialize;
use tauri::{Runtime, State, Theme, WebviewWindow};

/// Settings as the interface sends them. Unlike in the file, an unknown field is refused here.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsRequest {
    theme: ThemeChoice,
    is_expert: bool,
    checks_for_updates: bool,
}

/// Reads the settings.
///
/// # Errors
///
/// See [`SettingsStore::load`].
#[tauri::command(async)]
pub fn settings_get(store: State<'_, SettingsStore>) -> Result<Settings, EngineError> {
    store.load()
}

/// Saves the settings, applies them to the window and returns them.
///
/// # Errors
///
/// See [`SettingsStore::save`].
#[tauri::command(async)]
pub fn settings_set<R: Runtime>(
    window: WebviewWindow<R>,
    store: State<'_, SettingsStore>,
    settings: SettingsRequest,
) -> Result<Settings, EngineError> {
    let settings = Settings {
        theme: settings.theme,
        is_expert: settings.is_expert,
        checks_for_updates: settings.checks_for_updates,
    };
    store.save(&settings)?;
    // The settings are saved either way; only the title bar would keep its old colour.
    if let Err(error) = window.set_theme(window_theme(settings.theme)) {
        tracing::warn!(%error, "The title bar did not take the theme");
    }
    Ok(settings)
}

/// The theme for the parts of the window that the system draws. `None` follows the system.
pub(crate) fn window_theme(choice: ThemeChoice) -> Option<Theme> {
    match choice {
        ThemeChoice::System => None,
        ThemeChoice::Light => Some(Theme::Light),
        ThemeChoice::Dark => Some(Theme::Dark),
    }
}
