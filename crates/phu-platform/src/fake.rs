//! A made-up system for tests. It never looks at the real one.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use phu_core::actions::{Actions, HelperEnd, KeyCopy, UninstallEnd, ValueCopy};
use phu_core::elevated;
use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::extensions::Browsers;
use phu_core::features::startup::{StartupEntry, StartupFound, StartupPlace};
use phu_core::features::updates::UpdatesFound;
use phu_core::matching::rules::PlaceKind;
use phu_core::model::app::{App, AppId, AppSource, Extras, Location, RunState, Scope, Signature};
use phu_core::model::size::Size;
use phu_core::model::target::{FileId, Form, Hive, RegistryKey, Target};
use phu_core::platform::{
    AppPlace, AppsFound, CleanupPlace, FoundEntry, FullDiskAccess, Platform, SettingsPage,
    Surroundings, Uninstaller,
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
    /// Files, folders and keys that the uninstaller of any app takes away.
    pub uninstaller_removes: Vec<String>,
    /// If the uninstaller ends and the app is still there.
    pub uninstaller_fails: bool,
    /// Files that another program uses.
    pub busy: HashSet<String>,
    /// If an app is open.
    pub is_running: bool,
    /// A real, temporary folder for the made-up helper. Without it the user says no.
    pub admin: Option<PathBuf>,
    /// Programs that run, or that the system starts.
    pub used: Vec<String>,
    /// If the running programs are a secret.
    pub hides_used: bool,
    /// Apps outside the places of the list. `None` if the system cannot search.
    pub elsewhere: Option<Vec<App>>,
    /// Names of apps that are only an entry in the list.
    pub broken_apps: HashSet<String>,
    /// Places with things to clear.
    pub cleanup: Vec<CleanupPlace>,
    /// Places with installers and plug-ins.
    pub extension_places: Vec<CleanupPlace>,
    /// The extensions of its browsers.
    pub browsers: Browsers,
    /// What starts by itself.
    pub startup: Vec<StartupEntry>,
    /// If the system says that it switched something and did not do it.
    pub ignores_switches: bool,
    /// What the sources say about newer versions.
    pub updates: UpdatesFound,
    /// The pages of its internet.
    pub web: HashMap<String, String>,
    /// If the internet does not answer.
    pub is_offline: bool,
    /// How many days ago something changed.
    pub days: HashMap<String, u64>,
    /// What was changed since the start.
    pub changes: Mutex<Changes>,
}

/// What was changed on the made-up computer.
#[derive(Debug, Default)]
pub struct Changes {
    /// Where something is now, and where it was.
    pub moved: HashMap<String, String>,
    /// What is gone for good.
    pub deleted: HashSet<String>,
    /// Files that were replaced by others with the same name.
    pub replaced: HashSet<String>,
    /// Apps that are not installed any more.
    pub uninstalled: HashSet<AppId>,
    /// Apps that were installed later.
    pub installed: Vec<App>,
    /// Programs that were started later.
    pub started: Vec<String>,
    /// Startup items that were switched, the last one at the end.
    pub switched: Vec<(StartupPlace, bool)>,
    /// Pages that were opened in the browser.
    pub pages: Vec<String>,
    /// Startup items that another program took away.
    pub not_started: Vec<StartupPlace>,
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
        used_folder: None,
        recorded_size: None,
        icon: None,
        uninstall: None,
    }
}

impl FakePlatform {
    /// What was changed since the start.
    pub fn changes(&self) -> MutexGuard<'_, Changes> {
        self.changes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells if something is at this place now.
    pub fn is_there(&self, text: &str) -> bool {
        let changes = self.changes();
        let style = self.style();
        let place = comparable(text, style);
        if changes.moved.contains_key(text) {
            return true;
        }
        self.files.iter().any(|file| {
            let file = comparable(file, style);
            (file == place || is_inside(&file, &place, style)) && !is_gone(&changes, &file, style)
        })
    }

