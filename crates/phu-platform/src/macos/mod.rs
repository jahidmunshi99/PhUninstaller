//! macOS 15 and later.

pub mod answers;
mod appcast;
pub mod bundle;
#[cfg(target_os = "macos")]
pub mod changes;
pub mod launchd;
pub mod places;
#[cfg(target_os = "macos")]
pub mod system;
pub mod updates;
