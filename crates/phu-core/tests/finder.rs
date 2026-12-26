//! Leftovers, Cleanup and Extensions from the scan to the history, on a made-up computer.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use phu_core::error::{EngineError, ErrorCode};
use phu_core::execute::Removals;
use phu_core::features::FeatureId;
use phu_core::features::apps::Apps;
use phu_core::features::extensions::{Browser, BrowserProfile};
use phu_core::features::found::Category;
use phu_core::jobs::{JobContext, JobEvent};
use phu_core::model::app::Scope;
use phu_core::plan::store::Plans;
use phu_core::plan::{About, ItemId, Plan};
use phu_core::platform::{AppPlace, CleanupPlace, Platform, Reach};
use phu_platform::fake::{FakePlatform, app};
use serde_json::Value;

const LOCAL: &str = r"C:\Users\Sam\AppData\Local";
const NOTES: &str = r"C:\Users\Sam\AppData\Local\Harbor Notes";
const NOTES_DATA: &str = r"C:\ProgramData\Harbor Notes";
const ZEBRA: &str = r"C:\ProgramData\Zebra Files";
const LION: &str = r"C:\ProgramData\Lion Files";
const CHAT_CACHE: &str = r"C:\Users\Sam\AppData\Local\Tidal Chat\Cache";
const EDITOR_CACHE: &str = r"C:\Users\Sam\AppData\Local\Maple\Cache";
const OLD_FILE: &str = r"C:\Users\Sam\AppData\Local\Temp\old";
const NEW_FILE: &str = r"C:\Users\Sam\AppData\Local\Temp\new";
const NO_DATE: &str = r"C:\Users\Sam\AppData\Local\Temp\no date";

struct Computer {
    platform: Arc<FakePlatform>,
    removals: Removals,
    _folder: tempfile::TempDir,
}

/// Harbor Notes is only an entry in the list, and Tidal Chat is a normal app.
fn computer(change: impl FnOnce(&mut FakePlatform)) -> Computer {
    let folder = tempfile::tempdir().unwrap();
    let chat = Path::new(r"C:\Program Files\Tidal Chat");
    let itself = |category, folder: &str| CleanupPlace {
        category,
        folder: folder.into(),
        reach: Reach::Itself,
        name: None,
        except: &[],
    };
    let week = std::time::Duration::from_secs(7 * 24 * 60 * 60);
    let mut platform = FakePlatform {
        all_users: vec![
            app("Harbor Notes", Scope::AllUsers, None),
            app("Tidal Chat", Scope::AllUsers, Some(chat)),
        ],
        broken_apps: ["Harbor Notes".to_owned()].into(),
        elsewhere: Some(Vec::new()),
        files: [
            NOTES,
            NOTES_DATA,
            ZEBRA,
            LION,
            CHAT_CACHE,
            EDITOR_CACHE,
            OLD_FILE,
            NEW_FILE,
            NO_DATE,
        ]
        .map(|place| format!(r"{place}\inner"))
        .into(),
        cleanup: vec![
            itself(Category::AppCaches, CHAT_CACHE),
            itself(Category::AppCaches, EDITOR_CACHE),
            itself(Category::Developer, r"C:\Users\Sam\.npm\_cacache"),
            CleanupPlace {
                reach: Reach::OlderThan(week),
                ..itself(Category::TemporaryFiles, &format!(r"{LOCAL}\Temp"))
            },
        ],
        days: [(OLD_FILE.to_owned(), 8), (NEW_FILE.to_owned(), 6)].into(),
        admin: Some(folder.path().join("admin")),
        ..FakePlatform::default()
    };
    change(&mut platform);
    let platform = Arc::new(platform);
    let apps = Arc::new(Apps::new(platform.clone() as Arc<dyn Platform>));
    let plans = Arc::new(Plans::new(platform.clone(), apps));
    let data = folder.path().join("data");
    Computer {
        removals: Removals::new(platform.clone(), platform.clone(), plans, &data).without_waiting(),
        platform,
        _folder: folder,
    }
}

