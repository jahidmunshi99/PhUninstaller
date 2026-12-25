//! What was removed, and the way back.

use std::fs;

use serde::Serialize;
use uuid::Uuid;

use super::{Removals, Why, check_return};
use crate::elevated::Operation;
use crate::error::{EngineError, ErrorCode};
use crate::journal::{Intent, Line, Method, Removal, State};
use crate::model::size::Size;
use crate::model::target::Target;
use crate::plan::About;

/// All removals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    /// The removals, the newest first.
    pub entries: Vec<HistoryEntry>,
    /// How many journals could not be read.
    pub unreadable: u64,
}

/// One removal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    /// Its id.
    pub id: String,
    /// The app.
    pub app_name: String,
    /// What it was about.
    pub about: About,
    /// When, as ISO date and time.
    pub date: String,
    /// If the app's own uninstaller ran.
    pub uninstaller_ran: bool,
    /// If PhUninstaller was stopped in the middle.
    pub was_interrupted: bool,
    /// What was moved.
    pub items: Vec<HistoryItem>,
}

/// One item that was moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    /// Its id.
    pub id: String,
    /// Its own name.
    pub name: String,
    /// Where it was.
    pub place: String,
    /// Its size.
    pub size: Size,
    /// Where it is now.
    pub state: HistoryState,
    /// If it is in the quarantine, where the user cannot see it.
    pub is_in_quarantine: bool,
}

/// Where an item is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HistoryState {
    /// It can be put back.
    Moved,
    /// It was put back.
    Returned,
    /// It was deleted for good, by the user.
    Gone,
}

/// What happened when an item should be put back or deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Returned {
    /// The item.
    pub id: String,
    /// Why nothing happened. `None` if it worked.
    pub left: Option<Why>,
}

impl Removals {
    /// Everything that was removed.
    ///
    /// # Errors
    ///
    /// `JournalFailed` if the folder with the journals cannot be read.
    pub fn history(&self) -> Result<History, EngineError> {
        let (removals, unreadable) = self.journals.all()?;
        let entries = removals
            .into_iter()
            .map(|removal| self.entry(removal))
            // A removal that did nothing, for example because the user said no.
            .filter(|entry| entry.uninstaller_ran || !entry.items.is_empty())
            .collect();
        Ok(History {
            entries,
            unreadable,
        })
    }

    fn entry(&self, removal: Removal) -> HistoryEntry {
        let items = removal
            .records
            .into_iter()
            .filter_map(|record| {
                let state = match record.state {
                    State::Moved(_) if self.is_there(&record.intent, &record.state) => {
                        HistoryState::Moved
                    }
                    // Also if the user took it out of the bin with the file manager.
                    State::Moved(_) if self.is_at_home(&record.intent) => HistoryState::Returned,
                    State::Moved(_) | State::Purged => HistoryState::Gone,
                    State::Returned => HistoryState::Returned,
                    State::Left | State::Intended => return None,
                };
                Some(HistoryItem {
                    is_in_quarantine: record.intent.method == Method::Quarantine,
                    id: record.intent.item,
                    name: record.intent.name,
                    place: record.intent.target.to_string(),
                    size: record.intent.size,
                    state,
                })
            })
            .collect();
        HistoryEntry {
            id: removal.id,
            app_name: removal.app_name,
            about: removal.about,
            date: removal.time,
            uninstaller_ran: removal.uninstaller_ran,
            was_interrupted: removal.was_interrupted,
            items,
        }
    }

    /// Tells if a file is at its old place.
    fn is_at_home(&self, intent: &Intent) -> bool {
        matches!(intent.target, Target::File(_))
            && intent.id.is_some()
            && self.platform.facts(&intent.target).id == intent.id
    }

    /// Tells if a moved item is still where it was moved to.
    fn is_there(&self, intent: &Intent, state: &State) -> bool {
        match (intent.method, state) {
            (Method::Bin, State::Moved(Some(place))) => {
                let id = self.platform.facts(&Target::File(place.clone())).id;
                id.is_some() && id == intent.id
            }
            (Method::Bin, _) => false,
            (Method::Saved, _) => self.saved(&intent.item).is_file(),
            // Only the helper can look there. It says so if something is missing.
            (Method::Quarantine, _) => true,
        }
    }

    /// Puts items back where they were. Nothing is ever overwritten.
    ///
    /// # Errors
    ///
    /// `RemovalNotFound` or `ItemNotFound` for unknown ids, `Busy` during a removal,
    /// `JournalFailed` if it cannot be written down.
    pub fn put_back(&self, removal: &str, items: &[String]) -> Result<Vec<Returned>, EngineError> {
        self.act(removal, items, false)
    }

