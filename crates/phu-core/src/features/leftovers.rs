//! Files of apps that are gone. "No installed app claims it" is never enough: every item needs a
//! sign that its owner was removed. See `docs/06-MATCHING-ENGINE.md`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::apps::Everything;
use super::found::{Found, GroupKind, candidate, item};
use crate::error::{EngineError, ErrorCode};
use crate::matching::names::{GENERAL_PREFIXES, Names, plain};
use crate::matching::rules::{Candidate, Confidence, Evidence, PlaceKind, claim, identifier_in};
use crate::model::app::{App, AppId, AppSource, Scope};
use crate::model::target::Target;
use crate::platform::{FoundEntry, Platform, Surroundings};
use crate::safety::text::{Style, comparable, is_within};

/// A name of an installed app that is shorter fits too many folders by chance.
const LOOSE_PART: usize = 4;

/// What stays known about an app after it was removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovedApp {
    /// Its name.
    pub name: String,
    /// Its publisher.
    pub publisher: Option<String>,
    /// The key, package name or bundle identifier.
    pub identifier: Option<String>,
    /// Where the system kept it.
    pub source: AppSource,
}

impl RemovedApp {
    /// Takes what is worth keeping.
    pub fn new(app: &App, publisher: Option<String>) -> Self {
        Self {
            name: app.name.clone(),
            publisher,
            identifier: app.identifier.clone(),
            source: app.source,
        }
    }

    fn names(&self, style: Style) -> Names {
        let app = App {
            id: AppId::new(self.source, Scope::CurrentUser, &self.name),
            name: self.name.clone(),
            source: self.source,
            scope: Scope::CurrentUser,
            version: None,
            publisher: self.publisher.clone(),
            installed: None,
            location: None,
            identifier: self.identifier.clone(),
            used_folder: None,
            recorded_size: None,
            icon: None,
            uninstall: None,
        };
        Names::new(&app, &[], style)
    }

    fn is(&self, app: &App) -> bool {
        plain(&self.name) == plain(&app.name)
            || (self.identifier.is_some() && self.identifier == app.identifier)
    }
}

/// An app that is not there any more, and how we know.
struct Gone {
    names: Names,
    kind: GroupKind,
}

