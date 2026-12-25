//! Looks through all places and decides what is offered. It only reads.

use std::collections::HashSet;
use std::path::Path;

use super::{About, Item, ItemId, ItemKind, Plan, PlanId};
use crate::error::EngineError;
use crate::features::apps::Everything;
use crate::features::found::candidate;
use crate::matching::names::{Names, plain};
use crate::matching::rules::{Confidence, Evidence, PlaceKind, claim};
use crate::model::app::{App, AppSource};
use crate::model::target::Target;
use crate::platform::{FoundEntry, Platform, Surroundings};
use crate::safety;
use crate::safety::text::{Style, comparable, is_inside, is_within};

/// From this strength on, a claim keeps the publisher's folder from being offered as a whole.
const STRONG: u8 = 3;

/// Files that only a database makes: `PostgreSQL`, `MySQL` and `MongoDB`. Many programs keep it in
/// `data` inside their own folder.
const DATABASES: &[&str] = &["PG_VERSION", "ibdata1", "WiredTiger"];
/// Folders with other things of the user: the messages of Telegram, and the pages of a web server.
const USER_FOLDERS: &[&str] = &["tdata", "htdocs"];

/// Another installed app.
struct Other {
    name: String,
    names: Names,
}

/// Builds the plan for one app. `all` must be a fresh list with the publishers filled in.
///
/// # Errors
///
/// `PlacesUnknown` if the system does not name its folders.
pub fn build(platform: &dyn Platform, app: &App, all: &Everything) -> Result<Plan, EngineError> {
    let surroundings = platform.surroundings()?;
    let style = surroundings.protection.style;
    let names = Names::new(app, &platform.programs(app), style);
    let hidden = all.hidden.iter().filter(|it| !is_part_of(it, app));
    let others: Vec<Other> = all
        .apps
        .iter()
        .chain(hidden)
        .filter(|other| other.id != app.id)
        .map(|other| Other {
            name: other.name.clone(),
            names: Names::new(other, &[], style),
        })
        .collect();
    let mut search = Search {
        platform,
        style,
        publishers: others
            .iter()
            .chain([&Other {
                name: String::new(),
                names: names.clone(),
            }])
            .filter_map(|it| it.names.publisher.clone())
            .collect(),
        folders: others
            .iter()
            .flat_map(|it| it.names.needed_folders())
            .collect(),
        surroundings: &surroundings,
        names,
        others,
        seen: HashSet::new(),
        items: Vec::new(),
        unreadable: Vec::new(),
        refused: 0,
    };
    search.own_folder(app);
    for place in &surroundings.places {
        search.place(&place.target, place.kind);
    }

    let mut items = search.items;
    let is_complete = all.is_complete;
    for item in &mut items {
        item.is_ticked = is_complete
            && item.confidence == Confidence::Exact
            && item.shared_with.is_empty()
            && !item.holds_data;
    }
    drop_inner_items(&mut items, style);
    // Stable, so items of the same confidence stay in the order of the places.
    items.sort_by_key(|item| std::cmp::Reverse(item.confidence));
    Ok(Plan {
        id: PlanId::new(),
        about: About::App,
        app_id: Some(app.id.clone()),
        app_name: app.name.clone(),
        uninstaller: platform.uninstaller(app),
        items,
        is_list_complete: is_complete,
        unreadable: search.unreadable,
        refused: search.refused,
    })
}

/// The folders of all apps but this one. Nothing that contains one of them may be removed.
pub fn folders_of_others(app: &App, all: &Everything, style: Style) -> Vec<String> {
    all.apps
        .iter()
        .chain(all.hidden.iter().filter(|it| !is_part_of(it, app)))
        .filter(|other| other.id != app.id)
        .flat_map(|other| Names::new(other, &[], style).needed_folders())
        .collect()
}

/// Installers often register one program twice: once for the user, and once hidden for themselves.
/// Some also register a package for the menu of the Explorer, which has no folder of its own.
fn is_part_of(hidden: &App, app: &App) -> bool {
    let is_same_name = hidden.publisher == app.publisher
        && app.publisher.is_some()
        && plain(&hidden.name) == plain(&app.name);
    is_same_name || is_menu_package(hidden, app)
}

/// Tells if a hidden Store package works from the recorded folder of a program that is not
/// from the Store. Real Store apps are in a folder that belongs to Windows.
fn is_menu_package(hidden: &App, app: &App) -> bool {
    let text = |path: &Path| Some(comparable(path.to_str()?, Style::Windows));
    let own = app.location.as_ref().filter(|it| it.is_recorded);
    let own = own.and_then(|it| text(&it.path));
    let used = hidden.used_folder.as_deref().and_then(text);
    hidden.source == AppSource::WindowsStore
        && matches!(
            app.source,
            AppSource::WindowsRegistry
                | AppSource::WindowsRegistry32
                | AppSource::WindowsMsi
                | AppSource::WindowsMsi32
        )
        && own
            .zip(used)
            .is_some_and(|(own, used)| is_within(&used, &own, Style::Windows))
}

/// What is inside a ticked folder goes with it and must not be counted twice.
fn drop_inner_items(items: &mut Vec<Item>, style: Style) {
    let ticked: Vec<String> = items
        .iter()
        .filter(|item| item.is_ticked)
        .map(|item| comparable(&item.place, style))
        .collect();
    items.retain(|item| {
        let place = comparable(&item.place, style);
        !ticked.iter().any(|outer| is_inside(&place, outer, style))
    });
}

