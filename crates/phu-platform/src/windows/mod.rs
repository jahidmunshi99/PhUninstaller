//! Windows 11.

pub mod approval;
#[cfg(windows)]
pub mod changes;
pub mod entry;
#[cfg(windows)]
mod icon;
pub mod places;
#[cfg(windows)]
mod registry;
pub mod shared;
pub mod shortcut;
#[cfg(windows)]
mod signature;
#[cfg(windows)]
pub mod startup;
#[cfg(windows)]
mod store;
#[cfg(windows)]
pub mod uninstaller;
pub mod winget;
#[cfg(windows)]
#[allow(
    dead_code,
    missing_docs,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unsafe_code,
    clippy::all,
    reason = "made by a program"
)]
mod winget_bindings;

#[cfg(windows)]
pub use system::Windows;

#[cfg(windows)]
mod system {
    use std::ffi::OsStr;
    use std::io;
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;

    use phu_core::error::{EngineError, ErrorCode};
    use phu_core::features::extensions::Browsers;
    use phu_core::features::startup::StartupFound;
    use phu_core::features::updates::{UpdatesFound, is_web_page};
    use phu_core::matching::rules::PlaceKind;
    use phu_core::model::app::Scope;
    use phu_core::model::app::{App, AppSource, Extras, RunState, Signature};
    use phu_core::model::size::Size;
    use phu_core::model::target::{Hive, Target};
    use phu_core::platform::{
        AppPlace, AppsFound, CleanupPlace, FoundEntry, FullDiskAccess, Platform, SettingsPage,
        Surroundings, Uninstaller,
    };
    use phu_core::safety::paths::Facts;
    use phu_core::safety::text::{Style, comparable, is_inside};

    use super::places::{self, Folders};
    use super::shared::SharedFolders;
    use super::{entry, icon, registry, shortcut, signature, startup, store, winget};
    use crate::{browsers, cleanup, own_folders, running, tree, web};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// Windows 11.
    pub struct Windows {
        shared: SharedFolders,
        folders: Option<Folders>,
    }

    impl Windows {
        /// Asks Windows for its folders.
        pub fn new() -> Self {
            store::join_apartment();
            Self {
                shared: SharedFolders::of_this_computer(),
                folders: Folders::of_this_computer(),
            }
        }
    }

    impl Platform for Windows {
        #[allow(unsafe_code)]
        fn work_in_background(&self) {
            use windows::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
            };
            // This also puts its reading from the disk behind that of other programs.
            // SAFETY: it only changes this thread, whose handle is always valid.
            let answer =
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
            if let Err(error) = answer {
                tracing::debug!(%error, "The thread keeps its priority");
            }
        }

