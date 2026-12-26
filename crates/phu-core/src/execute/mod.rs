//! Carries out a plan that the user agreed to, and puts things back.
//!
//! The order never changes: look again, check the safety rules again, write the journal, move.
//! Whatever is in doubt stays where it is, with a reason. Nothing is deleted instead of moved.

mod history;
mod startup;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::to_value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

pub use history::{History, HistoryEntry, HistoryItem, HistoryState, Returned};

use crate::actions::{Actions, HelperEnd, UninstallEnd};
use crate::elevated::{self, Operation, Request, Wanted, read_answer};
use crate::error::{EngineError, ErrorCode};
use crate::features::finder::Finder;
use crate::features::leftovers::RemovedApp;
use crate::features::startup::StartupEntry;
use crate::jobs::JobContext;
use crate::journal::{Intent, Journal, Journals, Line, Lock, Method, write_whole};
use crate::model::app::{App, RunState};
use crate::model::size::Size;
use crate::model::target::{Hive, RegistryKey, Target};
use crate::plan::store::{Kept, Plans, ids};
use crate::plan::{Item, ItemId, Plan, PlanId, builder};
use crate::platform::{Platform, Uninstaller};
use crate::safety;
use crate::safety::paths::{Facts, Protection};
use crate::safety::text::{comparable, is_inside};

/// Some uninstallers go on for a moment after they ended.
const LOOK_AGAIN: Duration = Duration::from_millis(500);
const LOOKS: usize = 60;
/// If the uninstaller says that it did nothing, there is little to wait for.
const FEW_LOOKS: usize = 6;

/// Why an item was left alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// It is not there.
    Gone,
    /// It is not the same file or folder any more.
    Changed,
    /// The safety rules protect its place.
    Protected,
    /// Another program uses it.
    InUse,
    /// The system did not allow it.
    Denied,
    /// It is too large for the bin.
    TooLarge,
    /// There is no bin for its place.
    NoBin,
    /// It is on another drive than the quarantine.
    OtherDrive,
    /// The user said no when the system asked for administrator rights.
    Declined,
    /// The helper with administrator rights did not run.
    NoHelper,
    /// Something is at the old place now, and it is not overwritten.
    Taken,
    /// The removal was stopped before its turn.
    Stopped,
    /// Anything else. The log says more.
    Failed,
}

impl From<io::Error> for Why {
    fn from(error: io::Error) -> Self {
        tracing::warn!(%error, "An item was left alone");
        match error.kind() {
            io::ErrorKind::NotFound => Self::Gone,
            io::ErrorKind::PermissionDenied => Self::Denied,
            io::ErrorKind::ResourceBusy | io::ErrorKind::ExecutableFileBusy => Self::InUse,
            io::ErrorKind::FileTooLarge => Self::TooLarge,
            io::ErrorKind::Unsupported => Self::NoBin,
            io::ErrorKind::CrossesDevices => Self::OtherDrive,
            io::ErrorKind::AlreadyExists => Self::Taken,
            _ => Self::Failed,
        }
    }
}

/// What a removal tells while it works.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RemovalRow {
    /// It begins with a part of the work.
    Step {
        /// The part.
        step: Step,
    },
    /// What happened to one item.
    Item(ItemResult),
    /// Items that were left, and items that were found only now. Nothing of it was removed; it is
    /// a new plan for a new review.
    Next {
        /// The plan.
        plan: Plan,
    },
}

/// The parts of a removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    /// The app's own uninstaller runs.
    Uninstaller,
    /// Items are moved.
    Items,
    /// The system asks for administrator rights, and the helper works.
    Admin,
}

/// What happened to one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemResult {
    /// The item.
    pub id: ItemId,
    /// Its own name.
    pub name: String,
    /// Where it was or still is.
    pub place: String,
    /// Its size.
    pub size: Size,
    /// Why it was left alone. `None` if it was moved.
    pub left: Option<Why>,
}

/// Removes apps and puts things back.
pub struct Removals {
    platform: Arc<dyn Platform>,
    actions: Arc<dyn Actions>,
    plans: Arc<Plans>,
    journals: Journals,
    finder: Arc<Finder>,
    /// The newest list of what starts by itself.
    startup: Mutex<Vec<(ItemId, StartupEntry)>>,
    /// The folder with the copies of registry keys and the requests for the helper.
    data: PathBuf,
    wait: Duration,
}

