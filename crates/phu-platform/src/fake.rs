//! A made-up system for tests. It never looks at the real one.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use phu_core::error::{EngineError, ErrorCode};
use phu_core::matching::rules::PlaceKind;
use phu_core::model::app::{App, AppId, AppSource, Extras, Location, RunState, Scope, Signature};
use phu_core::model::target::{Hive, RegistryKey, Target};
use phu_core::platform::{
    AppPlace, AppsFound, FoundEntry, FullDiskAccess, Platform, SettingsPage, Surroundings,
    Uninstaller,
};
use phu_core::safety::paths::Facts;
use phu_core::safety::text::{Style, comparable, is_inside};

use crate::macos;
use crate::windows::places::{self, Folders};

/// A made-up Windows with the apps that a test gives it.
#[derive(Default)]
pub struct FakePlatform {
    /// The apps for all users.
    pub all_users: Vec<App>,
    /// The apps of the user.
    pub current_user: Vec<App>,
    /// Entries that are not shown, in the part for all users.
    pub hidden: u64,
    /// Places that cannot be read.
    pub broken: Vec<AppPlace>,
    /// Folders that belong to more than one app.
    pub shared: HashSet<PathBuf>,
    /// If it is a made-up Mac.
    pub is_mac: bool,
    /// Its files, folders and keys as text. A folder is there when something is in it, or when it
    /// ends with a slash. Keys begin with `HKCU\\` or `HKLM\\`.
    pub files: Vec<String>,
    /// Folders that are links, and where they lead.
    pub links: HashMap<String, String>,
    /// The programs that shortcuts and launch agents start.
    pub starts: HashMap<String, String>,
    /// Folders that cannot be read.
    pub locked: HashSet<String>,
    /// Apps of the system, which are not in the list.
    pub hidden_apps: Vec<App>,
    /// What was opened in the file manager.
    pub opened: Mutex<Vec<PathBuf>>,
}

/// A made-up app.
pub fn app(name: &str, scope: Scope, folder: Option<&Path>) -> App {
    App {
        id: AppId::new(AppSource::WindowsRegistry, scope, name),
        name: name.into(),
        source: AppSource::WindowsRegistry,
        scope,
        version: Some("1.0".into()),
        publisher: Some("Example".into()),
        installed: Some("2026-12-24".into()),
        location: folder.map(|path| Location {
            path: path.into(),
            is_recorded: true,
        }),
        identifier: Some(name.into()),
        recorded_size: None,
        icon: None,
        uninstall: None,
    }
}

impl FakePlatform {
    fn style(&self) -> Style {
        if self.is_mac {
            Style::Unix
        } else {
            Style::Windows
        }
    }

    /// Turns the text of `files` into a target.
    pub fn target(text: &str) -> Target {
        let key = |hive, path: &str| {
            Target::RegistryKey(RegistryKey {
                hive,
                is_32_bit: false,
                path: path.into(),
            })
        };
        if let Some(path) = text.strip_prefix(r"HKCU\") {
            key(Hive::CurrentUser, path)
        } else if let Some(path) = text.strip_prefix(r"HKLM\") {
            key(Hive::AllUsers, path)
        } else {
            Target::File(text.into())
        }
    }

    /// The text of a target, in the form of `files`.
    pub fn text(target: &Target) -> String {
        match target {
            Target::File(path) => path.to_string_lossy().into_owned(),
            Target::RegistryKey(key) => {
                let hive = match key.hive {
                    Hive::CurrentUser => "HKCU",
                    Hive::AllUsers => "HKLM",
                };
                format!(r"{hive}\{}", key.path)
            }
        }
    }
}