fn rows<T>(work: impl FnOnce(&JobContext) -> T) -> (T, Vec<Value>) {
    let (sender, events) = channel();
    let sender = Mutex::new(sender);
    let job = JobContext::here(move |event| drop(sender.lock().unwrap().send(event)));
    let result = work(&job);
    drop(job);
    let rows = events.into_iter().filter_map(|event| match event {
        JobEvent::Partial { rows } => Some(rows),
        _ => None,
    });
    (result, rows.flatten().collect())
}

impl Computer {
    fn scan(&self, feature: FeatureId, is_expert: bool) -> Result<Vec<Value>, EngineError> {
        let (result, rows) = rows(|job| self.removals.finder().scan(feature, is_expert, job));
        result.map(|()| rows)
    }

    /// Scans, and returns the id of every place.
    fn places(&self, feature: FeatureId, is_expert: bool) -> Vec<(String, ItemId)> {
        let rows = self.scan(feature, is_expert).unwrap();
        let groups = rows.iter().filter(|row| row["type"] == "group");
        groups
            .flat_map(|row| row["items"].as_array().unwrap())
            .map(|item| {
                assert_eq!(item["isTicked"], false);
                let place = item["place"].as_str().unwrap().to_owned();
                (place, serde_json::from_value(item["id"].clone()).unwrap())
            })
            .collect()
    }

    fn choose(&self, feature: FeatureId, is_expert: bool, wanted: &[&str]) -> Plan {
        let places = self.places(feature, is_expert);
        let ids = wanted.iter().map(|wanted| {
            let found = places.iter().find(|(place, _)| place == wanted);
            found.unwrap_or_else(|| panic!("{wanted}")).1.clone()
        });
        let ids: Vec<ItemId> = ids.collect();
        self.removals.finder().choose(feature, &ids).unwrap()
    }

    /// Carries out a plan. Returns why each item was left.
    fn execute(&self, plan: &Plan) -> Vec<(String, Option<String>)> {
        let ids: Vec<ItemId> = plan.items.iter().map(|item| item.id.clone()).collect();
        let (result, rows) = rows(|job| self.removals.execute(&plan.id, &ids, false, job));
        result.unwrap();
        let items = rows.iter().filter(|row| row["type"] == "item");
        items
            .map(|row| {
                let text = |name: &str| row[name].as_str().map(str::to_owned);
                (text("place").unwrap(), text("left"))
            })
            .collect()
    }
}

fn names(places: &[(String, ItemId)]) -> Vec<&str> {
    places.iter().map(|(place, _)| &**place).collect()
}

#[test]
fn chosen_leftovers_are_moved_and_come_back() {
    let computer = computer(|_| {});
    let plan = computer.choose(FeatureId::Leftovers, false, &[NOTES, NOTES_DATA]);
    assert_eq!(plan.about, About::Leftovers);
    assert_eq!(plan.app_name, "Harbor Notes");
    assert!(plan.app_id.is_none() && plan.uninstaller.is_none());
    assert!(plan.items.iter().all(|item| item.is_ticked));
    assert!(
        computer
            .execute(&plan)
            .iter()
            .all(|(_, left)| left.is_none())
    );
    assert!(!computer.platform.is_there(NOTES) && !computer.platform.is_there(NOTES_DATA));
    assert!(computer.platform.is_there(ZEBRA));

    let history = computer.removals.history().unwrap();
    let entry = &history.entries[0];
    assert_eq!(entry.about, About::Leftovers);
    let items: Vec<_> = entry.items.iter().map(|item| item.id.clone()).collect();
    computer.removals.put_back(&entry.id, &items).unwrap();
    assert!(computer.platform.is_there(NOTES) && computer.platform.is_there(NOTES_DATA));
}

