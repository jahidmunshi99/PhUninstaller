//! What was removed and where it is now. One file for each removal, which only grows: a line is on
//! the disk before the thing it speaks of happens. See `docs/05-SAFETY-MODEL.md`.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{EngineError, ErrorCode};
use crate::execute::Why;
use crate::features::leftovers::RemovedApp;
use crate::model::size::Size;
use crate::model::target::{FileId, Target};
use crate::plan::About;

const END: &str = "jsonl";

/// The way in which an item is taken away, and so the way back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// To the bin of the system.
    Bin,
    /// Written to a file and then deleted. For registry keys of the user.
    Saved,
    /// By the helper, to the folder that only administrators can write to.
    Quarantine,
}

/// One line of a journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "line",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Line {
    /// A removal starts.
    Begin {
        /// The app.
        app_name: String,
        /// When, as ISO date and time.
        time: String,
        /// The version of PhUninstaller.
        version: String,
        /// What it is about. Older journals are all about an app.
        #[serde(default)]
        about: About,
        /// What is known about the app, to find its leftovers later.
        #[serde(default)]
        app: Option<RemovedApp>,
    },
    /// The app's own uninstaller ran, and the app is gone from the list.
    Uninstalled,
    /// An item is about to be moved.
    Intent(Intent),
    /// It was moved.
    Done {
        /// The item.
        item: String,
        /// Where it is in the bin. Only for that method.
        place: Option<PathBuf>,
    },
    /// It was not moved.
    Failed {
        /// The item.
        item: String,
        /// Why.
        why: Why,
    },
    /// It is back at its old place.
    Returned {
        /// The item.
        item: String,
    },
    /// The user deleted it for good.
    Purged {
        /// The item.
        item: String,
    },
    /// The removal is over.
    End {
        /// If this line was added later, because PhUninstaller was stopped in the middle.
        was_interrupted: bool,
    },
}

/// What is known about an item before it is moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Intent {
    /// Its id.
    pub item: String,
    /// Its own name.
    pub name: String,
    /// What it is and where it was.
    pub target: Target,
    /// How it is taken away.
    pub method: Method,
    /// Which file it is.
    pub id: Option<FileId>,
    /// Its size.
    pub size: Size,
}

/// Where an item is, as far as the journal knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// It was about to be moved, and nothing is known after that.
    Intended,
    /// It was moved. The place is known only in the bin.
    Moved(Option<PathBuf>),
    /// It stayed.
    Left,
    /// It was put back.
    Returned,
    /// It was deleted for good.
    Purged,
}

/// An item of a removal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// What was known before.
    pub intent: Intent,
    /// Where it is.
    pub state: State,
}

/// One removal, read from its journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    /// Its id, which is also the name of the file.
    pub id: String,
    /// The app.
    pub app_name: String,
    /// What it was about.
    pub about: About,
    /// What is known about the app.
    pub app: Option<RemovedApp>,
    /// When, as ISO date and time.
    pub time: String,
    /// If the app's own uninstaller ran.
    pub uninstaller_ran: bool,
    /// If the journal has its last line.
    pub is_finished: bool,
    /// If PhUninstaller was stopped in the middle.
    pub was_interrupted: bool,
    /// The items.
    pub records: Vec<Record>,
}

/// The journals of this user.
#[derive(Debug, Clone)]
pub struct Journals {
    folder: PathBuf,
}

