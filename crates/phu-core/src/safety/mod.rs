//! What may never be touched. See `docs/05-SAFETY-MODEL.md`.
//!
//! These rules know nothing about apps and matching. A mistake there must be caught here.

pub mod paths;
pub mod registry;
pub mod text;

use crate::model::target::Target;
use paths::{Facts, Protection};

/// The rule that refused something. The ids are in the safety model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// S-01: not a whole, plain path.
    NotPlain,
    /// S-02: too close to the root.
    TooShort,
    /// S-03: a protected folder, or a folder around one.
    ProtectedFolder,
    /// S-04: inside a protected tree.
    ProtectedTree,
    /// S-05: its real place could not be found out.
    PlaceUnknown,
    /// S-06: on another computer.
    Network,
    /// S-07: a device, a stream, or a name that Windows changes silently.
    StrangeName,
    /// S-08: a mount point or the profile of another user.
    OtherOwner,
    /// S-09: part of PhUninstaller.
    OwnFiles,
    /// S-10: contains another installed app.
    ContainsApp,
    /// A part of the registry that is not made for one app.
    ProtectedKey,
}

/// Checks a target. `other_apps` are the folders of all other installed apps.
///
/// # Errors
///
/// The first rule that refuses it.
pub fn check(
    target: &Target,
    protection: &Protection,
    facts: &Facts,
    other_apps: &[String],
) -> Result<(), Refusal> {
    match target {
        // A name that is not valid text cannot be compared, so it is refused.
        Target::File(path) => match path.to_str() {
            Some(path) => paths::check(path, protection, facts, other_apps),
            None => Err(Refusal::NotPlain),
        },
        Target::RegistryKey(key) => registry::check(key),
    }
}
