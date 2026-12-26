//! What a removal would do. A plan is built and kept here; the interface gets ids and texts.
//! See `docs/04-ARCHITECTURE.md`. `execute` carries it out.

pub mod builder;
pub mod store;

use serde::Serialize;
use uuid::Uuid;

use crate::matching::rules::{Confidence, Evidence};
use crate::model::app::AppId;
use crate::model::size::Size;
use crate::model::target::{FileId, Target};
use crate::platform::Uninstaller;

/// The random name of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct PlanId(String);

impl PlanId {
    pub(crate) fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

/// The random name of an item. It means something only in its plan.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct ItemId(Uuid);

impl ItemId {
    pub(crate) fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// The id itself.
    pub fn uuid(&self) -> Uuid {
        self.0
    }
}

/// What a plan is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum About {
    /// An app that is installed.
    #[default]
    App,
    /// Files of apps that are gone.
    Leftovers,
    /// Caches and the like.
    Cleanup,
    /// Old installers and plug-ins.
    Extensions,
}

/// Everything that belongs to an app, or that the user chose in a scan.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Its id.
    pub id: PlanId,
    /// What it is about.
    pub about: About,
    /// The app, if it is about one that is installed.
    pub app_id: Option<AppId>,
    /// The name of the app. Empty if it is about more than one, or about none.
    pub app_name: String,
    /// The app's own uninstaller, which would run first.
    pub uninstaller: Option<Uninstaller>,
    /// The files and keys, the surest first.
    pub items: Vec<Item>,
    /// False if the app list has a hole. Then nothing is ticked, because an app that is missing
    /// in the list could own an item.
    pub is_list_complete: bool,
    /// Places that could not be read, as text.
    pub unreadable: Vec<String>,
    /// How many items the safety rules refused.
    pub refused: u64,
}

/// One file, folder or key.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Its id.
    pub id: ItemId,
    /// What it is. Never sent.
    #[serde(skip)]
    pub target: Target,
    /// Which file it is, to see before the removal if it is still the same. Never sent.
    #[serde(skip)]
    pub file_id: Option<FileId>,
    /// Its own name.
    pub name: String,
    /// Where it is, as text.
    pub place: String,
    /// A file or folder, or a registry key.
    pub kind: ItemKind,
    /// Why it belongs to the app.
    pub reason: Evidence,
    /// How sure that is.
    pub confidence: Confidence,
    /// Other apps with equally good evidence.
    pub shared_with: Vec<String>,
    /// If things that the user made may be in it, such as a database. Then it is not ticked.
    pub holds_data: bool,
    /// If the plan suggests to remove it.
    pub is_ticked: bool,
    /// If removing it needs administrator rights.
    pub needs_admin: bool,
}

/// What an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    /// A file or folder.
    File,
    /// A key of the registry.
    Registry,
}

/// The size of an item, sent after the plan.
#[derive(Debug, Clone, Serialize)]
pub struct ItemSize {
    /// The item.
    pub id: ItemId,
    /// Its size.
    pub size: Size,
}