struct Search<'a> {
    platform: &'a dyn Platform,
    style: Style,
    surroundings: &'a Surroundings,
    names: Names,
    others: Vec<Other>,
    /// The publishers of all apps. Their folders are opened.
    publishers: HashSet<String>,
    /// The folders of all other apps.
    folders: Vec<String>,
    seen: HashSet<String>,
    items: Vec<Item>,
    unreadable: Vec<String>,
    refused: u64,
}

impl Search<'_> {
    /// The folder of the app can be anywhere, so it is not only looked for in the places.
    fn own_folder(&mut self, app: &App) {
        // Windows removes the folder of a Store app itself.
        let Some(location) = app
            .location
            .as_ref()
            .filter(|_| app.source != AppSource::WindowsStore)
        else {
            return;
        };
        let text = location.path.to_string_lossy();
        let name = text
            .trim_end_matches(self.style.separator())
            .rsplit(self.style.separator())
            .next()
            .unwrap_or_default();
        let entry = FoundEntry {
            name: name.into(),
            target: Target::File(location.path.clone()),
            is_folder: true,
            starts: None,
        };
        self.offer(&entry, PlaceKind::Programs, None);
    }

    /// Tells if things that the user made may be in a folder. "Could not look" counts as yes.
    fn holds_data(&self, entry: &FoundEntry) -> bool {
        let Target::File(folder) = &entry.target else {
            return false;
        };
        let is_there = |place| {
            let found = self.platform.exists(&Target::File(place));
            found.unwrap_or(true)
        };
        entry.is_folder
            && (USER_FOLDERS.iter().any(|name| is_there(folder.join(name)))
                || DATABASES.iter().any(|name| {
                    is_there(folder.join(name)) || is_there(folder.join("data").join(name))
                }))
    }

    fn place(&mut self, target: &Target, kind: PlaceKind) {
        for entry in self.look_in(target, kind) {
            if kind == PlaceKind::Starters && entry.is_folder {
                for inner in self.look_in(&entry.target, kind) {
                    self.offer(&inner, kind, None);
                }
            } else {
                self.entry(&entry, kind);
            }
        }
    }

    fn look_in(&mut self, target: &Target, kind: PlaceKind) -> Vec<FoundEntry> {
        self.platform.look_in(target, kind).unwrap_or_else(|error| {
            tracing::warn!(?kind, %error, "A place could not be read");
            self.unreadable.push(target.to_string());
            Vec::new()
        })
    }

    /// Looks at one entry of a place. The folder of a publisher is opened.
    fn entry(&mut self, entry: &FoundEntry, kind: PlaceKind) {
        let has_publishers = matches!(
            kind,
            PlaceKind::AppData | PlaceKind::Registry | PlaceKind::Programs
        );
        let name = plain(&entry.name);
        if !has_publishers || !entry.is_folder || !self.publishers.contains(&name) {
            self.offer(entry, kind, None);
            return;
        }
        let is_mine = self.names.publisher.as_ref() == Some(&name);
        let failures = self.unreadable.len();
        let children = self.look_in(&entry.target, kind);
        let is_readable = self.unreadable.len() == failures;
        let belongs_to_others = children.iter().any(|child| {
            let item = candidate(child, kind, Some(&name));
            self.others.iter().any(|other| {
                claim(&other.names, &item, self.style).is_some_and(|it| it.strength() >= STRONG)
            })
        });
        let mine = claim(&self.names, &candidate(entry, kind, None), self.style);
        let is_only_publisher = matches!(mine, Some(Evidence::Publisher(_)));
        let before = self.items.len();
        if is_mine && (is_only_publisher || belongs_to_others) {
            for child in &children {
                self.offer(child, kind, Some(&name));
            }
        }
        // The publisher's folder is offered only if nothing in it has an owner.
        let is_free = !is_only_publisher || self.items.len() == before;
        if is_readable && !belongs_to_others && is_free {
            self.offer(entry, kind, None);
        }
    }

    /// Adds an entry to the plan if it belongs to the app and nothing speaks against it.
    fn offer(&mut self, entry: &FoundEntry, kind: PlaceKind, publisher: Option<&str>) {
        let item = candidate(entry, kind, publisher);
        let Some(reason) = claim(&self.names, &item, self.style) else {
            return;
        };
        let place = entry.target.to_string();
        if !self.seen.insert(comparable(&place, self.style)) {
            return;
        }
        let mut shared_with = Vec::new();
        for other in &self.others {
            let Some(theirs) = claim(&other.names, &item, self.style) else {
                continue;
            };
            if theirs.strength() > reason.strength() {
                // It belongs to the other app.
                return;
            }
            let is_shared =
                theirs.strength() == reason.strength() || matches!(theirs, Evidence::Publisher(_));
            if is_shared && !shared_with.contains(&other.name) {
                shared_with.push(other.name.clone());
            }
        }
        let facts = self.platform.facts(&entry.target);
        if let Err(rule) = safety::check(
            &entry.target,
            &self.surroundings.protection,
            &facts,
            &self.folders,
        ) {
            tracing::info!(?rule, ?reason, "The safety rules refused an item");
            self.refused += 1;
            return;
        }
        self.items.push(Item {
            id: ItemId::new(),
            name: entry.name.clone(),
            place,
            kind: match entry.target {
                Target::File(_) => ItemKind::File,
                Target::RegistryKey(_) => ItemKind::Registry,
            },
            confidence: reason.confidence(),
            reason,
            shared_with,
            holds_data: self.holds_data(entry),
            is_ticked: false,
            needs_admin: self.platform.needs_admin(&entry.target),
            target: entry.target.clone(),
            file_id: facts.id,
        });
    }
}