        fn app_places(&self) -> &'static [AppPlace] {
            &[
                AppPlace::RegistryAllUsers,
                AppPlace::RegistryAllUsers32,
                AppPlace::RegistryCurrentUser,
                AppPlace::StorePackages,
            ]
        }

        fn apps_in(&self, place: AppPlace) -> Result<AppsFound, EngineError> {
            if place == AppPlace::StorePackages {
                store::packages()
            } else {
                registry::apps(place, &self.shared)
            }
        }

        fn extras(&self, app: &App) -> Extras {
            let icon = if app.source == AppSource::WindowsStore {
                app.identifier.as_deref().and_then(store::logo)
            } else {
                app.icon.as_deref().and_then(|text| {
                    let (file, index) = entry::icon_place(text);
                    icon::png(&file, index)
                })
            };
            Extras {
                icon,
                ..Extras::default()
            }
        }

        fn is_shared_folder(&self, folder: &Path) -> bool {
            self.shared.contains(&folder.to_string_lossy())
        }

        fn run_state(&self, app: &App) -> RunState {
            match &app.location {
                Some(it) if !self.is_shared_folder(&it.path) => running::state(&it.path),
                _ => RunState::Unknown,
            }
        }

        fn signature(&self, app: &App) -> Signature {
            // Windows installs a Store package only if its signature is valid.
            if app.source == AppSource::WindowsStore {
                return app
                    .publisher
                    .clone()
                    .map_or(Signature::Unknown, |by| Signature::Signed { by });
            }
            let program: Option<PathBuf> = app
                .icon
                .as_deref()
                .map(|text| entry::icon_place(text).0)
                .filter(|file| {
                    file.extension()
                        .is_some_and(|end| end.eq_ignore_ascii_case("exe"))
                });
            program.map_or(Signature::Unknown, |file| signature::of(&file))
        }

        fn publisher(&self, app: &App) -> Option<String> {
            app.publisher.clone()
        }

        fn programs(&self, app: &App) -> Vec<String> {
            let Some(location) = &app.location else {
                return Vec::new();
            };
            let entries = tree::look_in(&location.path, |_| None).unwrap_or_default();
            entries
                .into_iter()
                .filter_map(|entry| {
                    let (name, end) = entry.name.rsplit_once('.')?;
                    end.eq_ignore_ascii_case("exe").then(|| name.to_owned())
                })
                .collect()
        }

        fn uninstaller(&self, app: &App) -> Option<Uninstaller> {
            let needs_admin = app.scope == Scope::AllUsers;
            let command = match app.source {
                AppSource::WindowsStore => return Some(Uninstaller::Store),
                // The recorded command sometimes opens the repair window instead.
                AppSource::WindowsMsi | AppSource::WindowsMsi32 => {
                    let code = app.identifier.as_deref()?;
                    return Some(Uninstaller::Command {
                        command: format!("msiexec.exe /x {code}"),
                        needs_admin,
                    });
                }
                _ => app.uninstall.clone()?,
            };
            // Without a folder it is a program of Windows, which Windows finds itself.
            let is_missing = entry::program_of(&command)
                .is_some_and(|program| program.contains('\\') && !Path::new(program).is_file());
            Some(if is_missing {
                Uninstaller::Missing { command }
            } else {
                Uninstaller::Command {
                    command,
                    needs_admin,
                }
            })
        }

        fn surroundings(&self) -> Result<Surroundings, EngineError> {
            let folders = self.folders.as_ref().ok_or_else(|| {
                EngineError::new(ErrorCode::PlacesUnknown, "Windows did not name a folder")
            })?;
            Ok(places::surroundings(folders, own_folders()))
        }

        fn look_in(&self, target: &Target, kind: PlaceKind) -> io::Result<Vec<FoundEntry>> {
            match target {
                Target::File(folder) => tree::look_in(folder, |file| {
                    (kind == PlaceKind::Starters)
                        .then(|| shortcut::program(file))
                        .flatten()
                }),
                Target::RegistryKey(key) => registry::look_in(key),
            }
        }

        fn exists(&self, target: &Target) -> io::Result<bool> {
            match target {
                Target::File(path) => tree::exists(path),
                Target::RegistryKey(key) => registry::exists(key),
            }
        }

        fn real_place(&self, path: &Path) -> Option<String> {
            tree::real_place(path)
        }

        fn facts(&self, target: &Target) -> Facts {
            let Target::File(path) = target else {
                return Facts::default();
            };
            let facts = tree::facts(path);
            Facts {
                is_remote: facts.real.as_deref().is_none_or(is_remote),
                ..facts
            }
        }

        fn needs_admin(&self, target: &Target) -> bool {
            match target {
                Target::File(path) => {
                    let path = comparable(&path.to_string_lossy(), Style::Windows);
                    self.folders.as_ref().is_none_or(|folders| {
                        let home = comparable(&folders.profile, Style::Windows);
                        !is_inside(&path, &home, Style::Windows)
                    })
                }
                Target::RegistryKey(key) => key.hive == Hive::AllUsers,
            }
        }

        fn used_programs(&self) -> io::Result<Vec<String>> {
            let mut found = running::programs()?;
            found.extend(registry::started_programs()?);
            Ok(found)
        }

        fn apps_elsewhere(&self) -> io::Result<Vec<App>> {
            // Windows keeps no list of programs without an installer. Shortcuts name some.
            Ok(Vec::new())
        }

        fn is_broken(&self, app: &App) -> bool {
            let has_icon = app
                .icon
                .as_deref()
                .is_some_and(|text| entry::icon_place(text).0.exists());
            let is_missing = matches!(self.uninstaller(app), Some(Uninstaller::Missing { ref command })
                if entry::program_of(command).is_some_and(|it| self.is_program_missing(Path::new(it))));
            // The location is only there if its folder is.
            app.location.is_none() && !has_icon && is_missing
        }

        fn is_program_missing(&self, program: &Path) -> bool {
            // A drive that is not connected has no root. A path without a drive is another
            // computer.
            let text = program.to_string_lossy();
            let is_connected = text.get(1..3) == Some(r":\")
                && text
                    .get(..3)
                    .is_some_and(|drive| Path::new(drive).is_dir() && !is_remote(drive));
            is_connected && matches!(tree::exists(program), Ok(false))
        }

        fn cleanup_places(&self) -> Vec<CleanupPlace> {
            self.folders
                .as_ref()
                .map(cleanup::of_windows)
                .unwrap_or_default()
        }

        fn extension_places(&self) -> Vec<CleanupPlace> {
            let downloads = self.folders.as_ref().and_then(|it| it.downloads.as_deref());
            downloads
                .map(|folder| vec![cleanup::installers(Path::new(folder))])
                .unwrap_or_default()
        }

        fn browser_extensions(&self) -> Browsers {
            self.folders
                .as_ref()
                .map(|it| browsers::of_windows(Path::new(&it.local), Path::new(&it.roaming)))
                .unwrap_or_default()
        }

        fn startup_items(&self) -> StartupFound {
            startup::items()
        }

        fn age(&self, path: &Path) -> Option<Duration> {
            tree::age(path)
        }

        fn bin_size(&self) -> Size {
            bin_size()
        }

        fn look_for_updates(
            &self,
            apps: &[App],
            is_cancelled: &(dyn Fn() -> bool + Sync),
        ) -> UpdatesFound {
            winget::look(apps, is_cancelled)
        }

        fn fetch(&self, address: &str) -> io::Result<String> {
            web::fetch(address)
        }

        fn open_page(&self, address: &str) -> Result<(), EngineError> {
            open_in_browser(address)
        }

        fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError> {
            // Only folders: Explorer would start a program.
            if !path.is_dir() {
                return Err(EngineError::new(ErrorCode::OpenFailed, "not a folder"));
            }
            explorer(path.as_os_str())
        }

        fn full_disk_access(&self) -> FullDiskAccess {
            FullDiskAccess::NotNeeded
        }

        fn open_settings(&self, page: SettingsPage) -> Result<(), EngineError> {
            match page {
                // <https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings-app>
                SettingsPage::Startup => explorer("ms-settings:startupapps".as_ref()),
                SettingsPage::FullDiskAccess => Err(EngineError::new(
                    ErrorCode::OpenFailed,
                    "Windows has no such page",
                )),
            }
        }
    }

    /// Gives a page to the browser. Explorer would read a comma in the address as an option.
    #[allow(unsafe_code)]
    fn open_in_browser(address: &str) -> Result<(), EngineError> {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, w};

        let failed = |detail: String| EngineError::new(ErrorCode::OpenFailed, detail);
        // Without this check the call could also start a program.
        if !is_web_page(address) {
            return Err(failed("not a web page".into()));
        }
        // SAFETY: both texts live until the call ends, and the rest may be missing.
        let answer = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(address),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        // Everything above 32 means that it worked.
        if answer.0 as usize > 32 {
            Ok(())
        } else {
            Err(failed(format!("Windows answered {}", answer.0 as usize)))
        }
    }

    /// Lets Explorer open a folder that was checked, or a page of the settings.
    fn explorer(what: &OsStr) -> Result<(), EngineError> {
        let failed = |detail: &str| EngineError::new(ErrorCode::OpenFailed, detail);
        let windows = std::env::var_os("SystemRoot").ok_or_else(|| failed("no SystemRoot"))?;
        // Explorer always ends with code 1, so only the start can be checked.
        Command::new(Path::new(&windows).join("explorer.exe"))
            .arg(what)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(drop)
            .map_err(|error| failed(&error.to_string()))
    }

    /// The bins of all drives together.
    #[allow(unsafe_code)]
    fn bin_size() -> Size {
        use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
        let mut info = SHQUERYRBINFO {
            cbSize: size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: no path means all drives, and `info` has its size and can be written.
        let answer = unsafe { SHQueryRecycleBinW(None, &raw mut info) };
        match (answer.is_ok(), u64::try_from(info.i64Size)) {
            (true, Ok(bytes)) => Size::Known { bytes },
            _ => Size::Unknown,
        }
    }

    /// Asks Windows if the drive of a path is on another computer.
    #[allow(unsafe_code)]
    fn is_remote(path: &str) -> bool {
        const DRIVE_REMOTE: u32 = 4;
        let Some(drive) = path.get(..3) else {
            return true;
        };
        let drive = windows::core::HSTRING::from(drive);
        // SAFETY: the text ends with a zero and lives until the call ends.
        unsafe { windows::Win32::Storage::FileSystem::GetDriveTypeW(&drive) == DRIVE_REMOTE }
    }
}