impl Removals {
    /// Uses the given system. `data` is the folder of PhUninstaller.
    pub fn new(
        platform: Arc<dyn Platform>,
        actions: Arc<dyn Actions>,
        plans: Arc<Plans>,
        data: &Path,
    ) -> Self {
        let journals = Journals::new(data.join("journal"));
        let finder = Finder::new(Arc::clone(&platform), Arc::clone(&plans), journals.clone());
        Self {
            platform,
            actions,
            plans,
            journals,
            finder: Arc::new(finder),
            startup: Mutex::default(),
            data: data.into(),
            wait: LOOK_AGAIN,
        }
    }

    /// The plans that can be carried out.
    pub fn plans(&self) -> &Arc<Plans> {
        &self.plans
    }

    /// Finds leftovers and things to clear, and turns a choice of them into a plan.
    pub fn finder(&self) -> &Arc<Finder> {
        &self.finder
    }

    /// Keeps every removal from starting for as long as the answer is held, for example while
    /// PhUninstaller is replaced by a newer version.
    ///
    /// # Errors
    ///
    /// `Busy` if a removal is going on, `JournalFailed` if the folder cannot be written.
    pub fn pause(&self) -> Result<Lock, EngineError> {
        self.journals.lock()
    }

    /// For tests, which should not wait for a made-up uninstaller.
    #[must_use]
    pub fn without_waiting(mut self) -> Self {
        self.wait = Duration::ZERO;
        self
    }

    /// Carries out a plan. The rows go to the job.
    ///
    /// # Errors
    ///
    /// `JournalFailed` stops everything, also in the middle; the history shows what was moved until
    /// then. Every other error means that no item was moved, but the app's own uninstaller may have
    /// changed something.
    pub fn execute(
        &self,
        id: &PlanId,
        items: &[ItemId],
        skip_uninstaller: bool,
        job: &JobContext,
    ) -> Result<(), EngineError> {
        if !self.actions.is_allowed() {
            return Err(EngineError::new(
                ErrorCode::FeatureUnavailable,
                "a debug build removes nothing",
            ));
        }
        let _lock = self.journals.lock()?;
        let kept = self.plans.peek(id, items)?;
        let runs_uninstaller = !skip_uninstaller
            && matches!(
                kept.plan.uninstaller,
                Some(Uninstaller::Command { .. } | Uninstaller::Store)
            );
        // An uninstaller closes its app itself or asks for it.
        let is_running = |app| self.platform.run_state(app) == RunState::Running;
        if !runs_uninstaller && kept.app.as_ref().is_some_and(is_running) {
            return Err(EngineError::new(ErrorCode::AppRunning, "it is open"));
        }
        let kept = self.plans.take(id)?;

        let mut journal = self.journals.begin(
            &kept.plan.app_name,
            kept.plan.about,
            kept.app
                .as_ref()
                .map(|app| RemovedApp::new(app, self.platform.publisher(app))),
            now(),
        )?;
        let result = self.carry_out(&kept, items, runs_uninstaller, &mut journal, job);
        let end = journal.write(&Line::End {
            was_interrupted: false,
        });
        result.and(end)
    }

