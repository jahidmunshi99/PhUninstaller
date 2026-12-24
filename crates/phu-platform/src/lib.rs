//! What differs between Windows, macOS and Linux. It reports what the system says and decides
//! nothing. See `docs/07-PLATFORMS.md`.

pub mod fake;
mod folders;
mod process;
mod running;

// The parts that only read text or folders are built for the tests on every system.
#[cfg(any(target_os = "macos", test))]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod macos;
#[cfg(not(any(windows, target_os = "macos")))]
mod other;
#[cfg(any(windows, test))]
#[cfg_attr(not(windows), allow(dead_code))]
mod windows;

use std::sync::Arc;

pub use folders::{AppFolders, System};
use phu_core::platform::Platform;

/// The system this program runs on.
pub fn current() -> Arc<dyn Platform> {
    #[cfg(windows)]
    return Arc::new(self::windows::Windows::new());
    #[cfg(target_os = "macos")]
    return Arc::new(macos::system::Macos::new());
    #[cfg(not(any(windows, target_os = "macos")))]
    return Arc::new(other::Other);
}