/// Looks for leftovers. `removed` are the apps that the history knows, with the date.
///
/// # Errors
///
/// `AppsUnreadable` if the list of apps has a hole or the running programs are unknown, because the
/// missing one could be the owner. `PlacesUnknown` if the system does not name its folders.
pub fn find(
    platform: &dyn Platform,
    all: &Everything,
    removed: &[(RemovedApp, String)],
    is_expert: bool,
    checked: &dyn Fn(u64) -> bool,
) -> Result<Found, EngineError> {
    let unknown = |detail: String| EngineError::new(ErrorCode::AppsUnreadable, detail);
    if !all.is_complete {
        return Err(unknown("the list of apps is not complete".into()));
    }
    let used = platform
        .used_programs()
        .map_err(|error| unknown(error.to_string()))?;
    let surroundings = platform.surroundings()?;
    let style = surroundings.protection.style;
    let elsewhere = platform
        .apps_elsewhere()
        .inspect_err(|error| tracing::warn!(%error, "Apps in unusual places are unknown"));
    let is_certain = elsewhere.is_ok();

    let mut gone = Vec::new();
    let mut here: Vec<&App> = Vec::new();
    let elsewhere = elsewhere.unwrap_or_default();
    for app in all.apps.iter().chain(&all.hidden).chain(&elsewhere) {
        if platform.is_broken(app) {
            gone.push(Gone {
                names: Names::new(app, &[], style),
                kind: GroupKind::BrokenEntry {
                    name: app.name.clone(),
                },
            });
        } else {
            here.push(app);
        }
    }
    for (app, date) in removed {
        // The same app can have been removed twice, and the newest removal comes first.
        let is_known =
            |it: &Gone| matches!(&it.kind, GroupKind::Removed { name, .. } if *name == app.name);
        if !here.iter().any(|it| app.is(it)) && !gone.iter().any(is_known) {
            gone.push(Gone {
                names: app.names(style),
                kind: GroupKind::Removed {
                    name: app.name.clone(),
                    date: date.clone(),
                },
            });
        }
    }
    let brands = here
        .iter()
        .filter_map(|app| app.name.split_whitespace().next())
        .map(plain)
        .filter(|word| word.chars().count() >= LOOSE_PART)
        .collect();
    let here: Vec<Names> = here
        .into_iter()
        .map(|app| Names::new(app, &platform.programs(app), style))
        .collect();
    let publishers = here
        .iter()
        .chain(gone.iter().map(|it| &it.names))
        // On macOS only the identifier names the publisher: `com.example` for the folder "Example".
        .flat_map(|it| {
            let from_prefix = it.prefix.as_deref().and_then(|it| it.split('.').nth(1));
            it.publisher
                .clone()
                .into_iter()
                .chain(from_prefix.map(plain))
        })
        .collect();

    let mut search = Search {
        platform,
        style,
        folders: here.iter().flat_map(Names::needed_folders).collect(),
        brands,
        publishers,
        living: HashSet::new(),
        known: surroundings.known.iter().map(|it| plain(it)).collect(),
        used: used.iter().map(|it| comparable(it, style)).collect(),
        surroundings: &surroundings,
        here,
        gone,
        is_expert,
        count: 0,
        checked,
        found: Found {
            is_certain,
            ..Found::default()
        },
    };
    search.learn_from_starters();
    for place in &surroundings.places {
        // Receipts are only a list of files that an installer brought.
        let folder = place.target.to_string();
        let exceptions = &surroundings.protection.exceptions;
        let is_receipt = exceptions.iter().any(|it| it.folder == folder);
        if !is_receipt && !search.place(&place.target, place.kind) {
            break;
        }
    }
    let mut found = search.found;
    // The surest first, and what nobody knows last. Stable, so the places keep their order.
    found.groups.sort_by_key(|group| match group.kind {
        GroupKind::Removed { .. } => 0,
        GroupKind::BrokenEntry { .. } => 1,
        GroupKind::MissingProgram { .. } => 2,
        GroupKind::NoApp { .. } => 3,
        GroupKind::Unknown | GroupKind::Cleanup { .. } => 4,
    });
    Ok(found)
}

struct Search<'a> {
    platform: &'a dyn Platform,
    style: Style,
    surroundings: &'a Surroundings,
    /// The apps that are still there.
    here: Vec<Names>,
    /// Their folders.
    folders: Vec<String>,
    gone: Vec<Gone>,
    /// The first words of the names of all apps: `tidal` for Tidal Chat.
    brands: HashSet<String>,
    publishers: HashSet<String>,
    /// Starts of identifiers whose program is there, although it is no app: `com.example`.
    living: HashSet<String>,
    /// Folders of the system and of many apps, in the form of [`plain`].
    known: HashSet<String>,
    /// Programs that run, or that the system starts.
    used: Vec<String>,
    is_expert: bool,
    count: u64,
    checked: &'a dyn Fn(u64) -> bool,
    found: Found,
}