    fn carry_out(
        &self,
        kept: &Kept,
        items: &[ItemId],
        runs_uninstaller: bool,
        journal: &mut Journal,
        job: &JobContext,
    ) -> Result<(), EngineError> {
        if let Some(app) = kept.app.as_ref().filter(|_| runs_uninstaller) {
            row(
                job,
                &RemovalRow::Step {
                    step: Step::Uninstaller,
                },
            );
            let end = self.actions.uninstall(app, &|| job.is_cancelled(), &|| {
                self.is_out_of_list(kept, app).unwrap_or(false)
            })?;
            if end == UninstallEnd::Cancelled {
                return Ok(());
            }
            let looks = if end == UninstallEnd::Refused {
                FEW_LOOKS
            } else {
                LOOKS
            };
            if !self.is_gone(kept, app, looks, job)? {
                return Err(EngineError::new(
                    ErrorCode::StillInstalled,
                    "the app is still in the list",
                ));
            }
            journal.write(&Line::Uninstalled)?;
        }

        let all = self.plans.everything()?;
        let protection = self.platform.surroundings()?.protection;
        let mut in_use = Vec::new();
        let (mut fresh, others, has_news) = if let Some(app) = &kept.app {
            (
                builder::build(self.platform.as_ref(), app, &all)?,
                builder::folders_of_others(app, &all, protection.style),
                !ids(&all).is_subset(&kept.known),
            )
        } else {
            // The whole scan again: a program can have been started or installed in the meantime.
            let about = kept.plan.about;
            let found = self
                .finder
                .find(about, kept.is_expert, &all, &|_| !job.is_cancelled())?;
            let plan = Plan {
                items: found.items().cloned().collect(),
                ..kept.plan.clone()
            };
            in_use = found.in_use;
            (plan, elevated::folders(&all, protection.style), true)
        };
        let check = Check {
            platform: self.platform.as_ref(),
            others,
            protection,
        };

        row(job, &RemovalRow::Step { step: Step::Items });
        let mut results = Vec::new();
        let mut for_helper = Vec::new();
        let chosen: Vec<&Item> = kept
            .plan
            .items
            .iter()
            .filter(|item| items.contains(&item.id))
            .collect();
        for item in &chosen {
            let style = check.protection.style;
            let place = comparable(&item.place, style);
            // It goes with the folder around it. Moved alone, the folder could not come back.
            let is_part = chosen.iter().any(|outer| {
                outer.id != item.id && is_inside(&place, &comparable(&outer.place, style), style)
            });
            if is_part {
                continue;
            }
            let size = kept
                .sizes
                .get(&item.id)
                .copied()
                .unwrap_or(match item.target {
                    Target::File(_) => Size::Unknown,
                    Target::RegistryKey(_) => Size::Known { bytes: 0 },
                });
            // An app that was installed after the review may own the item by now.
            let is_claimed = has_news
                && !fresh.items.iter().any(|it| {
                    it.target == item.target
                        && it
                            .shared_with
                            .iter()
                            .all(|app| item.shared_with.contains(app))
                });
            let verdict = if job.is_cancelled() {
                Err(Why::Stopped)
            } else {
                check.item(item).and(if in_use.contains(&item.target) {
                    Err(Why::InUse)
                } else if is_claimed {
                    Err(Why::Changed)
                } else {
                    Ok(())
                })
            };
            let left = match verdict {
                Err(why) => Some(why),
                Ok(()) if item.needs_admin => {
                    for_helper.push((*item, size));
                    continue;
                }
                Ok(()) => self.move_one(item, size, journal)?,
            };
            tell(job, &mut results, item, size, left);
        }
        if !for_helper.is_empty() {
            row(job, &RemovalRow::Step { step: Step::Admin });
            let answers = self.move_with_helper(&for_helper, &check.others, journal)?;
            for ((item, size), left) in for_helper.into_iter().zip(answers) {
                tell(job, &mut results, item, size, left);
            }
        }

        // What the user saw and did not choose is not offered again.
        let is_left = |item: &Item| {
            results
                .iter()
                .any(|it| it.id == item.id && !matches!(it.left, None | Some(Why::Gone)))
        };
        let mut next: Vec<Item> = kept
            .plan
            .items
            .iter()
            .filter(|it| is_left(it))
            .cloned()
            .collect();
        if runs_uninstaller {
            fresh
                .items
                .retain(|item| !kept.plan.items.iter().any(|old| old.target == item.target));
            next.append(&mut fresh.items);
        }
        if !next.is_empty() {
            for item in &mut next {
                item.id = ItemId::new();
            }
            let plan = Plan {
                id: PlanId::new(),
                items: next,
                uninstaller: None,
                is_list_complete: all.is_complete,
                ..fresh
            };
            self.plans.keep(Kept {
                plan: plan.clone(),
                app: kept.app.clone(),
                is_expert: kept.is_expert,
                known: ids(&all),
                sizes: Default::default(),
                made: std::time::Instant::now(),
            });
            row(job, &RemovalRow::Next { plan });
        }
        Ok(())
    }

    /// Looks if the app is gone, for a while.
    fn is_gone(
        &self,
        kept: &Kept,
        app: &App,
        looks: usize,
        job: &JobContext,
    ) -> Result<bool, EngineError> {
        for look in 0..looks {
            if look > 0 {
                thread::sleep(self.wait);
            }
            if self.is_out_of_list(kept, app)? {
                return Ok(true);
            }
            if job.is_cancelled() {
                break;
            }
        }
        Ok(false)
    }

    fn is_out_of_list(&self, kept: &Kept, app: &App) -> Result<bool, EngineError> {
        let all = self.plans.apps().everything()?;
        // With a new hole in the list, "not in the list" says nothing.
        let can_tell = all.is_complete || !kept.plan.is_list_complete;
        Ok(can_tell && !all.apps.iter().any(|it| it.id == app.id))
    }

