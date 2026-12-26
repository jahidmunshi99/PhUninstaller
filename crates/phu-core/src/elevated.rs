//! What the helper with administrator rights does. The list is short and fixed: move to the
//! quarantine, put back from it, delete from it, switch a startup item. The helper believes nothing that the request says
//! about safety; it runs the rules again itself. See `docs/05-SAFETY-MODEL.md`.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::actions::{Actions, KeyCopy};
use crate::execute::{Why, check_return};
use crate::features::apps::Everything;
use crate::features::startup::StartupPlace;
use crate::journal::write_whole;
use crate::matching::names::Names;
use crate::model::target::{FileId, Hive, Target};
use crate::platform::Platform;
use crate::safety;
use crate::safety::text::Style;

/// The folder below the helper's own one, which nobody else can even look into.
pub const QUARANTINE: &str = "Quarantine";
/// The folder with the answers, which everybody can read and only administrators can write.
pub const ANSWERS: &str = "Answers";

const RECORD: &str = "record.json";
const CONTENT: &str = "content";
/// More than any real request. A larger file is a mistake or an attack.
const MAX_REQUEST: u64 = 16 * 1024 * 1024;

/// What the app asks of the helper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    /// Its id, which names the answer.
    pub id: Uuid,
    /// The removal.
    pub removal: Uuid,
    /// What to do.
    pub operation: Operation,
}

/// Everything the helper can do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Operation {
    /// Move items to the quarantine.
    Quarantine {
        /// The items.
        items: Vec<Wanted>,
        /// The folders of all other apps that the app knows of.
        other_apps: Vec<String>,
    },
    /// Put items back. Their places are taken from the quarantine and not from the request.
    PutBack {
        /// Their ids.
        items: Vec<Uuid>,
    },
    /// Delete items for good.
    Purge {
        /// Their ids.
        items: Vec<Uuid>,
    },
    /// Switch a startup item for all users.
    SwitchStartup {
        /// Its id.
        item: Uuid,
        /// Where it is. The helper looks for it in the list of the system.
        place: StartupPlace,
        /// What it started when the user saw it.
        command: Option<String>,
        /// If it is switched on.
        is_on: bool,
    },
}

/// An item to move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Wanted {
    /// Its id.
    pub item: Uuid,
    /// What it is.
    pub target: Target,
    /// Which file it was when the user saw it.
    pub id: Option<FileId>,
}

/// What the helper did with each item: nothing to say, or why it left it alone.
pub type Answer = BTreeMap<Uuid, Option<Why>>;

/// What the quarantine remembers about an item.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Record {
    target: Target,
    id: Option<FileId>,
    key: Option<KeyCopy>,
}

