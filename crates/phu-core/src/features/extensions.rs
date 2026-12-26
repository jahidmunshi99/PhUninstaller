//! Old installers, plug-ins of macOS, and the extensions of browsers. The last are only listed: a
//! browser keeps its own records of them, and only it can remove one cleanly.

use serde::Serialize;

use super::apps::Everything;
use super::cleanup::entries;
use super::found::{Found, GroupKind, item};
use crate::elevated::folders;
use crate::error::EngineError;
use crate::matching::rules::Evidence;
use crate::platform::Platform;

/// A browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Browser {
    /// Google Chrome.
    Chrome,
    /// Microsoft Edge.
    Edge,
    /// Brave.
    Brave,
    /// Mozilla Firefox.
    Firefox,
}

/// The extensions in one profile of a browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowserProfile {
    /// The browser.
    pub browser: Browser,
    /// The name of the profile, as the browser shows it.
    pub profile: String,
    /// Its extensions.
    pub extensions: Vec<BrowserExtension>,
}

/// An extension of a browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserExtension {
    /// Its name, or its id if it does not say.
    pub name: String,
    /// Its version.
    pub version: Option<String>,
    /// If it is switched on. `None` if the browser does not say it in a way that can be read.
    pub is_on: Option<bool>,
}

/// The extensions of all browsers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Browsers {
    /// The profiles that have some.
    pub profiles: Vec<BrowserProfile>,
    /// Files that could not be read, as text.
    pub unreadable: Vec<String>,
}

/// Looks for old installers and plug-ins.
///
/// # Errors
///
/// `PlacesUnknown` if the system does not name its folders.
pub fn find(
    platform: &dyn Platform,
    all: &Everything,
    checked: &dyn Fn(u64) -> bool,
) -> Result<Found, EngineError> {
    let protection = platform.surroundings()?.protection;
    let apps = folders(all, protection.style);
    let mut found = Found {
        is_certain: true,
        ..Found::default()
    };
    let mut count = 0;
    for place in platform.extension_places() {
        for entry in entries(platform, &place, &mut found, &|| checked(count)) {
            count += 1;
            if !checked(count) {
                return Ok(found);
            }
            let category = place.category;
            let reason = Evidence::AddOn(category);
            if let Some(item) = item(platform, &protection, &apps, &entry, reason) {
                found.add(GroupKind::Cleanup { category }, item);
            }
        }
    }
    Ok(found)
}
