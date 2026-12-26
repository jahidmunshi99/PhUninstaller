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
    /// The plan is too old to be carried out.
    PlanExpired,
    /// The plan has no item with this id.
    ItemNotFound,
    /// An item with an unknown owner can only be removed alone.
    OnlyOne,
    /// The app is open. It has to be closed first.
    AppRunning,
    /// The app's own uninstaller could not be started, or Windows refused to remove the package.
    UninstallerFailed,
    /// The app's own uninstaller ended, and the app is still there.
    StillInstalled,
    /// Another removal is going on, perhaps in another window or in the `phu` command.
    Busy,
    /// The journal could not be written, so nothing was moved.
    JournalFailed,
    /// The history has no such removal.
    RemovalNotFound,
    /// Nobody could be asked for a newer version of PhUninstaller.
    UpdateCheckFailed,
    /// The new version could not be loaded, has a wrong signature or did not install. The old one
    /// is still there.
    UpdateFailed,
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
