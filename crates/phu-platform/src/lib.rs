//! What differs between Windows, macOS and Linux. It reports what the system says and decides
//! nothing. See `docs/07-PLATFORMS.md`.

#[allow(dead_code, reason = "every system uses its own half")]
mod browsers;
mod changes;
#[allow(dead_code, reason = "every system uses its own half")]
mod cleanup;
pub mod fake;
mod folders;
mod process;
mod running;
mod tree;
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
mod web;

// The parts that only read text or folders are built on every system, for the tests.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod macos;
#[cfg(not(any(windows, target_os = "macos")))]
mod other;
#[cfg_attr(not(windows), allow(dead_code))]
mod windows;

use std::sync::Arc;

pub use changes::{Changes, make_admin_folders};
pub use folders::{AppFolders, System};
use phu_core::platform::Platform;

/// The folders of PhUninstaller itself, which the safety rules protect.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn own_folders() -> Vec<String> {
    let mut own = Vec::new();
    if let Some(folders) = AppFolders::of_current_user() {
        own.extend([folders.data, folders.logs]);
    }
    own.extend(changes::admin_folder());
    if let Ok(program) = std::env::current_exe() {
        // On macOS the whole bundle, and elsewhere the folder of the program.
        let bundle = program
            .ancestors()
            .find(|folder| folder.extension().is_some_and(|end| end == "app"));
        own.extend(bundle.or(program.parent()).map(Into::into));
    }
    own.iter()
        .filter_map(|path| path.to_str().map(Into::into))
        .collect()
}

/// The system this program runs on.
pub fn current() -> Arc<dyn Platform> {
    #[cfg(windows)]
    return Arc::new(self::windows::Windows::new());
    #[cfg(target_os = "macos")]
    return Arc::new(macos::system::Macos::new());
    #[cfg(not(any(windows, target_os = "macos")))]
    return Arc::new(other::Other);
}
