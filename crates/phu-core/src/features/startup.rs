//! Programs that start with the computer or when the user signs in. They are switched off and on,
//! and never removed. `execute::Removals` keeps the list and switches.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::apps::Everything;
use crate::execute::Why;
use crate::model::app::Scope;
use crate::model::target::Hive;
use crate::plan::ItemId;
use crate::platform::Platform;
use crate::safety::text::{Style, comparable, is_inside};

/// Where the system keeps an item. It stays in the engine and the request for the helper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum StartupPlace {
    /// A value of a `Run` key of Windows.
    RunKey {
        /// The part of the registry.
        hive: Hive,
        /// If it is in the view for 32-bit programs.
        is_32_bit: bool,
        /// The name of the value.
        name: String,
    },
    /// A file in a startup folder of Windows.
    StartupFolder {
        /// The folder of this user, or that of all users.
        hive: Hive,
        /// The name of the file.
        name: String,
    },
    /// A startup task of a Store package.
    StoreTask {
        /// The family name of the package.
        package: String,
        /// The name of the task.
        name: String,
    },
    /// A launch agent of macOS. Its switch counts for this user, wherever its file is.
    Agent {
        /// The name in `launchd`.
        label: String,
        /// Its file.
        file: PathBuf,
    },
    /// A launch daemon of macOS, which runs for the whole computer.
    Daemon {
        /// The name in `launchd`.
        label: String,
        /// Its file.
        file: PathBuf,
    },
}

impl StartupPlace {
    /// Tells if only an administrator may switch it.
    pub fn needs_admin(&self) -> bool {
        match self {
            Self::RunKey { hive, .. } | Self::StartupFolder { hive, .. } => *hive == Hive::AllUsers,
            Self::StoreTask { .. } | Self::Agent { .. } => false,
            Self::Daemon { .. } => true,
        }
    }

    fn source(&self) -> StartupSource {
        match self {
            Self::RunKey { .. } => StartupSource::Registry,
            Self::StartupFolder { .. } => StartupSource::Folder,
            Self::StoreTask { .. } => StartupSource::Store,
            Self::Agent { .. } => StartupSource::Agent,
            Self::Daemon { .. } => StartupSource::Daemon,
        }
    }
}

/// The kind of place, in a form for the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupSource {
    /// A `Run` key.
    Registry,
    /// A startup folder.
    Folder,
    /// A Store package.
    Store,
    /// A launch agent.
    Agent,
    /// A launch daemon.
    Daemon,
}

/// If an item starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupState {
    /// It starts.
    On,
    /// It was switched off.
    Off,
    /// The system did not say.
    Unknown,
}

impl From<bool> for StartupState {
    fn from(is_on: bool) -> Self {
        if is_on { Self::On } else { Self::Off }
    }
}

/// Why PhUninstaller cannot switch an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fixed {
    /// Windows lets only its own settings switch the tasks of Store packages.
    Store,
    /// An administrator or a rule of the organization decides.
    Policy,
    /// It has no name, or one that the system would not find again.
    NoName,
    /// The system did not tell its state, so it could not be checked after the switch.
    NoState,
}

/// An item as the system describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupEntry {
    /// Where it is.
    pub place: StartupPlace,
    /// Its name.
    pub name: String,
    /// What it starts, only to be shown.
    pub command: Option<String>,
    /// The program, if it could be read from the command.
    pub program: Option<PathBuf>,
    /// For whom it starts.
    pub scope: Scope,
    /// If it starts now.
    pub state: StartupState,
    /// False if it starts only when something needs it.
    pub is_at_start: bool,
    /// Why it cannot be switched.
    pub fixed: Option<Fixed>,
}

/// Everything that the system starts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartupFound {
    /// The items.
    pub entries: Vec<StartupEntry>,
    /// Places or files that could not be read, as text.
    pub unreadable: Vec<String>,
}

