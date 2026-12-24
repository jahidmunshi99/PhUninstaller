//! Windows 11.

pub mod entry;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod registry;
pub mod shared;
#[cfg(windows)]
mod signature;
#[cfg(windows)]
mod store;

#[cfg(windows)]
pub use system::Windows;

#[cfg(windows)]
mod system {
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use phu_core::error::{EngineError, ErrorCode};
    use phu_core::model::app::{App, AppSource, Extras, RunState, Signature};
    use phu_core::platform::{AppPlace, AppsFound, FullDiskAccess, Platform, SettingsPage};

    use super::shared::SharedFolders;
    use super::{entry, icon, registry, signature, store};
    use crate::running;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// Windows 11.
    pub struct Windows {
        shared: SharedFolders,
    }

    impl Windows {
        /// Asks Windows for its folders.
        pub fn new() -> Self {
            store::join_apartment();
            Self {
                shared: SharedFolders::of_this_computer(),
            }
        }
    }

    impl Platform for Windows {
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

        fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError> {
            let failed = |detail: &str| EngineError::new(ErrorCode::OpenFailed, detail);
            // Only folders: Explorer would start a program.
            if !path.is_dir() {
                return Err(failed("not a folder"));
            }
            let windows = std::env::var_os("SystemRoot").ok_or_else(|| failed("no SystemRoot"))?;
            // Explorer always ends with code 1, so only the start can be checked.
            Command::new(Path::new(&windows).join("explorer.exe"))
                .arg(path)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map(drop)
                .map_err(|error| failed(&error.to_string()))
        }

        fn full_disk_access(&self) -> FullDiskAccess {
            FullDiskAccess::NotNeeded
        }

        fn open_settings(&self, _page: SettingsPage) -> Result<(), EngineError> {
            Err(EngineError::new(
                ErrorCode::OpenFailed,
                "Windows has no such page",
            ))
        }
    }
}