impl Search<'_> {
    /// A program that a shortcut or launch agent starts is in use, wherever it is. This keeps
    /// portable programs and drivers, which are in no list of apps.
    fn learn_from_starters(&mut self) {
        let surroundings = self.surroundings;
        let places = surroundings.places.iter();
        for place in places.filter(|place| place.kind == PlaceKind::Starters) {
            let mut entries = self.look_in(&place.target, place.kind);
            let folders: Vec<_> = entries.iter().filter(|it| it.is_folder).cloned().collect();
            for folder in folders {
                entries.extend(self.look_in(&folder.target, place.kind));
            }
            for entry in entries {
                let Some(program) = &entry.starts else {
                    continue;
                };
                if self.platform.is_program_missing(program) {
                    continue;
                }
                self.used
                    .push(comparable(&program.to_string_lossy(), self.style));
                if let Some(it) = whole_identifier(&entry.name) {
                    self.living.extend(publisher_in(&it).map(Into::into));
                }
            }
        }
        // The same places are read again later.
        self.found.unreadable.clear();
    }

    /// Looks through one place. False if the user stopped the scan.
    fn place(&mut self, target: &Target, kind: PlaceKind) -> bool {
        for entry in self.look_in(target, kind) {
            self.count += 1;
            if !(self.checked)(self.count) {
                return false;
            }
            if kind == PlaceKind::Starters && entry.is_folder {
                for inner in self.look_in(&entry.target, kind) {
                    self.entry(&inner, kind, None);
                }
                continue;
            }
            let name = plain(&entry.name);
            let has_publishers = matches!(
                kind,
                PlaceKind::AppData | PlaceKind::Registry | PlaceKind::Programs
            );
            if has_publishers && entry.is_folder && self.publishers.contains(&name) {
                for inner in self.look_in(&entry.target, kind) {
                    self.entry(&inner, kind, Some(&name));
                }
            } else {
                self.entry(&entry, kind, None);
            }
        }
        true
    }

    fn look_in(&mut self, target: &Target, kind: PlaceKind) -> Vec<FoundEntry> {
        self.platform.look_in(target, kind).unwrap_or_else(|error| {
            tracing::warn!(?kind, %error, "A place could not be read");
            self.found.unreadable.push(target.to_string());
            Vec::new()
        })
    }

    fn entry(&mut self, entry: &FoundEntry, kind: PlaceKind, publisher: Option<&str>) {
        let name = plain(&entry.name);
        // Also `group.com.apple.notes`.
        let is_apple = self.style == Style::Unix && entry.name.contains("com.apple.");
        if name.is_empty() || entry.name.starts_with('.') || is_apple || self.known.contains(&name)
        {
            return;
        }
        let it = candidate(entry, kind, publisher);
        // Step 1: whatever an installed app could own is not a leftover. That it is only from the
        // same publisher is no claim to a file that carries the name of the removed app.
        let mut is_from_publisher = false;
        for names in &self.here {
            match claim(names, &it, self.style) {
                Some(Evidence::Publisher(_) | Evidence::PublisherPrefix(_)) => {
                    is_from_publisher = true;
                }
                Some(_) => return,
                None => {}
            }
        }
        // Step 2: a sign that the owner is gone.
        let Some((group, reason)) = self
            .of_gone_app(&it, &name)
            .or_else(|| self.sign(entry, &it, &name))
        else {
            return;
        };
        if is_from_publisher && reason.confidence() < Confidence::Exact {
            return;
        }
        let place = comparable(&it.path, self.style);
        if self
            .used
            .iter()
            .any(|program| is_within(program, &place, self.style))
        {
            return;
        }
        if entry.is_folder && reason.confidence() < Confidence::Exact && self.is_home(entry, kind) {
            return;
        }
        let protection = &self.surroundings.protection;
        if let Some(item) = item(self.platform, protection, &self.folders, entry, reason) {
            self.found.add(group, item);
        }
    }

    /// Tells if something of an installed app is directly in a folder. One that cannot be read
    /// could hold it.
    fn is_home(&self, entry: &FoundEntry, kind: PlaceKind) -> bool {
        let Ok(inside) = self.platform.look_in(&entry.target, kind) else {
            return true;
        };
        inside.iter().any(|inner| {
            let it = candidate(inner, kind, None);
            self.here.iter().any(|names| {
                claim(names, &it, self.style)
                    .is_some_and(|reason| reason.confidence() >= Confidence::Likely)
            })
        })
    }

    /// G-01 and G-02.
    fn of_gone_app(&self, it: &Candidate<'_>, name: &str) -> Option<(GroupKind, Evidence)> {
        self.gone.iter().find_map(|gone| {
            let reason = claim(&gone.names, it, self.style)?;
            // A part of a name is not enough to say that it belonged to exactly this app.
            let is_enough = match reason.confidence() {
                Confidence::Exact => true,
                Confidence::Likely => match reason {
                    // It can also be of another app of the publisher that is still there.
                    Evidence::Publisher(_) | Evidence::PublisherPrefix(_) => {
                        !self.here.iter().any(|names| is_like(names, name))
                    }
                    _ => true,
                },
                Confidence::Weak => false,
            };
            is_enough.then(|| (gone.kind.clone(), reason))
        })
    }

    /// G-03, G-04, and in Expert mode the folders without any sign.
    fn sign(
        &self,
        entry: &FoundEntry,
        it: &Candidate<'_>,
        name: &str,
    ) -> Option<(GroupKind, Evidence)> {
        // These signs do not name an app, so even a loose likeness to an installed one counts.
        if self.here.iter().any(|names| is_like(names, name))
            || self.brands.iter().any(|brand| name.contains(brand))
        {
            return None;
        }
        if let Some(program) = &entry.starts {
            let is_missing = self.platform.is_program_missing(program);
            let shown = entry
                .name
                .rsplit_once('.')
                .map_or(&*entry.name, |(stem, _)| stem);
            return is_missing.then(|| {
                (
                    GroupKind::MissingProgram { name: shown.into() },
                    Evidence::MissingProgram(program.to_string_lossy().into_owned()),
                )
            });
        }
        if self.style == Style::Unix
            && matches!(it.kind, PlaceKind::Identifiers | PlaceKind::AppData)
            && let Some(identifier) = whole_identifier(it.name)
            && publisher_in(&identifier).is_none_or(|it| !self.living.contains(it))
        {
            return Some((
                GroupKind::NoApp {
                    name: identifier.clone(),
                },
                Evidence::UnusedIdentifier(identifier),
            ));
        }
        let can_be_unknown = self.is_expert
            && entry.is_folder
            && it.publisher.is_none()
            && matches!(it.kind, PlaceKind::AppData | PlaceKind::Programs);
        can_be_unknown.then_some((GroupKind::Unknown, Evidence::NoOwner))
    }
}