    /// Moves one item with the rights of the user.
    ///
    /// # Errors
    ///
    /// Only if the journal cannot be written. Then everything stops.
    fn move_one(
        &self,
        item: &Item,
        size: Size,
        journal: &mut Journal,
    ) -> Result<Option<Why>, EngineError> {
        let method = match item.target {
            Target::File(_) => Method::Bin,
            Target::RegistryKey(_) => Method::Saved,
        };
        journal.write(&intent(item, size, method))?;
        let id = item.id.uuid().to_string();
        let moved = match &item.target {
            Target::File(path) => self.actions.recycle(path).map(Some).map_err(Why::from),
            Target::RegistryKey(key) => self.save_key(key, &self.saved(&id)).map(|()| None),
        };
        let line = match &moved {
            Ok(place) => Line::Done {
                item: id,
                place: place.clone(),
            },
            Err(why) => Line::Failed {
                item: id,
                why: *why,
            },
        };
        journal.write(&line)?;
        Ok(moved.err())
    }

    /// Writes a key to a file, reads the file back, compares it, and only then deletes the key.
    fn save_key(&self, key: &RegistryKey, file: &Path) -> Result<(), Why> {
        if key.hive != Hive::CurrentUser {
            return Err(Why::Denied);
        }
        let copy = self.actions.read_key(key)?;
        let bytes = serde_json::to_vec(&copy).map_err(|_| Why::Failed)?;
        write_whole(file, &bytes)?;
        let written = std::fs::read(file)?;
        if serde_json::from_slice(&written).ok().as_ref() != Some(&copy) {
            return Err(Why::Failed);
        }
        Ok(self.actions.delete_key(key)?)
    }

    /// The file with the copy of a registry key.
    fn saved(&self, item: &str) -> PathBuf {
        self.data.join("registry").join(item).with_extension("json")
    }

    /// Lets the helper move all items that need administrator rights, with one question.
    fn move_with_helper(
        &self,
        items: &[(&Item, Size)],
        others: &[String],
        journal: &mut Journal,
    ) -> Result<Vec<Option<Why>>, EngineError> {
        for (item, size) in items {
            journal.write(&intent(item, *size, Method::Quarantine))?;
        }
        let operation = Operation::Quarantine {
            items: items
                .iter()
                .map(|(item, _)| Wanted {
                    item: item.id.uuid(),
                    target: item.target.clone(),
                    id: item.file_id,
                })
                .collect(),
            other_apps: others.to_vec(),
        };
        let ids: Vec<Uuid> = items.iter().map(|(item, _)| item.id.uuid()).collect();
        let answers = self.ask_helper(journal.id(), operation, &ids);
        for (id, why) in ids.iter().zip(&answers) {
            let item = id.to_string();
            journal.write(&match why {
                None => Line::Done { item, place: None },
                Some(why) => Line::Failed { item, why: *why },
            })?;
        }
        Ok(answers)
    }

    /// Starts the helper once and gives its answer for every item.
    fn ask_helper(&self, removal: &str, operation: Operation, ids: &[Uuid]) -> Vec<Option<Why>> {
        let ask = || -> Result<elevated::Answer, Why> {
            let folder = self.actions.admin_folder().ok_or(Why::NoHelper)?;
            let request = Request {
                id: Uuid::new_v4(),
                removal: Uuid::parse_str(removal).map_err(|_| Why::Failed)?,
                operation,
            };
            let bytes = serde_json::to_vec(&request).map_err(|_| Why::Failed)?;
            let file = self.data.join("request.json");
            write_whole(&file, &bytes)?;
            let end = self
                .actions
                .run_helper(&file, &elevated::hash(&bytes))
                .map_err(|error| {
                    tracing::error!(%error, "The helper did not run");
                    Why::NoHelper
                });
            let _ = std::fs::remove_file(&file);
            match end? {
                HelperEnd::Declined => Err(Why::Declined),
                HelperEnd::Finished => read_answer(&folder, request.id).map_err(|error| {
                    tracing::error!(%error, "The helper gave no answer");
                    Why::NoHelper
                }),
            }
        };
        match ask() {
            Ok(answer) => ids
                .iter()
                .map(|id| answer.get(id).copied().unwrap_or(Some(Why::Failed)))
                .collect(),
            Err(why) => vec![Some(why); ids.len()],
        }
    }
}

/// The last look at an item before it is moved.
struct Check<'a> {
    platform: &'a dyn Platform,
    protection: Protection,
    others: Vec<String>,
}