/// Holds off every other removal until it is dropped.
#[derive(Debug)]
pub struct Lock(#[allow(dead_code, reason = "the lock ends when the file is closed")] File);

impl Journals {
    /// Uses the given folder. It is created when something is written.
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// Makes sure that only one removal is going on, in all windows and commands of this user.
    ///
    /// # Errors
    ///
    /// `Busy` if there is another one, `JournalFailed` if the folder cannot be written.
    pub fn lock(&self) -> Result<Lock, EngineError> {
        fs::create_dir_all(&self.folder).map_err(failed)?;
        let file = File::create(self.folder.join("lock")).map_err(failed)?;
        match file.try_lock() {
            Ok(()) => Ok(Lock(file)),
            Err(TryLockError::WouldBlock) => Err(EngineError::new(
                ErrorCode::Busy,
                "another removal has the lock",
            )),
            Err(TryLockError::Error(error)) => Err(failed(error)),
        }
    }

    /// Starts the journal of a new removal.
    ///
    /// # Errors
    ///
    /// `JournalFailed` if it cannot be written.
    pub fn begin(
        &self,
        app_name: &str,
        about: About,
        app: Option<RemovedApp>,
        time: String,
    ) -> Result<Journal, EngineError> {
        fs::create_dir_all(&self.folder).map_err(failed)?;
        let id = Uuid::new_v4().to_string();
        let file = OpenOptions::new()
            .append(true)
            .create_new(true)
            .open(self.file(&id))
            .map_err(failed)?;
        let mut journal = Journal { id, file };
        journal.write(&Line::Begin {
            app_name: app_name.into(),
            time,
            version: env!("CARGO_PKG_VERSION").into(),
            about,
            app,
        })?;
        // Without this the file itself could be missing after a power failure.
        #[cfg(unix)]
        File::open(&self.folder)
            .and_then(|folder| folder.sync_all())
            .map_err(failed)?;
        Ok(journal)
    }

    /// Opens a journal to add lines.
    ///
    /// # Errors
    ///
    /// `RemovalNotFound` if there is none with this id, `JournalFailed` if it cannot be written.
    pub fn open(&self, id: &str) -> Result<Journal, EngineError> {
        let id = checked(id)?;
        let mut file = OpenOptions::new()
            .read(true)
            .append(true)
            .open(self.file(&id))
            .map_err(not_found)?;
        // After a power failure the last line can be cut off. The next one must not be glued to it.
        if file.seek(SeekFrom::End(0)).map_err(failed)? > 0 {
            let mut last = [0];
            file.seek(SeekFrom::End(-1)).map_err(failed)?;
            file.read_exact(&mut last).map_err(failed)?;
            if last != *b"\n" {
                file.write_all(b"\n").map_err(failed)?;
            }
        }
        Ok(Journal { id, file })
    }

    /// Reads one removal.
    ///
    /// # Errors
    ///
    /// `RemovalNotFound` if there is none with this id.
    pub fn read(&self, id: &str) -> Result<Removal, EngineError> {
        let id = checked(id)?;
        let text = fs::read(self.file(&id)).map_err(not_found)?;
        parse(&id, &String::from_utf8_lossy(&text)).ok_or_else(|| {
            EngineError::new(ErrorCode::RemovalNotFound, "the journal has no beginning")
        })
    }

    /// Reads all removals, the newest first, and counts the files that cannot be read.
    ///
    /// # Errors
    ///
    /// `JournalFailed` if the folder cannot be read. One that does not exist is empty.
    pub fn all(&self) -> Result<(Vec<Removal>, u64), EngineError> {
        let files = match fs::read_dir(&self.folder) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), 0)),
            files => files.map_err(failed)?,
        };
        let (mut removals, mut unreadable) = (Vec::new(), 0);
        for file in files {
            let path = file.map_err(failed)?.path();
            if path.extension().is_none_or(|end| end != END) {
                continue;
            }
            let id = path.file_stem().and_then(|name| name.to_str());
            match id.map(|id| self.read(id)) {
                Some(Ok(removal)) => removals.push(removal),
                problem => {
                    tracing::warn!(?path, ?problem, "A journal cannot be read");
                    unreadable += 1;
                }
            }
        }
        removals.sort_by(|a, b| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)));
        Ok((removals, unreadable))
    }

    fn file(&self, id: &str) -> PathBuf {
        self.folder.join(id).with_extension(END)
    }
}

/// An open journal.
#[derive(Debug)]
pub struct Journal {
    id: String,
    file: File,
}

impl Journal {
    /// The id of the removal.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Adds a line and waits until it is on the disk.
    ///
    /// # Errors
    ///
    /// `JournalFailed`. Then nothing may be moved any more.
    pub fn write(&mut self, line: &Line) -> Result<(), EngineError> {
        let mut text = serde_json::to_string(line).map_err(|error| failed(error.into()))?;
        text.push('\n');
        self.file.write_all(text.as_bytes()).map_err(failed)?;
        self.file.sync_all().map_err(failed)
    }
}

/// Writes a file so that it is either whole or not there, and waits until it is on the disk.
///
/// # Errors
///
/// If it could not be written.
pub fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let mut new = tempfile::NamedTempFile::new_in(folder)?;
    new.write_all(bytes)?;
    new.as_file().sync_all()?;
    new.persist(file)?;
    Ok(())
}

fn parse(id: &str, text: &str) -> Option<Removal> {
    let mut lines = text
        .lines()
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            serde_json::from_str::<Line>(line)
                .inspect_err(|error| tracing::warn!(id, %error, "A line of a journal is damaged"))
                .ok()
        });
    let Some(Line::Begin {
        app_name,
        time,
        about,
        app,
        ..
    }) = lines.next()
    else {
        return None;
    };
    let mut removal = Removal {
        id: id.into(),
        app_name,
        about,
        app,
        time,
        uninstaller_ran: false,
        is_finished: false,
        was_interrupted: false,
        records: Vec::new(),
    };
    for line in lines {
        let (item, state) = match line {
            Line::Begin { .. } => continue,
            Line::Uninstalled => {
                removal.uninstaller_ran = true;
                continue;
            }
            Line::End { was_interrupted } => {
                removal.is_finished = true;
                removal.was_interrupted |= was_interrupted;
                continue;
            }
            Line::Intent(intent) => {
                removal.records.push(Record {
                    intent,
                    state: State::Intended,
                });
                continue;
            }
            Line::Done { item, place } => (item, State::Moved(place)),
            Line::Failed { item, .. } => (item, State::Left),
            Line::Returned { item } => (item, State::Returned),
            Line::Purged { item } => (item, State::Purged),
        };
        if let Some(record) = removal
            .records
            .iter_mut()
            .find(|record| record.intent.item == item)
        {
            record.state = state;
        }
    }
    Some(removal)
}