/// The hash that ties a request to the start of the helper.
pub fn hash(request: &[u8]) -> String {
    Sha256::digest(request)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Carries out a request and writes the answer. `folder` must be a folder that only administrators
/// can write to. `installed` are the folders of the apps that the helper found itself.
///
/// # Errors
///
/// If the request is not the one that the user agreed to, or is not valid. Then nothing happened.
pub fn run(
    request: &Path,
    expected_hash: &str,
    folder: &Path,
    installed: &[String],
    platform: &dyn Platform,
    actions: &dyn Actions,
) -> io::Result<()> {
    let refuse = |why: &str| io::Error::new(io::ErrorKind::InvalidData, why);
    if fs::metadata(request)?.len() > MAX_REQUEST {
        return Err(refuse("the request is too large"));
    }
    // Read once: what is checked is what is used, even if the file changes now.
    let bytes = fs::read(request)?;
    if hash(&bytes) != expected_hash {
        return Err(refuse("the request was changed"));
    }
    let request: Request = serde_json::from_slice(&bytes)?;
    let helper = Helper {
        shelf: folder.join(QUARANTINE).join(request.removal.to_string()),
        platform,
        actions,
    };
    let answer: Answer = match request.operation {
        Operation::Quarantine {
            items,
            mut other_apps,
        } => {
            other_apps.extend_from_slice(installed);
            items
                .iter()
                .map(|wanted| (wanted.item, helper.quarantine(wanted, &other_apps).err()))
                .collect()
        }
        Operation::PutBack { items } => items
            .into_iter()
            .map(|item| (item, helper.put_back(item).err()))
            .collect(),
        Operation::Purge { items } => items
            .into_iter()
            .map(|item| (item, helper.purge(item).err()))
            .collect(),
        Operation::SwitchStartup {
            item,
            place,
            command,
            is_on,
        } => [(item, helper.switch(&place, command.as_ref(), is_on).err())].into(),
    };
    // An empty folder says nothing and is only in the way.
    let _ = fs::remove_dir(&helper.shelf);
    let answers = folder.join(ANSWERS);
    // Old answers go one by one. The folder itself stays, because a new one would belong to somebody
    // else on some computers, and the helper would not trust it the next time.
    for old in fs::read_dir(&answers).into_iter().flatten().flatten() {
        let _ = fs::remove_file(old.path());
    }
    write_answer(&answers, request.id, &answer)
}

/// The folders of all apps, which nothing that is removed may contain.
pub fn folders(all: &Everything, style: Style) -> Vec<String> {
    let apps = all.apps.iter().chain(&all.hidden);
    apps.flat_map(|app| Names::new(app, &[], style).needed_folders())
        .collect()
}

fn write_answer(folder: &Path, id: Uuid, answer: &Answer) -> io::Result<()> {
    // Not through a temporary file: that one would be readable only by its owner.
    fs::create_dir_all(folder)?;
    fs::write(folder.join(answer_name(id)), serde_json::to_vec(answer)?)
}

/// Reads the answer to a request.
///
/// # Errors
///
/// If there is none.
pub fn read_answer(folder: &Path, id: Uuid) -> io::Result<Answer> {
    let bytes = fs::read(folder.join(ANSWERS).join(answer_name(id)))?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn answer_name(id: Uuid) -> String {
    format!("{id}.json")
}

struct Helper<'a> {
    /// The part of the quarantine for this removal.
    shelf: PathBuf,
    platform: &'a dyn Platform,
    actions: &'a dyn Actions,
}

impl Helper<'_> {
    fn quarantine(&self, wanted: &Wanted, other_apps: &[String]) -> Result<(), Why> {
        let target = &wanted.target;
        if !self.platform.exists(target).map_err(|_| Why::Failed)? {
            return Err(Why::Gone);
        }
        let protection = self
            .platform
            .surroundings()
            .map_err(|_| Why::Protected)?
            .protection;
        let facts = self.platform.facts(target);
        safety::check(target, &protection, &facts, other_apps).map_err(|rule| {
            tracing::warn!(?rule, "The helper refused an item");
            Why::Protected
        })?;
        let folder = self.shelf.join(wanted.item.to_string());
        if folder.exists() {
            return Err(Why::Failed);
        }
        let result = match target {
            Target::File(path) => {
                if facts.id.is_none() || facts.id != wanted.id {
                    return Err(Why::Changed);
                }
                self.move_file(path, wanted, &folder)
            }
            Target::RegistryKey(key) if key.hive == Hive::AllUsers => (|| {
                let copy = self.actions.read_key(key).map_err(Why::from)?;
                let record = self.write_record(&folder, wanted, Some(copy.clone()))?;
                if record.key.as_ref() != Some(&copy) {
                    return Err(Why::Failed);
                }
                self.actions.delete_key(key).map_err(Why::from)
            })(),
            Target::RegistryKey(_) => Err(Why::Protected),
        };
        // Only the record can be there. A key that was deleted in part keeps its copy.
        if result.is_err() && matches!(target, Target::File(_)) && !folder.join(CONTENT).exists() {
            let _ = fs::remove_dir_all(&folder);
        }
        result
    }

    fn move_file(&self, path: &Path, wanted: &Wanted, folder: &Path) -> Result<(), Why> {
        self.write_record(folder, wanted, None)?;
        let content = folder.join(CONTENT);
        self.actions.relocate(path, &content).map_err(Why::from)?;
        // Somebody could have put a link into the way between the check and the move. Then the
        // wrong thing was moved, and it goes back at once.
        if self.platform.facts(&Target::File(content.clone())).id == wanted.id {
            return Ok(());
        }
        let _ = self.actions.relocate(&content, path);
        Err(Why::Changed)
    }

    /// Writes the record and reads it back.
    fn write_record(
        &self,
        folder: &Path,
        wanted: &Wanted,
        key: Option<KeyCopy>,
    ) -> Result<Record, Why> {
        let record = Record {
            target: wanted.target.clone(),
            id: wanted.id,
            key,
        };
        let bytes = serde_json::to_vec(&record).map_err(|_| Why::Failed)?;
        write_whole(&folder.join(RECORD), &bytes).map_err(Why::from)?;
        read_record(folder)
    }

    fn put_back(&self, item: Uuid) -> Result<(), Why> {
        let folder = self.shelf.join(item.to_string());
        let record = read_record(&folder)?;
        match (&record.target, &record.key) {
            (Target::File(path), _) => {
                let content = folder.join(CONTENT);
                if self.platform.facts(&Target::File(content.clone())).id != record.id {
                    return Err(Why::Gone);
                }
                check_return(self.platform, &record.target)?;
                self.actions.relocate(&content, path).map_err(Why::from)?;
            }
            (Target::RegistryKey(key), Some(copy)) => {
                check_return(self.platform, &record.target)?;
                self.actions.write_key(key, copy).map_err(Why::from)?;
            }
            (Target::RegistryKey(_), None) => return Err(Why::Failed),
        }
        let _ = fs::remove_dir_all(&folder);
        Ok(())
    }

    /// Switches only what the system itself lists, and only what needs these rights.
    fn switch(
        &self,
        place: &StartupPlace,
        command: Option<&String>,
        is_on: bool,
    ) -> Result<(), Why> {
        let entries = self.platform.startup_items().entries;
        let entry = entries
            .into_iter()
            .find(|entry| entry.place == *place)
            .ok_or(Why::Gone)?;
        if entry.fixed.is_some() || !place.needs_admin() {
            return Err(Why::Protected);
        }
        if entry.command.as_ref() != command {
            return Err(Why::Changed);
        }
        self.actions.switch_startup(place, is_on).map_err(Why::from)
    }

    /// The only place in PhUninstaller that deletes files for good. It can only reach the
    /// quarantine, because the path is made of two ids.
    fn purge(&self, item: Uuid) -> Result<(), Why> {
        let folder = self.shelf.join(item.to_string());
        fs::remove_dir_all(folder).map_err(Why::from)
    }
}

fn read_record(folder: &Path) -> Result<Record, Why> {
    let bytes = fs::read(folder.join(RECORD)).map_err(Why::from)?;
    serde_json::from_slice(&bytes).map_err(|_| Why::Failed)
}