impl Check<'_> {
    fn item(&self, item: &Item) -> Result<(), Why> {
        if !self.platform.exists(&item.target)? {
            return Err(Why::Gone);
        }
        let facts = self.platform.facts(&item.target);
        // S-11
        if matches!(item.target, Target::File(_))
            && (facts.id.is_none() || facts.id != item.file_id)
        {
            return Err(Why::Changed);
        }
        safety::check(&item.target, &self.protection, &facts, &self.others).map_err(|rule| {
            tracing::warn!(?rule, "The safety rules refused an item at the last moment");
            Why::Protected
        })
    }
}

/// Checks if something may be put back: the place must be free, and as safe as for a removal.
///
/// # Errors
///
/// `Taken` if something is there, `Protected` if the rules say no.
pub(crate) fn check_return(platform: &dyn Platform, target: &Target) -> Result<(), Why> {
    if platform.exists(target)? {
        return Err(Why::Taken);
    }
    let protection = platform
        .surroundings()
        .map_err(|_| Why::Protected)?
        .protection;
    let facts = match target {
        // The folder above can be gone too. Then the next one that exists says where this leads.
        Target::File(path) => Facts {
            real: path.ancestors().find_map(|folder| {
                let real = PathBuf::from(platform.real_place(folder)?);
                let rest = path.strip_prefix(folder).ok()?;
                let whole = if rest.as_os_str().is_empty() {
                    real
                } else {
                    real.join(rest)
                };
                whole.to_str().map(Into::into)
            }),
            ..Facts::default()
        },
        Target::RegistryKey(_) => Facts::default(),
    };
    safety::check(target, &protection, &facts, &[]).map_err(|_| Why::Protected)
}

fn intent(item: &Item, size: Size, method: Method) -> Line {
    Line::Intent(Intent {
        item: item.id.uuid().to_string(),
        name: item.name.clone(),
        target: item.target.clone(),
        method,
        id: item.file_id,
        size,
    })
}

fn tell(
    job: &JobContext,
    results: &mut Vec<ItemResult>,
    item: &Item,
    size: Size,
    left: Option<Why>,
) {
    let result = ItemResult {
        id: item.id.clone(),
        name: item.name.clone(),
        place: item.place.clone(),
        size,
        left,
    };
    row(job, &RemovalRow::Item(result.clone()));
    results.push(result);
}

fn row(job: &JobContext, row: &RemovalRow) {
    // Texts and numbers always become JSON.
    job.partial(vec![to_value(row).unwrap_or_default()]);
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn what_the_interface_gets_has_the_agreed_form() {
        // The tests of the interface read the same files.
        let agreed = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        let mut rows = agreed(include_str!("../../../../tests/ipc/removal-rows.json"));
        let item = |place: &str, name: &str, size, left| {
            RemovalRow::Item(ItemResult {
                id: ItemId::new(),
                name: name.into(),
                place: place.into(),
                size,
                left,
            })
        };
        let known = Size::Known { bytes: 2048 };
        let cache = r"C:\Users\Sam\AppData\Local\Example Cache";
        let sent = json!([
            RemovalRow::Step {
                step: Step::Uninstaller
            },
            item(r"C:\ProgramData\Example", "Example", known, None),
            item(cache, "Example Cache", Size::Unknown, Some(Why::InUse)),
        ]);
        for index in [1, 2] {
            rows[index]["id"] = sent[index]["id"].clone();
        }
        assert_eq!(sent, rows);

        let item = |id: &str, place: &str, size, state, is_in_quarantine| HistoryItem {
            id: id.into(),
            name: "Example".into(),
            place: place.into(),
            size,
            state,
            is_in_quarantine,
        };
        let local = r"C:\Users\Sam\AppData\Local\Example";
        let history = History {
            entries: vec![HistoryEntry {
                id: "removal".into(),
                app_name: "Example".into(),
                about: crate::plan::About::App,
                date: "2026-12-24T14:30:00Z".into(),
                uninstaller_ran: true,
                was_interrupted: false,
                items: vec![
                    item(
                        "one",
                        r"C:\ProgramData\Example",
                        known,
                        HistoryState::Moved,
                        true,
                    ),
                    item("two", local, Size::Unknown, HistoryState::Returned, false),
                ],
            }],
            unreadable: 1,
        };
        let file = agreed(include_str!("../../../../tests/ipc/history.json"));
        assert_eq!(json!(history), file);
    }
}
