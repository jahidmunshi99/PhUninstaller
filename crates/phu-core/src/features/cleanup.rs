//! Caches, logs and other files that apps make again. Whose they are does not matter, but an app
//! that is open keeps its own.

use super::apps::Everything;
use super::found::{Category, Found, GroupKind, item};
use crate::error::{EngineError, ErrorCode};
use crate::matching::names::{Names, plain};
use crate::matching::rules::{Candidate, Confidence, Evidence, PlaceKind, claim};
use crate::model::target::Target;
use crate::platform::{CleanupPlace, FoundEntry, Platform, Reach};
use crate::safety::paths::has_ending;
use crate::safety::text::{Style, comparable, is_inside};

/// So many single files are shown for one place. The rest waits for the next time.
const MOST: usize = 1000;
/// Programs for writing code keep the only copy of old versions of a file in their cache.
const PRECIOUS: &[&str] = &["LocalHistory"];

/// An app that is open.
struct Open {
    name: String,
    names: Names,
}

/// Looks for things to clear.
///
/// # Errors
///
/// `AppsUnreadable` if the running programs are unknown, `PlacesUnknown` if the system does not name
/// its folders.
pub fn find(
    platform: &dyn Platform,
    all: &Everything,
    checked: &dyn Fn(u64) -> bool,
) -> Result<Found, EngineError> {
    let surroundings = platform.surroundings()?;
    let style = surroundings.protection.style;
    let used: Vec<String> = platform
        .used_programs()
        .map_err(|error| EngineError::new(ErrorCode::AppsUnreadable, error.to_string()))?
        .iter()
        .map(|it| comparable(it, style))
        .collect();
    let apps = all.apps.iter().chain(&all.hidden);
    let (mut folders, mut open) = (Vec::new(), Vec::new());
    for app in apps {
        let names = Names::new(app, &[], style);
        let Some(folder) = names.folder.clone() else {
            continue;
        };
        if used.iter().any(|it| is_inside(it, &folder, style)) {
            open.push(Open {
                name: app.name.clone(),
                names,
            });
        }
        folders.push(folder);
    }

    let mut found = Found {
        is_certain: true,
        ..Found::default()
    };
    let mut count = 0;
    for place in platform.cleanup_places() {
        for entry in entries(platform, &place, &mut found, &|| checked(count)) {
            count += 1;
            if !checked(count) {
                return Ok(found);
            }
            if is_precious(platform, &entry) {
                continue;
            }
            if let Some(app) = open.iter().find(|app| owns(app, &entry, style)) {
                found.in_use.push(entry.target.clone());
                if !found.open_apps.contains(&app.name) {
                    found.open_apps.push(app.name.clone());
                }
                continue;
            }
            let reason = Evidence::Cleanup(place.category);
            let kind = GroupKind::Cleanup {
                category: place.category,
            };
            let item = item(platform, &surroundings.protection, &folders, &entry, reason);
            // What needs administrator rights is not worth a question.
            if let Some(item) = item.filter(|item| !item.needs_admin) {
                found.add(kind, item);
            }
        }
    }
    found.groups.sort_by_key(|group| match group.kind {
        GroupKind::Cleanup { category } => category,
        _ => Category::Developer,
    });
    Ok(found)
}

/// Lists what a place offers. `goes_on` is asked before every entry that takes a while.
pub(super) fn entries(
    platform: &dyn Platform,
    place: &CleanupPlace,
    found: &mut Found,
    goes_on: &dyn Fn() -> bool,
) -> Vec<FoundEntry> {
    let target = Target::File(place.folder.clone());
    let name = |fallback: String| place.name.clone().unwrap_or(fallback);
    if place.reach == Reach::Itself {
        // One that cannot be asked for is simply not offered.
        if !platform.exists(&target).unwrap_or(false) {
            return Vec::new();
        }
        let own = place.folder.file_name().unwrap_or_default();
        return vec![FoundEntry {
            name: name(own.to_string_lossy().into_owned()),
            target,
            is_folder: true,
            starts: None,
        }];
    }
    let mut entries = platform
        .look_in(&target, PlaceKind::AppData)
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "A place for cleanup could not be read");
            found.unreadable.push(target.to_string());
            Vec::new()
        });
    entries.retain(|entry| {
        let is_left_out = place
            .except
            .iter()
            .any(|it| entry.name.eq_ignore_ascii_case(it) || is_start(it, &entry.name));
        !is_left_out && !entry.name.starts_with('.')
    });
    if let Reach::OlderThan(age) = place.reach {
        entries.retain(|entry| match &entry.target {
            // An unknown age is not old.
            Target::File(path) => goes_on() && platform.age(path).is_some_and(|it| it > age),
            Target::RegistryKey(_) => false,
        });
    }
    if let Reach::Named {
        endings,
        only_files,
    } = place.reach
    {
        entries
            .retain(|entry| has_ending(&entry.name, endings) && !(only_files && entry.is_folder));
    }
    entries.truncate(MOST);
    entries
}

/// `com.apple.*` in the list of exceptions.
fn is_start(pattern: &str, name: &str) -> bool {
    pattern
        .strip_suffix('*')
        .and_then(|start| name.get(..start.len()).map(|it| (it, start)))
        .is_some_and(|(it, start)| it.eq_ignore_ascii_case(start))
}

/// Looks two folders deep for the only copy of somebody's work.
fn is_precious(platform: &dyn Platform, entry: &FoundEntry) -> bool {
    let inner = |entry: &FoundEntry| {
        entry
            .is_folder
            .then(|| platform.look_in(&entry.target, PlaceKind::AppData))
            .and_then(Result::ok)
            .unwrap_or_default()
    };
    let first = inner(entry);
    let is_one = |entry: &FoundEntry| PRECIOUS.contains(&&*entry.name);
    is_one(entry)
        || first.iter().any(|it| {
            is_one(it)
                || inner(it)
                    .iter()
                    .any(|it| is_one(it) || inner(it).iter().any(is_one))
        })
}

/// Tells if any folder on the way to the entry is named like the app.
fn owns(app: &Open, entry: &FoundEntry, style: Style) -> bool {
    let path = entry.target.to_string();
    let mut before: Option<String> = None;
    path.split(style.separator()).any(|name| {
        let it = Candidate {
            kind: PlaceKind::AppData,
            name,
            path: String::new(),
            is_folder: true,
            publisher: before.as_deref(),
            starts: None,
        };
        let is_owner = claim(&app.names, &it, style)
            .is_some_and(|reason| reason.confidence() >= Confidence::Likely);
        before = Some(plain(name));
        is_owner
    })
}
