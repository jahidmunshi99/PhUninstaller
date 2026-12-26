//! The startup list and its switches, on a made-up computer.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use phu_core::elevated::{self, Operation, Request, read_answer};
use phu_core::error::ErrorCode;
use phu_core::execute::{Removals, Why};
use phu_core::features::apps::Apps;
use phu_core::features::startup::{Fixed, StartupEntry, StartupPlace, StartupState, Switched};
use phu_core::jobs::{JobContext, JobEvent};
use phu_core::model::app::Scope;
use phu_core::model::target::Hive;
use phu_core::plan::ItemId;
use phu_core::plan::store::Plans;
use phu_core::platform::Platform;
use phu_platform::fake::{FakePlatform, app};
use serde_json::{Value, json};
use uuid::Uuid;

const CHAT: &str = r"C:\Program Files\Tidal Chat\chat.exe";

struct Computer {
    platform: Arc<FakePlatform>,
    removals: Removals,
    folder: tempfile::TempDir,
}

fn run_key(hive: Hive, name: &str) -> StartupPlace {
    StartupPlace::RunKey {
        hive,
        is_32_bit: false,
        name: name.into(),
    }
}

fn entry(place: StartupPlace, name: &str, program: &str) -> StartupEntry {
    StartupEntry {
        place,
        name: name.into(),
        command: Some(format!("{program} --quiet")),
        program: Some(program.into()),
        scope: Scope::CurrentUser,
        state: StartupState::On,
        is_at_start: true,
        fixed: None,
    }
}

fn computer(change: impl FnOnce(&mut FakePlatform)) -> Computer {
    let folder = tempfile::tempdir().unwrap();
    let chat = Path::new(r"C:\Program Files\Tidal Chat");
    let task = StartupPlace::StoreTask {
        package: "phone".into(),
        name: "start".into(),
    };
    let mut platform = FakePlatform {
        all_users: vec![app("Tidal Chat", Scope::AllUsers, Some(chat))],
        files: vec![CHAT.into()],
        startup: vec![
            entry(run_key(Hive::CurrentUser, "Chat"), "Chat", CHAT),
            entry(
                run_key(Hive::AllUsers, "Agent"),
                "Agent",
                r"C:\Old\agent.exe",
            ),
            StartupEntry {
                fixed: Some(Fixed::Store),
                program: None,
                ..entry(task, "Phone", "")
            },
        ],
        admin: Some(folder.path().join("admin")),
        ..FakePlatform::default()
    };
    change(&mut platform);
    let platform = Arc::new(platform);
    let apps = Arc::new(Apps::new(platform.clone() as Arc<dyn Platform>));
    let plans = Arc::new(Plans::new(platform.clone(), apps));
    let data = folder.path().join("data");
    Computer {
        removals: Removals::new(platform.clone(), platform.clone(), plans, &data),
        platform,
        folder,
    }
}

impl Computer {
    fn rows(&self) -> Vec<Value> {
        let (sender, events) = channel();
        let sender = Mutex::new(sender);
        let job = JobContext::here(move |event| drop(sender.lock().unwrap().send(event)));
        self.removals.list_startup(&job).unwrap();
        drop(job);
        let rows = events.into_iter().filter_map(|event| match event {
            JobEvent::Partial { rows } => Some(rows),
            _ => None,
        });
        rows.flatten().collect()
    }

    fn id(&self, name: &str) -> ItemId {
        let rows = self.rows();
        let row = rows.iter().find(|row| row["name"] == name).unwrap();
        serde_json::from_value(row["id"].clone()).unwrap()
    }

    fn switch(&self, name: &str, is_on: bool) -> Switched {
        self.removals.switch_startup(&self.id(name), is_on).unwrap()
    }
}

const OFF: Switched = Switched {
    state: StartupState::Off,
    left: None,
};
const ON: Switched = Switched {
    state: StartupState::On,
    left: None,
};

fn still_on(why: Why) -> Switched {
    Switched {
        left: Some(why),
        ..ON
    }
}

