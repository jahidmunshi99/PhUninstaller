//! What a scan without a chosen app finds: groups of items. Leftovers and Cleanup share it.

use std::time::Instant;

use serde::Serialize;
use std::collections::HashMap;

use crate::matching::rules::{Candidate, Evidence, PlaceKind};
use crate::model::size::Size;
use crate::model::target::Target;
use crate::plan::{Item, ItemId, ItemKind};
use crate::platform::{FoundEntry, Platform};
use crate::safety;
use crate::safety::paths::Protection;

/// What is cleared, and so what happens after that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    /// Files that an app makes again when it needs them.
    AppCaches,
    /// What apps wrote down about their work.
    Logs,
    /// What the system wrote down when an app crashed.
    CrashReports,
    /// Files in the folder for temporary files that nobody changed for a week.
    TemporaryFiles,
    /// Downloads and build output of developer tools.
    Developer,
    /// Files in Downloads that installed an app, or that nobody opened.
    Installers,
    /// Screen savers of macOS.
    ScreenSavers,
    /// Panes that apps added to the settings of macOS.
    SettingsPanes,
    /// Other parts that apps added to macOS or to each other.
    PlugIns,
}

/// Why the items of a group are listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum GroupKind {
    /// G-01: the user removed the app with PhUninstaller.
    Removed {
        /// The app.
        name: String,
        /// When, as ISO date and time.
        date: String,
    },
    /// G-02: Windows still lists the app, but its program and folder are gone.
    BrokenEntry {
        /// The app.
        name: String,
    },
    /// G-03: it starts a program that does not exist.
    MissingProgram {
        /// The name of the program or shortcut.
        name: String,
    },
    /// G-04: no app on this Mac has this identifier.
    NoApp {
        /// The identifier.
        name: String,
    },
    /// Nothing says whose it is. Only in Expert mode, and only one at a time.
    Unknown,
    /// Something that can be cleared or taken out, whoever it belongs to.
    Cleanup {
        /// What it is.
        category: Category,
    },
}

/// Items that belong together.
#[derive(Debug, Clone, Serialize)]
pub struct Group {
    /// Why they are listed.
    pub kind: GroupKind,
    /// The items. None is ticked.
    pub items: Vec<Item>,
}

/// Everything that one scan found.
#[derive(Debug, Clone, Default)]
pub struct Found {
    /// The groups.
    pub groups: Vec<Group>,
    /// Apps that must be closed before their caches can be cleared.
    pub open_apps: Vec<String>,
    /// The caches of those apps.
    pub in_use: Vec<Target>,
    /// False if the system could not name apps in unusual places.
    pub is_certain: bool,
    /// Places that could not be read, as text.
    pub unreadable: Vec<String>,
}

impl Found {
    /// All items of all groups.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.groups.iter().flat_map(|group| &group.items)
    }

    /// Adds an item to its group.
    pub(crate) fn add(&mut self, kind: GroupKind, item: Item) {
        match self.groups.iter_mut().find(|group| group.kind == kind) {
            Some(group) => group.items.push(item),
            None => self.groups.push(Group {
                kind,
                items: vec![item],
            }),
        }
    }
}

/// A scan that is kept, so that the interface needs only ids.
#[derive(Debug, Clone)]
pub struct KeptFound {
    /// What was found.
    pub found: Found,
    /// The sizes that were measured.
    pub sizes: HashMap<ItemId, Size>,
    /// If folders with an unknown owner were asked for.
    pub is_expert: bool,
    /// When it was found.
    pub made: Instant,
}

/// Makes an item, if the safety rules allow it.
pub(crate) fn item(
    platform: &dyn Platform,
    protection: &Protection,
    apps: &[String],
    entry: &FoundEntry,
    reason: Evidence,
) -> Option<Item> {
    let facts = platform.facts(&entry.target);
    if let Err(rule) = safety::check(&entry.target, protection, &facts, apps) {
        tracing::info!(?rule, ?reason, "The safety rules refused an item");
        return None;
    }
    Some(Item {
        id: ItemId::new(),
        name: entry.name.clone(),
        place: entry.target.to_string(),
        kind: match entry.target {
            Target::File(_) => ItemKind::File,
            Target::RegistryKey(_) => ItemKind::Registry,
        },
        confidence: reason.confidence(),
        reason,
        shared_with: Vec::new(),
        holds_data: false,
        is_ticked: false,
        needs_admin: platform.needs_admin(&entry.target),
        target: entry.target.clone(),
        file_id: facts.id,
    })
}

/// The same entry in the form that is matched.
pub(crate) fn candidate<'a>(
    entry: &'a FoundEntry,
    kind: PlaceKind,
    publisher: Option<&'a str>,
) -> Candidate<'a> {
    Candidate {
        kind,
        name: &entry.name,
        path: entry.target.to_string(),
        is_folder: entry.is_folder,
        publisher,
        starts: entry.starts.as_deref(),
    }
}