#[test]
fn an_app_that_was_removed_leaves_a_name_for_later() {
    // The user removed it and left its data, and now it is a leftover.
    let computer = computer(|platform| platform.broken_apps.clear());
    assert_eq!(
        names(&computer.places(FeatureId::Leftovers, false)),
        [""; 0]
    );
    let app = app("Harbor Notes", Scope::AllUsers, None);
    let plan = computer.removals_plan(&app.id);
    let one = plan.items.iter().find(|item| item.place == NOTES).unwrap();
    let ids = [one.id.clone()];
    let (result, _) = rows(|job| computer.removals.execute(&plan.id, &ids, false, job));
    result.unwrap();
    assert_eq!(
        names(&computer.places(FeatureId::Leftovers, false)),
        [NOTES_DATA]
    );
    let rows = computer.scan(FeatureId::Leftovers, false).unwrap();
    assert_eq!(rows[0]["kind"]["code"], "removed");
}

impl Computer {
    fn removals_plan(&self, app: &phu_core::model::app::AppId) -> Plan {
        self.removals.plans().create(app).unwrap()
    }
}

#[test]
fn an_unknown_owner_is_only_for_experts_and_goes_alone() {
    let computer = computer(|_| {});
    let normal = computer.places(FeatureId::Leftovers, false);
    assert!(!names(&normal).contains(&ZEBRA));
    let all = computer.places(FeatureId::Leftovers, true);
    let id = |wanted: &str| {
        let found = all.iter().find(|(place, _)| place == wanted);
        found.unwrap().1.clone()
    };
    let choose = |ids: &[ItemId]| computer.removals.finder().choose(FeatureId::Leftovers, ids);
    for other in [LION, NOTES] {
        let error = choose(&[id(ZEBRA), id(other)]).unwrap_err();
        assert_eq!(error.code, ErrorCode::OnlyOne);
    }
    let plan = choose(&[id(ZEBRA)]).unwrap();
    assert_eq!(computer.execute(&plan), [(ZEBRA.to_owned(), None)]);
    // Ids of an older scan are nothing.
    assert_eq!(
        choose(&[normal[0].1.clone()]).unwrap_err().code,
        ErrorCode::ItemNotFound
    );
    assert_eq!(choose(&[]).unwrap_err().code, ErrorCode::ItemNotFound);
}

#[test]
fn an_owner_that_comes_after_the_review_keeps_its_files() {
    let computer = computer(|_| {});
    let plan = computer.choose(FeatureId::Leftovers, false, &[NOTES]);
    let folder = Path::new(r"C:\Program Files\Harbor");
    let new = app("Harbor Notes", Scope::CurrentUser, Some(folder));
    // The new one has the same name, so it is broken for the made-up system too.
    let new = phu_core::model::app::App {
        name: "Harbor Notes 2.0".into(),
        ..new
    };
    computer.platform.changes().installed.push(new);
    assert_eq!(
        computer.execute(&plan),
        [(NOTES.to_owned(), Some("changed".to_owned()))]
    );
    assert!(computer.platform.is_there(NOTES));
}

#[test]
fn without_the_whole_picture_nothing_is_a_leftover() {
    for change in [
        (|it: &mut FakePlatform| it.broken.push(AppPlace::RegistryCurrentUser))
            as fn(&mut FakePlatform),
        |it| it.hides_used = true,
    ] {
        let error = computer(change).scan(FeatureId::Leftovers, true);
        assert_eq!(error.unwrap_err().code, ErrorCode::AppsUnreadable);
    }
    // A failed search for apps in unusual places is said, and does not stop the scan.
    let unsure = computer(|it| it.elsewhere = None);
    let rows = unsure.scan(FeatureId::Leftovers, false).unwrap();
    let summary = rows.iter().find(|row| row["type"] == "summary").unwrap();
    assert_eq!(summary["isCertain"], false);
}

#[test]
fn a_locked_place_is_named() {
    let computer = computer(|it| {
        it.locked.insert(r"C:\ProgramData".into());
    });
    let rows = computer.scan(FeatureId::Leftovers, false).unwrap();
    let summary = rows.iter().find(|row| row["type"] == "summary").unwrap();
    assert_eq!(
        summary["unreadable"],
        serde_json::json!([r"C:\ProgramData"])
    );
}