#[test]
fn the_list_names_the_app_and_what_is_missing() {
    let rows = computer(|_| {}).rows();
    let of =
        |field: &str| -> Vec<Value> { rows[..3].iter().map(|row| row[field].clone()).collect() };
    assert_eq!(of("name"), ["Agent", "Chat", "Phone"]);
    assert_eq!(of("app"), [json!(null), json!("Tidal Chat"), json!(null)]);
    assert_eq!(of("isMissing"), [true, false, false]);
    assert_eq!(of("needsAdmin"), [true, false, false]);
    assert_eq!(of("fixed"), [json!(null), json!(null), json!("store")]);
    assert_eq!(rows[3]["type"], "summary");
    // Where it is stays in the engine.
    assert_eq!(rows[0]["place"], Value::Null);
}

#[test]
fn an_item_is_switched_off_and_on_again() {
    let computer = computer(|_| {});
    assert_eq!(computer.switch("Chat", false), OFF);
    assert_eq!(computer.switch("Chat", false), OFF);
    assert_eq!(computer.platform.changes().switched.len(), 1);
    assert_eq!(computer.switch("Chat", true), ON);
    assert_eq!(computer.rows().len(), 4);
}

#[test]
fn an_item_for_all_users_goes_through_the_helper() {
    let normal = computer(|_| {});
    assert_eq!(normal.switch("Agent", false), OFF);
    assert_eq!(normal.switch("Agent", true), ON);
    // The user says no to the question.
    let declined = computer(|it| it.admin = None);
    assert_eq!(declined.switch("Agent", false), still_on(Why::Declined));
    assert!(declined.platform.changes().switched.is_empty());
}

#[test]
fn a_switch_that_did_nothing_is_no_success() {
    let computer = computer(|it| it.ignores_switches = true);
    assert_eq!(computer.switch("Chat", false), still_on(Why::Failed));
    assert_eq!(computer.switch("Agent", false), still_on(Why::Failed));
}

#[test]
fn what_is_fixed_gone_or_unknown_is_not_switched() {
    let computer = computer(|_| {});
    assert_eq!(computer.switch("Phone", false), still_on(Why::Protected));
    let id = computer.id("Chat");
    let place = run_key(Hive::CurrentUser, "Chat");
    computer.platform.changes().not_started.push(place);
    let gone = Switched {
        state: StartupState::Unknown,
        left: Some(Why::Gone),
    };
    assert_eq!(computer.removals.switch_startup(&id, false), Ok(gone));
    let unknown: ItemId = serde_json::from_value(json!(Uuid::new_v4())).unwrap();
    let error = computer.removals.switch_startup(&unknown, false);
    assert_eq!(error.unwrap_err().code, ErrorCode::ItemNotFound);
    assert!(computer.platform.changes().switched.is_empty());
}

#[test]
fn the_helper_believes_only_the_list_of_the_system() {
    let computer = computer(|_| {});
    let platform = computer.platform.as_ref();
    let folder = computer.folder.path().join("admin");
    let ask = |place: StartupPlace, command: &str| {
        let item = Uuid::new_v4();
        let request = Request {
            id: Uuid::new_v4(),
            removal: Uuid::new_v4(),
            operation: Operation::SwitchStartup {
                item,
                place,
                command: Some(command.into()),
                is_on: false,
            },
        };
        let bytes = serde_json::to_vec(&request).unwrap();
        let file = computer.folder.path().join("request.json");
        std::fs::write(&file, &bytes).unwrap();
        let hash = elevated::hash(&bytes);
        elevated::run(&file, &hash, &folder, &[], platform, platform).unwrap();
        read_answer(&folder, request.id).unwrap()[&item]
    };
    let agent = r"C:\Old\agent.exe --quiet";
    let all_users = |name| run_key(Hive::AllUsers, name);
    assert_eq!(ask(all_users("Other"), agent), Some(Why::Gone));
    assert_eq!(ask(all_users("Agent"), "other.exe"), Some(Why::Changed));
    let own = run_key(Hive::CurrentUser, "Chat");
    assert_eq!(ask(own, &format!("{CHAT} --quiet")), Some(Why::Protected));
    assert!(platform.changes().switched.is_empty());
    assert_eq!(ask(all_users("Agent"), agent), None);
    assert_eq!(platform.changes().switched.len(), 1);
}
