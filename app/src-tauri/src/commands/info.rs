//! What the interface needs to know at the start.

use phu_core::features::{FEATURES, Feature};
use phu_platform::System;
use serde::Serialize;

/// The answer of [`app_info`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    platform: System,
    features: &'static [Feature],
}

/// Tells the version, the system and which features work.
#[tauri::command]
pub fn app_info() -> AppInfo {
    tracing::info!("The interface has started");
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        platform: System::CURRENT,
        features: &FEATURES,
    }
}