/// An id becomes a file name, so it must be nothing but an id.
///
/// # Errors
///
/// `RemovalNotFound` if it is anything else.
fn checked(id: &str) -> Result<String, EngineError> {
    Uuid::parse_str(id)
        .map(|id| id.to_string())
        .map_err(|_| EngineError::new(ErrorCode::RemovalNotFound, "not an id"))
}

fn failed(error: io::Error) -> EngineError {
    EngineError::new(ErrorCode::JournalFailed, error.to_string())
}

fn not_found(error: io::Error) -> EngineError {
    if error.kind() == io::ErrorKind::NotFound {
        EngineError::new(ErrorCode::RemovalNotFound, error.to_string())
    } else {
        failed(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn intent(item: &str) -> Line {
        Line::Intent(Intent {
            item: item.into(),
            name: "Example".into(),
            target: Target::File("/a/উদাহরণ".into()),
            method: Method::Bin,
            id: None,
            size: Size::Known { bytes: 5 },
        })
    }

    #[test]
    fn a_removal_is_read_as_it_was_written() {
        let folder = tempfile::tempdir().unwrap();
        let journals = Journals::new(folder.path().join("journal"));
        assert_eq!(journals.all().unwrap(), (Vec::new(), 0));
        let mut journal = journals
            .begin("Example", About::App, None, "2026-12-24T10:00:00Z".into())
            .unwrap();
        for line in [
            Line::Uninstalled,
            intent("a"),
            Line::Done {
                item: "a".into(),
                place: Some("/bin/a".into()),
            },
            intent("b"),
            Line::Failed {
                item: "b".into(),
                why: Why::InUse,
            },
            intent("c"),
        ] {
            journal.write(&line).unwrap();
        }
        let removal = journals.read(journal.id()).unwrap();
        assert!(removal.uninstaller_ran && !removal.is_finished);
        let states: Vec<_> = removal.records.iter().map(|it| it.state.clone()).collect();
        let moved = State::Moved(Some("/bin/a".into()));
        assert_eq!(states, [moved, State::Left, State::Intended]);
    }

    #[test]
    fn a_line_that_was_cut_off_harms_no_other_line() {
        let folder = tempfile::tempdir().unwrap();
        let journals = Journals::new(folder.path());
        let id = journals
            .begin("Example", About::App, None, String::new())
            .unwrap()
            .id;
        let file = folder.path().join(&id).with_extension(END);
        let whole = fs::read(&file).unwrap();
        fs::write(&file, [&whole[..], br#"{"line":"int"#].concat()).unwrap();
        journals.open(&id).unwrap().write(&intent("a")).unwrap();
        assert_eq!(journals.read(&id).unwrap().records.len(), 1);
    }

    #[test]
    fn the_newest_comes_first_and_damaged_files_are_counted() {
        let folder = tempfile::tempdir().unwrap();
        let journals = Journals::new(folder.path());
        for time in ["2026-01-01", "2026-03-01", "2026-02-01"] {
            journals.begin(time, About::App, None, time.into()).unwrap();
        }
        fs::write(folder.path().join("x.jsonl"), "?").unwrap();
        let (all, unreadable) = journals.all().unwrap();
        let names: Vec<_> = all.iter().map(|it| &*it.app_name).collect();
        assert_eq!(names, ["2026-03-01", "2026-02-01", "2026-01-01"]);
        assert_eq!(unreadable, 1);
    }

    #[test]
    fn an_id_cannot_lead_to_another_file() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("secret.jsonl"), "").unwrap();
        let journals = Journals::new(folder.path().join("journal"));
        for id in ["../secret", "secret", "", "/etc/passwd"] {
            let code = journals.read(id).unwrap_err().code;
            assert_eq!(code, ErrorCode::RemovalNotFound, "{id}");
            assert!(journals.open(id).is_err());
        }
    }

    #[test]
    fn only_one_removal_at_a_time() {
        let folder = tempfile::tempdir().unwrap();
        let journals = Journals::new(folder.path());
        let lock = journals.lock().unwrap();
        assert_eq!(journals.lock().unwrap_err().code, ErrorCode::Busy);
        drop(lock);
        assert!(journals.lock().is_ok());
    }
}