/// Tells if a name looks like something that an installed app could use: `dropboxupdate` while
/// Dropbox is installed. Only used to leave things alone.
fn is_like(names: &Names, name: &str) -> bool {
    let words = names.prefix.iter().chain(&names.identifier);
    let words = words.flat_map(|it| it.split('.').skip(1)).map(plain);
    names
        .products
        .iter()
        .chain(&names.short_products)
        .chain(&names.publisher)
        .cloned()
        .chain(words)
        .filter(|part| part.chars().count() >= LOOSE_PART)
        .any(|part| {
            name.contains(&part) || (name.chars().count() >= LOOSE_PART && part.contains(name))
        })
}

/// `com.example` of `com.example.app`. `None` where unrelated programs share it.
fn publisher_in(identifier: &str) -> Option<&str> {
    let end = identifier.rfind('.')?;
    let publisher = &identifier[..end];
    (!GENERAL_PREFIXES.contains(&publisher)).then_some(publisher)
}

/// The first three parts of `com.example.app.helper`, so that all files of one app are one group.
/// `None` if the name is not an identifier, or one of macOS.
fn whole_identifier(name: &str) -> Option<String> {
    const COUNTRIES_AND_KINDS: &[&str] = &[
        "app", "at", "au", "bd", "be", "br", "ca", "ch", "cn", "co", "com", "cz", "de", "dev",
        "dk", "edu", "es", "eu", "fi", "fr", "gg", "hu", "in", "info", "io", "it", "jp", "kr",
        "me", "net", "nl", "no", "nz", "org", "pl", "ru", "se", "sh", "so", "sk", "tv", "uk", "us",
        "xyz",
    ];
    const SYSTEM: &[&str] = &["com.apple", "org.cups", "org.openbsd", "org.swift"];
    let name = identifier_in(name);
    let parts: Vec<&str> = name.split('.').collect();
    let is_plain = parts.iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|sign| sign.is_ascii_alphanumeric() || matches!(sign, '-' | '_'))
    });
    let [kind, publisher, app, ..] = parts[..] else {
        return None;
    };
    let is_system = SYSTEM.contains(&&*format!("{kind}.{publisher}"));
    (is_plain && !is_system && COUNTRIES_AND_KINDS.contains(&kind))
        .then(|| format!("{kind}.{publisher}.{app}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_identifiers_of_other_people_count() {
        for (name, wanted) in [
            ("com.example.app.plist", Some("com.example.app")),
            ("com.example.App.helper", Some("com.example.app")),
            ("com.example", None),
            ("com.apple.finder.plist", None),
            ("org.cups.printers.plist", None),
            ("notes.v1.backup", None),
            ("com.example.my app", None),
            ("group.com.example.app", None),
        ] {
            assert_eq!(whole_identifier(name).as_deref(), wanted, "{name}");
        }
    }
}