impl Platform for FakePlatform {
    fn app_places(&self) -> &'static [AppPlace] {
        &[AppPlace::RegistryAllUsers, AppPlace::RegistryCurrentUser]
    }

    fn apps_in(&self, place: AppPlace) -> Result<AppsFound, EngineError> {
        if self.broken.contains(&place) {
            return Err(EngineError::new(ErrorCode::AppsUnreadable, "made up"));
        }
        let is_all_users = place == AppPlace::RegistryAllUsers;
        Ok(AppsFound {
            apps: if is_all_users {
                self.all_users.clone()
            } else {
                self.current_user.clone()
            },
            hidden: if is_all_users { self.hidden } else { 0 },
            unreadable: 0,
            hidden_apps: if is_all_users {
                self.hidden_apps.clone()
            } else {
                Vec::new()
            },
        })
    }

    fn extras(&self, _app: &App) -> Extras {
        Extras {
            icon: Some(b"png".to_vec()),
            ..Extras::default()
        }
    }

    fn is_shared_folder(&self, folder: &Path) -> bool {
        self.shared.contains(folder)
    }

    fn run_state(&self, _app: &App) -> RunState {
        RunState::NotRunning
    }

    fn signature(&self, _app: &App) -> Signature {
        Signature::Signed {
            by: "Example Ltd".into(),
        }
    }

    fn publisher(&self, app: &App) -> Option<String> {
        app.publisher.clone()
    }

    fn programs(&self, _app: &App) -> Vec<String> {
        Vec::new()
    }

    fn uninstaller(&self, app: &App) -> Option<Uninstaller> {
        (!self.is_mac).then(|| Uninstaller::Command {
            command: format!("{} /uninstall", app.name),
            needs_admin: app.scope == Scope::AllUsers,
        })
    }

    fn surroundings(&self) -> Result<Surroundings, EngineError> {
        Ok(if self.is_mac {
            macos::places::surroundings("/Users/sam", Vec::new())
        } else {
            places::surroundings(&Folders::made_up(), Vec::new())
        })
    }

    fn look_in(&self, target: &Target, _kind: PlaceKind) -> io::Result<Vec<FoundEntry>> {
        if matches!(target, Target::RegistryKey(key) if key.is_32_bit) {
            return Ok(Vec::new());
        }
        let folder = Self::text(target);
        if self.locked.contains(&folder) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let sign = self.style().separator();
        let place = comparable(&folder, self.style());
        let mut found: Vec<FoundEntry> = Vec::new();
        for file in &self.files {
            if !is_inside(&comparable(file, self.style()), &place, self.style()) {
                continue;
            }
            let rest = &file[folder.len() + 1..];
            let (name, inner) = rest
                .split_once(sign)
                .map_or((rest, None), |(name, inner)| (name, Some(inner)));
            let path = &file[..folder.len() + 1 + name.len()];
            if let Some(known) = found.iter_mut().find(|it| it.name == name) {
                known.is_folder |= inner.is_some() && !self.links.contains_key(path);
                continue;
            }
            let entry = Self::target(path);
            found.push(FoundEntry {
                name: name.into(),
                is_folder: (inner.is_some() || matches!(entry, Target::RegistryKey(_)))
                    && !self.links.contains_key(path),
                starts: self.starts.get(path).map(PathBuf::from),
                target: entry,
            });
        }
        Ok(found)
    }

    fn facts(&self, target: &Target) -> Facts {
        let path = Self::text(target);
        // Follows a link above the path, but not the path itself.
        let real = self
            .links
            .iter()
            .find_map(|(link, place)| {
                let rest = path.strip_prefix(link.as_str())?;
                rest.starts_with(self.style().separator())
                    .then(|| format!("{place}{rest}"))
            })
            .unwrap_or(path);
        Facts {
            real: Some(real),
            ..Facts::default()
        }
    }

    fn needs_admin(&self, target: &Target) -> bool {
        let text = Self::text(target);
        !["C:\\Users\\", "/Users/", "HKCU"]
            .iter()
            .any(|start| text.starts_with(start))
    }

    fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError> {
        self.opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(path.into());
        Ok(())
    }

    fn full_disk_access(&self) -> FullDiskAccess {
        FullDiskAccess::NotNeeded
    }

    fn open_settings(&self, _page: SettingsPage) -> Result<(), EngineError> {
        Err(EngineError::new(ErrorCode::OpenFailed, "made up"))
    }
}