    /// Deletes items of the quarantine for good.
    ///
    /// # Errors
    ///
    /// The same as for `put_back`. An item that is not in the quarantine is not found.
    pub fn purge(&self, removal: &str, items: &[String]) -> Result<Vec<Returned>, EngineError> {
        self.act(removal, items, true)
    }

    fn act(
        &self,
        removal: &str,
        items: &[String],
        is_purge: bool,
    ) -> Result<Vec<Returned>, EngineError> {
        if !self.actions.is_allowed() {
            return Err(EngineError::new(
                ErrorCode::FeatureUnavailable,
                "a debug build changes nothing",
            ));
        }
        let _lock = self.journals.lock()?;
        let known = self.journals.read(removal)?;
        let mut chosen = Vec::new();
        for item in items {
            let record = known
                .records
                .iter()
                .find(|it| it.intent.item == *item && matches!(it.state, State::Moved(_)))
                .filter(|it| !is_purge || it.intent.method == Method::Quarantine)
                .ok_or_else(|| EngineError::new(ErrorCode::ItemNotFound, item))?;
            chosen.push(record);
        }
        let mut journal = self.journals.open(removal)?;
        let line = |item: &str| {
            let item = item.to_owned();
            if is_purge {
                Line::Purged { item }
            } else {
                Line::Returned { item }
            }
        };
        let mut results = Vec::new();
        let (for_helper, own): (Vec<_>, Vec<_>) = chosen
            .into_iter()
            .partition(|it| it.intent.method == Method::Quarantine);
        for record in own {
            let left = self.put_one_back(&record.intent, &record.state).err();
            if left.is_none() {
                journal.write(&line(&record.intent.item))?;
            }
            results.push((record.intent.item.clone(), left));
        }
        if !for_helper.is_empty() {
            let ids: Vec<Uuid> = for_helper
                .iter()
                .filter_map(|it| Uuid::parse_str(&it.intent.item).ok())
                .collect();
            let operation = if is_purge {
                Operation::Purge { items: ids.clone() }
            } else {
                Operation::PutBack { items: ids.clone() }
            };
            let answers = self.ask_helper(&known.id, operation, &ids);
            for (id, left) in ids.iter().map(Uuid::to_string).zip(answers) {
                if left.is_none() {
                    journal.write(&line(&id))?;
                }
                results.push((id, left));
            }
        }
        Ok(results
            .into_iter()
            .map(|(id, left)| Returned { id, left })
            .collect())
    }

    fn put_one_back(&self, intent: &Intent, state: &State) -> Result<(), Why> {
        if !self.is_there(intent, state) {
            return Err(Why::Gone);
        }
        check_return(self.platform.as_ref(), &intent.target)?;
        match (&intent.target, state) {
            (Target::File(path), State::Moved(Some(place))) => {
                Ok(self.actions.relocate(place, path)?)
            }
            (Target::RegistryKey(key), _) => {
                let bytes = fs::read(self.saved(&intent.item))?;
                let copy = serde_json::from_slice(&bytes).map_err(|_| Why::Failed)?;
                Ok(self.actions.write_key(key, &copy)?)
            }
            (Target::File(_), _) => Err(Why::Gone),
        }
    }

    /// Completes the journals of removals that were stopped in the middle, for example by a power
    /// failure. It only looks at the disk and writes journals. Call it once at the start.
    ///
    /// # Errors
    ///
    /// `Busy` if a removal is going on somewhere else, `JournalFailed` if a journal cannot be
    /// written.
    pub fn recover(&self) -> Result<(), EngineError> {
        let _lock = self.journals.lock()?;
        for removal in self.journals.all()?.0 {
            if removal.is_finished {
                continue;
            }
            let mut journal = self.journals.open(&removal.id)?;
            for record in &removal.records {
                if record.state != State::Intended {
                    continue;
                }
                let item = record.intent.item.clone();
                journal.write(&match self.find(&record.intent) {
                    Some(place) => Line::Done { item, place },
                    None => Line::Failed {
                        item,
                        why: Why::Stopped,
                    },
                })?;
            }
            journal.write(&Line::End {
                was_interrupted: true,
            })?;
        }
        Ok(())
    }

    /// Finds out if an item was moved, and where to. `None` if it is still at its place.
    fn find(&self, intent: &Intent) -> Option<Option<std::path::PathBuf>> {
        let is_at_home = match &intent.target {
            Target::File(_) => self.is_at_home(intent),
            // In doubt it is still there.
            Target::RegistryKey(_) => self.platform.exists(&intent.target).unwrap_or(true),
        };
        if is_at_home {
            return None;
        }
        match (intent.method, &intent.target, intent.id) {
            (Method::Bin, Target::File(path), Some(id)) => Some(self.actions.find_in_bin(id, path)),
            _ => Some(None),
        }
    }
}