    /// Nothing is in it, and it has no sign of a folder.
    fn is_file(&self, text: &str) -> bool {
        self.files.iter().any(|file| file == text)
    }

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
        let changes = self.changes();
        let mut apps = if is_all_users {
            [&self.all_users[..], &changes.installed].concat()
        } else {
            self.current_user.clone()
        };
        apps.retain(|app| !changes.uninstalled.contains(&app.id));
        Ok(AppsFound {
            apps,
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
        if self.is_running {
            RunState::Running
        } else {
            RunState::NotRunning
        }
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
        let changes = self.changes();
        for file in &self.files {
            let whole = comparable(file, self.style());
            if !is_inside(&whole, &place, self.style()) || is_gone(&changes, &whole, self.style()) {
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

    fn exists(&self, target: &Target) -> io::Result<bool> {
        Ok(self.is_there(&Self::text(target)))
    }

    fn real_place(&self, path: &Path) -> Option<String> {
        // Follows a link above the path, but not the path itself.
        let path = path.to_str()?;
        let real = self.links.iter().find_map(|(link, place)| {
            let rest = path.strip_prefix(link.as_str())?;
            rest.starts_with(self.style().separator())
                .then(|| format!("{place}{rest}"))
        });
        Some(real.unwrap_or_else(|| path.into()))
    }

    fn facts(&self, target: &Target) -> Facts {
        let path = Self::text(target);
        let id = self.is_there(&path).then(|| {
            let changes = self.changes();
            let original = changes.moved.get(&path).unwrap_or(&path);
            let mut number = DefaultHasher::new();
            original.hash(&mut number);
            changes.replaced.contains(original).hash(&mut number);
            FileId {
                drive: 1,
                number: number.finish(),
                form: if self.is_file(original) {
                    Form::File
                } else {
                    Form::Folder
                },
            }
        });
        Facts {
            real: self.real_place(Path::new(&path)),
            id,
            ..Facts::default()
        }
    }

    fn needs_admin(&self, target: &Target) -> bool {
        let text = Self::text(target);
        !["C:\\Users\\", "/Users/", "HKCU"]
            .iter()
            .any(|start| text.starts_with(start))
    }

    fn used_programs(&self) -> io::Result<Vec<String>> {
        if self.hides_used {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok([&self.used[..], &self.changes().started].concat())
    }

    fn apps_elsewhere(&self) -> io::Result<Vec<App>> {
        self.elsewhere
            .clone()
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn is_broken(&self, app: &App) -> bool {
        self.broken_apps.contains(&app.name)
    }

    fn is_program_missing(&self, program: &Path) -> bool {
        // Only these drives are connected.
        let text = program.to_string_lossy();
        let is_connected =
            text.starts_with(r"C:\") || (text.starts_with('/') && !text.starts_with("/Volumes/"));
        is_connected && !self.is_there(&text)
    }

    fn cleanup_places(&self) -> Vec<CleanupPlace> {
        self.cleanup.clone()
    }

    fn extension_places(&self) -> Vec<CleanupPlace> {
        self.extension_places.clone()
    }

    fn browser_extensions(&self) -> Browsers {
        self.browsers.clone()
    }

    fn startup_items(&self) -> StartupFound {
        let changes = self.changes();
        let mut entries = self.startup.clone();
        entries.retain(|entry| !changes.not_started.contains(&entry.place));
        for entry in &mut entries {
            let last = changes.switched.iter().rfind(|it| it.0 == entry.place);
            if let Some((_, is_on)) = last {
                entry.state = (*is_on).into();
            }
        }
        StartupFound {
            entries,
            unreadable: Vec::new(),
        }
    }

    fn age(&self, path: &Path) -> Option<Duration> {
        let days = self.days.get(&*path.to_string_lossy())?;
        Some(Duration::from_secs(days * 24 * 60 * 60))
    }

    fn bin_size(&self) -> Size {
        Size::Known { bytes: 5 }
    }

    fn look_for_updates(
        &self,
        _apps: &[App],
        _is_cancelled: &(dyn Fn() -> bool + Sync),
    ) -> UpdatesFound {
        self.updates.clone()
    }

    fn fetch(&self, address: &str) -> io::Result<String> {
        match self.web.get(address) {
            Some(text) => Ok(text.clone()),
            None if self.is_offline => Err(io::ErrorKind::TimedOut.into()),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }

    fn open_page(&self, address: &str) -> Result<(), EngineError> {
        self.changes().pages.push(address.into());
        Ok(())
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

/// Tells if a file was taken away, alone or with a folder around it. Both must be comparable.
fn is_gone(changes: &Changes, file: &str, style: Style) -> bool {
    changes.moved.values().chain(&changes.deleted).any(|gone| {
        let gone = comparable(gone, style);
        file == gone || is_inside(file, &gone, style)
    })
}

impl Actions for FakePlatform {
    fn is_allowed(&self) -> bool {
        true
    }

    fn recycle(&self, path: &Path) -> io::Result<PathBuf> {
        let place = PathBuf::from(format!("bin:{}", path.display()));
        self.relocate(path, &place)?;
        Ok(place)
    }

    fn find_in_bin(&self, id: FileId, original: &Path) -> Option<PathBuf> {
        let place = PathBuf::from(format!("bin:{}", original.display()));
        (self.facts(&Target::File(place.clone())).id == Some(id)).then_some(place)
    }

    fn relocate(&self, from: &Path, to: &Path) -> io::Result<()> {
        let text = |path: &Path| path.to_string_lossy().into_owned();
        let (from, to) = (text(from), text(to));
        if self.busy.contains(&from) {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        if !self.is_there(&from) {
            return Err(io::ErrorKind::NotFound.into());
        }
        if self.is_there(&to) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let mut changes = self.changes();
        let original = changes.moved.remove(&from).unwrap_or(from);
        if original != to {
            changes.moved.insert(to, original);
        }
        Ok(())
    }

    fn read_key(&self, key: &RegistryKey) -> io::Result<KeyCopy> {
        let text = Self::text(&Target::RegistryKey(key.clone()));
        if self.locked.contains(&text) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(KeyCopy {
            values: vec![ValueCopy {
                name: text,
                kind: 1,
                data: String::new(),
            }],
            keys: Vec::new(),
        })
    }

    fn delete_key(&self, key: &RegistryKey) -> io::Result<()> {
        let text = Self::text(&Target::RegistryKey(key.clone()));
        self.changes().deleted.insert(text);
        Ok(())
    }

    fn write_key(&self, key: &RegistryKey, copy: &KeyCopy) -> io::Result<()> {
        let text = Self::text(&Target::RegistryKey(key.clone()));
        if self.is_there(&text) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        if *copy != self.read_key(key)? {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.changes().deleted.remove(&text);
        Ok(())
    }

    fn uninstall(
        &self,
        app: &App,
        is_cancelled: &dyn Fn() -> bool,
        _is_gone: &dyn Fn() -> bool,
    ) -> Result<UninstallEnd, EngineError> {
        if is_cancelled() {
            return Ok(UninstallEnd::Cancelled);
        }
        if self.uninstaller_fails {
            return Ok(UninstallEnd::Refused);
        }
        let mut changes = self.changes();
        changes.uninstalled.insert(app.id.clone());
        changes.deleted.extend(self.uninstaller_removes.clone());
        Ok(UninstallEnd::Ended)
    }

    fn switch_startup(&self, place: &StartupPlace, is_on: bool) -> io::Result<()> {
        if !self.ignores_switches {
            self.changes().switched.push((place.clone(), is_on));
        }
        Ok(())
    }

    fn admin_folder(&self) -> Option<PathBuf> {
        Some(self.admin.clone().unwrap_or_default())
    }

    fn run_helper(&self, request: &Path, hash: &str) -> io::Result<HelperEnd> {
        let Some(folder) = &self.admin else {
            return Ok(HelperEnd::Declined);
        };
        elevated::run(request, hash, folder, &[], self, self)?;
        Ok(HelperEnd::Finished)
    }
}