#[test]
fn cleanup_leaves_open_apps_and_new_files_alone() {
    let program = r"C:\Program Files\Tidal Chat\chat.exe";
    let computer = computer(|it| it.used.push(program.into()));
    assert_eq!(
        names(&computer.places(FeatureId::Cleanup, false)),
        [EDITOR_CACHE, OLD_FILE]
    );
    let rows = computer.scan(FeatureId::Cleanup, false).unwrap();
    let summary = rows.iter().find(|row| row["type"] == "summary").unwrap();
    assert_eq!(summary["openApps"], serde_json::json!(["Tidal Chat"]));
    let bin = rows.iter().find(|row| row["type"] == "bin").unwrap();
    assert_eq!(bin["size"]["bytes"], 5);

    let plan = computer.choose(FeatureId::Cleanup, false, &[EDITOR_CACHE, OLD_FILE]);
    assert_eq!((plan.about, &*plan.app_name), (About::Cleanup, ""));
    assert!(
        computer
            .execute(&plan)
            .iter()
            .all(|(_, left)| left.is_none())
    );
    assert!(computer.platform.is_there(CHAT_CACHE) && computer.platform.is_there(NEW_FILE));
}

#[test]
fn a_cache_that_holds_the_only_copy_of_something_is_never_offered() {
    for inner in [
        "LocalHistory",
        r"Editor 2026\LocalHistory",
        r"A\B\LocalHistory",
    ] {
        let computer = computer(|it| it.files.push(format!(r"{EDITOR_CACHE}\{inner}\x")));
        let places = computer.places(FeatureId::Cleanup, false);
        assert!(!names(&places).contains(&EDITOR_CACHE), "{inner}");
    }
}

#[test]
fn a_program_that_starts_after_the_review_keeps_its_cache() {
    let computer = computer(|_| {});
    let plan = computer.choose(FeatureId::Cleanup, false, &[CHAT_CACHE, EDITOR_CACHE]);
    let program = r"C:\Program Files\Tidal Chat\chat.exe";
    computer.platform.changes().started.push(program.into());
    let mut items = computer.execute(&plan);
    items.sort();
    assert_eq!(
        items,
        [
            (EDITOR_CACHE.to_owned(), None),
            (CHAT_CACHE.to_owned(), Some("inUse".to_owned())),
        ]
    );
}

const DOWNLOADS: &str = r"C:\Users\Sam\Downloads";

fn with_downloads(platform: &mut FakePlatform) {
    let names = [
        "Maple Setup.EXE",
        "letter.pdf",
        "Tools.exe\\inner",
        "Old\\setup.msi",
    ];
    platform.files = names.map(|name| format!(r"{DOWNLOADS}\{name}")).into();
    platform.extension_places = vec![CleanupPlace {
        category: Category::Installers,
        folder: DOWNLOADS.into(),
        reach: Reach::Named {
            endings: &["exe", "msi"],
            only_files: true,
        },
        name: None,
        except: &[],
    }];
    platform.browsers.profiles = vec![BrowserProfile {
        browser: Browser::Firefox,
        profile: "Work".into(),
        extensions: Vec::new(),
    }];
}

#[test]
fn only_installers_directly_in_downloads_are_listed_and_come_back() {
    let computer = computer(with_downloads);
    let setup = format!(r"{DOWNLOADS}\Maple Setup.EXE");
    let places = computer.places(FeatureId::Extensions, false);
    assert_eq!(names(&places), [&*setup]);
    let rows = computer.scan(FeatureId::Extensions, false).unwrap();
    assert!(rows.iter().any(|row| row["type"] == "browser"));

    let plan = computer.choose(FeatureId::Extensions, false, &[&setup]);
    assert_eq!(plan.about, About::Extensions);
    assert_eq!(computer.execute(&plan), [(setup.clone(), None)]);
    assert!(!computer.platform.is_there(&setup));
    assert!(
        computer
            .platform
            .is_there(&format!(r"{DOWNLOADS}\letter.pdf"))
    );

    let entry = computer.removals.history().unwrap().entries.remove(0);
    assert_eq!(entry.about, About::Extensions);
    let items = [entry.items[0].id.clone()];
    let returned = computer.removals.put_back(&entry.id, &items).unwrap();
    assert_eq!(returned[0].left, None);
    assert!(computer.platform.is_there(&setup));
}