/// What the scan sends to the interface.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum StartupRow {
    /// One item.
    Item(StartupItem),
    /// What could not be read.
    Summary {
        /// Places or files, as text.
        unreadable: Vec<String>,
    },
}

/// One item in a form for the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    /// Its id.
    pub id: ItemId,
    /// Its name.
    pub name: String,
    /// The installed app that it belongs to, if that is known.
    pub app: Option<String>,
    /// What it starts.
    pub command: Option<String>,
    /// The kind of place it is in.
    pub source: StartupSource,
    /// For whom it starts.
    pub scope: Scope,
    /// If it starts now.
    pub state: StartupState,
    /// False if it starts only when something needs it.
    pub is_at_start: bool,
    /// If its program does not exist.
    pub is_missing: bool,
    /// If switching it needs administrator rights.
    pub needs_admin: bool,
    /// Why it cannot be switched.
    pub fixed: Option<Fixed>,
}

/// What came out of a switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Switched {
    /// The state, read from the system after the switch.
    pub state: StartupState,
    /// Why it is not what the user wanted.
    pub left: Option<Why>,
}

/// Puts an item into the form for the interface.
pub(crate) fn describe(
    platform: &dyn Platform,
    apps: &[(String, String)],
    style: Style,
    id: ItemId,
    entry: &StartupEntry,
) -> StartupItem {
    let program = entry.program.as_deref();
    let path = program.map(|it| comparable(&it.to_string_lossy(), style));
    // The innermost folder counts, because an app can be inside the folder of another one.
    let app = path.and_then(|path| {
        apps.iter()
            .filter(|(folder, _)| is_inside(&path, folder, style))
            .max_by_key(|(folder, _)| folder.len())
            .map(|(_, name)| name.clone())
    });
    StartupItem {
        id,
        name: entry.name.clone(),
        app,
        command: entry.command.clone(),
        source: entry.place.source(),
        scope: entry.scope,
        state: entry.state,
        is_at_start: entry.is_at_start,
        is_missing: program.is_some_and(|it| platform.is_program_missing(it)),
        needs_admin: entry.place.needs_admin(),
        fixed: entry.fixed,
    }
}

/// The folders of all apps with a folder of their own, and their names.
pub(crate) fn folders(
    platform: &dyn Platform,
    all: &Everything,
    style: Style,
) -> Vec<(String, String)> {
    all.apps
        .iter()
        .filter_map(|app| {
            let folder = &app.location.as_ref()?.path;
            (!platform.is_shared_folder(folder)).then(|| {
                let folder = comparable(&folder.to_string_lossy(), style);
                (folder, app.name.clone())
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn what_the_interface_gets_has_the_agreed_form() {
        let item = StartupItem {
            id: ItemId::new(),
            name: "Tidal Chat".into(),
            app: Some("Tidal Chat".into()),
            command: Some(r#""C:\Program Files\Tidal Chat\chat.exe" --quiet"#.into()),
            source: StartupSource::Registry,
            scope: Scope::AllUsers,
            state: StartupState::On,
            is_at_start: true,
            is_missing: false,
            needs_admin: true,
            fixed: None,
        };
        let store = StartupItem {
            name: "Harbor Phone".into(),
            app: None,
            command: None,
            source: StartupSource::Store,
            scope: Scope::CurrentUser,
            state: StartupState::Off,
            needs_admin: false,
            fixed: Some(Fixed::Store),
            ..item.clone()
        };
        let mut sent = json!([
            StartupRow::Item(item),
            StartupRow::Item(store),
            StartupRow::Summary {
                unreadable: vec![r"C:\ProgramData\Startup".into()]
            }
        ]);
        // The ids are new every time.
        sent[0]["id"] = json!("00000000-0000-0000-0000-000000000001");
        sent[1]["id"] = json!("00000000-0000-0000-0000-000000000002");
        let file = include_str!("../../../../tests/ipc/startup-rows.json");
        assert_eq!(sent, serde_json::from_str::<Value>(file).unwrap());
    }
}
