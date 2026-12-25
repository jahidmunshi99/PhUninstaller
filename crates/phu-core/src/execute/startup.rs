//! Lists what starts by itself, and switches it off and on. Nothing is deleted.

use std::sync::PoisonError;

use uuid::Uuid;

use super::{Removals, Why};
use crate::elevated::Operation;
use crate::error::{EngineError, ErrorCode};
use crate::features::startup::{
    StartupEntry, StartupItem, StartupRow, StartupState, Switched, describe, folders,
};
use crate::jobs::JobContext;
use crate::plan::ItemId;
use crate::safety::text::Style;

impl Removals {
    /// Sends everything that starts by itself, and keeps it, so that the interface needs only ids.
    ///
    /// # Errors
    ///
    /// None now. An app list that cannot be read only means that no item names its app.
    pub fn list_startup(&self, job: &JobContext) -> Result<(), EngineError> {
        let found = self.platform.startup_items();
        let style = self
            .platform
            .surroundings()
            .map_or(Style::Unix, |it| it.protection.style);
        let apps = self
            .plans
            .apps()
            .everything()
            .map(|all| folders(self.platform.as_ref(), &all, style))
            .inspect_err(|error| tracing::warn!(%error, "The items cannot name their apps"))
            .unwrap_or_default();
        let kept: Vec<(ItemId, StartupEntry)> = found
            .entries
            .into_iter()
            .map(|entry| (ItemId::new(), entry))
            .collect();
        let mut items: Vec<StartupItem> = kept
            .iter()
            .map(|(id, entry)| describe(self.platform.as_ref(), &apps, style, id.clone(), entry))
            .collect();
        items.sort_by_key(|item| item.name.to_lowercase());
        *self.startup.lock().unwrap_or_else(PoisonError::into_inner) = kept;
        let summary = StartupRow::Summary {
            unreadable: found.unreadable,
        };
        for row in items.into_iter().map(StartupRow::Item).chain([summary]) {
            // Texts always become JSON.
            job.partial(vec![serde_json::to_value(row).unwrap_or_default()]);
        }
        Ok(())
    }

    /// Switches one item of the newest list, and reads the state back from the system.
    ///
    /// # Errors
    ///
    /// `ItemNotFound` if it is not in the list, `Busy` while something is removed,
    /// `FeatureUnavailable` in a debug build.
    pub fn switch_startup(&self, id: &ItemId, is_on: bool) -> Result<Switched, EngineError> {
        if !self.actions.is_allowed() {
            return Err(EngineError::new(
                ErrorCode::FeatureUnavailable,
                "a debug build switches nothing",
            ));
        }
        let kept = self
            .startup
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|(it, _)| it == id)
            .map(|(_, entry)| entry.clone())
            .ok_or_else(|| EngineError::new(ErrorCode::ItemNotFound, "not in the list"))?;
        // The request for the helper has one place, so only one of them can be under way.
        let _lock = self.journals.lock()?;
        let wanted = StartupState::from(is_on);
        let Some(now) = self.startup_entry(&kept) else {
            return Ok(Switched {
                state: StartupState::Unknown,
                left: Some(Why::Gone),
            });
        };
        let left = if now.command != kept.command {
            Some(Why::Changed)
        } else if now.fixed.is_some() {
            Some(Why::Protected)
        } else if now.state == wanted {
            None
        } else if now.place.needs_admin() {
            let item = Uuid::new_v4();
            let operation = Operation::SwitchStartup {
                item,
                place: now.place.clone(),
                command: now.command.clone(),
                is_on,
            };
            self.ask_helper(&Uuid::new_v4().to_string(), operation, &[item])[0]
        } else {
            let result = self.actions.switch_startup(&now.place, is_on);
            result.map_err(Why::from).err()
        };
        // Only what the system says now counts.
        let state = self
            .startup_entry(&kept)
            .map_or(StartupState::Unknown, |entry| entry.state);
        tracing::info!(?state, ?left, is_on, "A startup item was switched");
        let left = if state == wanted {
            None
        } else {
            left.or(Some(Why::Failed))
        };
        Ok(Switched { state, left })
    }

    fn startup_entry(&self, kept: &StartupEntry) -> Option<StartupEntry> {
        let entries = self.platform.startup_items().entries;
        entries.into_iter().find(|it| it.place == kept.place)
    }
}
