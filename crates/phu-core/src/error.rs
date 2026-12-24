//! The one form in which errors reach the interface.

use serde::Serialize;

/// What went wrong. The interface chooses its text by this code, never by the detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// The feature is not built yet, or is switched off on this system.
    FeatureUnavailable,
    /// No running job has this id.
    JobNotFound,
    /// The system did not let us read the installed apps.
    AppsUnreadable,
    /// The last list has no app with this id.
    AppNotFound,
    /// The file manager or a settings page did not open.
    OpenFailed,
    /// The system does not name its folders, so nothing can be checked.
    PlacesUnknown,
    /// This plan was replaced by a newer one.
    PlanNotFound,
    /// The settings file exists but could not be read.
    SettingsUnreadable,
    /// The settings could not be written. The old file is still there.
    SettingsNotSaved,
    /// A mistake in PhUninstaller itself.
    Internal,
}

/// An error with a code for the interface and a detail for the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("{code:?}: {detail}")]
#[serde(rename_all = "camelCase")]
pub struct EngineError {
    /// What went wrong.
    pub code: ErrorCode,
    /// The item it is about, if there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// More for the log. Never shown on its own.
    pub detail: String,
}

impl EngineError {
    /// Makes an error that is not about one item.
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            item_id: None,
            detail: detail.into(),
        }
    }
}
