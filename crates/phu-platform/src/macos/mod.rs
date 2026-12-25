//! macOS 15 and later.

pub mod answers;
pub mod bundle;
#[cfg(target_os = "macos")]
pub mod changes;
pub mod launchd;
pub mod places;
#[cfg(target_os = "macos")]
pub mod system;
