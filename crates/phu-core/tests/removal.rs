//! Carries out plans on a made-up computer, also when everything goes wrong.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use phu_core::elevated::{self, Operation, Request, Wanted};
use phu_core::error::{EngineError, ErrorCode};
use phu_core::execute::{HistoryState, Removals, Why};
use phu_core::features::apps::Apps;
use phu_core::jobs::{JobContext, JobEvent, Jobs};
use phu_core::model::app::{App, Scope};
use phu_core::model::target::Target;
use phu_core::plan::store::Plans;
use phu_core::plan::{ItemId, Plan};
use phu_core::platform::Platform;
use phu_platform::fake::{FakePlatform, app};
use serde_json::Value;
use uuid::Uuid;

const ROAMING: &str = r"C:\Users\Sam\AppData\Roaming\Harbor Notes";
const LOCAL: &str = r"C:\Users\Sam\AppData\Local\Harbor Notes";
const SHARED: &str = r"C:\ProgramData\Harbor Notes";
const USER_KEY: &str = r"HKCU\SOFTWARE\Harbor Notes";
const ALL_KEY: &str = r"HKLM\SOFTWARE\Harbor Notes";
const PROGRAM: &str = r"C:\Program Files\Harbor Notes";

struct Computer {
    platform: Arc<FakePlatform>,
    plans: Arc<Plans>,
    removals: Arc<Removals>,
    folder: tempfile::TempDir,
    app: App,
}

/// What a removal answered: the rows, and the error if it failed.
struct Answer {
    rows: Vec<Value>,
    error: Option<EngineError>,
}

impl Answer {
    /// The place of every item and why it was left.
    fn items(&self) -> Vec<(String, Option<String>)> {
        self.rows
            .iter()
            .filter(|row| row["type"] == "item")
            .map(|row| {
                let text = |value: &Value| value.as_str().map(str::to_owned);
                (text(&row["place"]).unwrap(), text(&row["left"]))
            })
            .collect()
    }

    fn left(&self, place: &str) -> Option<String> {
        let place = shown(place);
        let items = self.items();
        let found = items.into_iter().find(|(it, _)| *it == place);
        found
            .unwrap_or_else(|| panic!("{place} is not in the answer"))
            .1
    }

    fn next(&self) -> Option<&Value> {
        let row = self.rows.iter().find(|row| row["type"] == "next")?;
        Some(&row["plan"])
    }
}

fn shown(text: &str) -> String {
    FakePlatform::target(text).to_string()
}

impl Computer {
    fn new(change: impl FnOnce(&mut FakePlatform)) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let app = app("Harbor Notes", Scope::AllUsers, Some(Path::new(PROGRAM)));
        let mut platform = FakePlatform {
            all_users: vec![app.clone()],
            files: [ROAMING, LOCAL, SHARED, USER_KEY, ALL_KEY, PROGRAM]
                .map(|place| format!(r"{place}\inner"))
                .into(),
            uninstaller_removes: vec![PROGRAM.into()],
            admin: Some(folder.path().join("admin")),
            ..FakePlatform::default()
        };
        change(&mut platform);
        let platform = Arc::new(platform);
        let apps = Arc::new(Apps::new(platform.clone() as Arc<dyn Platform>));
        let plans = Arc::new(Plans::new(platform.clone(), apps));
        let removals = Removals::new(
            platform.clone(),
            platform.clone(),
            plans.clone(),
            &folder.path().join("data"),
        )
        .without_waiting();
        Self {
            platform,
            plans,
            removals: Arc::new(removals),
            folder,
            app,
        }
    }

    fn plan(&self) -> Plan {
        self.plans.create(&self.app.id).unwrap()
    }

    fn execute(&self, plan: &Plan, items: Vec<ItemId>, skip: bool) -> Answer {
        let (removals, id) = (self.removals.clone(), plan.id.clone());
        run(move |job| removals.execute(&id, &items, skip, job))
    }

    /// Takes everything that is ticked.
    fn remove(&self) -> Answer {
        let plan = self.plan();
        self.execute(&plan, ticked(&plan), false)
    }

    fn is_there(&self, place: &str) -> bool {
        self.platform.is_there(place)
    }

    fn journal(&self) -> std::path::PathBuf {
        let files = fs::read_dir(self.folder.path().join("data/journal")).unwrap();
        files
            .map(|file| file.unwrap().path())
            .find(|path| path.extension().is_some_and(|end| end == "jsonl"))
            .unwrap()
    }
}

fn run(work: impl FnOnce(&JobContext) -> Result<(), EngineError> + Send + 'static) -> Answer {
    let (sender, receiver) = channel();
    let sender = Mutex::new(sender);
    let send = move |event| drop(sender.lock().unwrap().send(event));
    Jobs::default().start(send, work).unwrap();
    let (mut rows, mut error) = (Vec::new(), None);
    for event in receiver {
        match event {
            JobEvent::Partial { rows: more } => rows.extend(more),
            JobEvent::Failed { error: problem } => error = Some(problem),
            _ => {}
        }
    }
    Answer { rows, error }
}

fn ticked(plan: &Plan) -> Vec<ItemId> {
    let items = plan.items.iter().filter(|item| item.is_ticked);
    items.map(|item| item.id.clone()).collect()
}

const LEFTOVERS: [&str; 5] = [ROAMING, LOCAL, SHARED, USER_KEY, ALL_KEY];

#[test]
fn everything_is_moved_and_comes_back() {
    let computer = Computer::new(|_| {});
    let answer = computer.remove();
    assert_eq!(answer.error, None);
    for place in LEFTOVERS {
        assert_eq!(answer.left(place), None, "{place}");
        assert!(!computer.is_there(place), "{place}");
    }
    // The uninstaller was faster.
    assert_eq!(answer.left(PROGRAM).as_deref(), Some("gone"));
    assert!(answer.next().is_none());

    let history = computer.removals.history().unwrap();
    let [entry] = &history.entries[..] else {
        panic!("one removal");
    };
    assert!(entry.uninstaller_ran && !entry.was_interrupted);
    assert_eq!(entry.items.len(), LEFTOVERS.len());
    let items: Vec<_> = entry.items.iter().map(|item| item.id.clone()).collect();
    let returned = computer.removals.put_back(&entry.id, &items).unwrap();
    assert!(
        returned.iter().all(|item| item.left.is_none()),
        "{returned:?}"
    );
    for place in LEFTOVERS {
        assert!(computer.is_there(place), "{place}");
    }
    let history = computer.removals.history().unwrap();
    assert!(
        history.entries[0]
            .items
            .iter()
            .all(|item| item.state == HistoryState::Returned)
    );
    // Nothing can be put back twice.
    let again = computer.removals.put_back(&entry.id, &items).unwrap_err();
    assert_eq!(again.code, ErrorCode::ItemNotFound);
}

#[test]
fn only_what_was_chosen_is_moved() {
    let computer = Computer::new(|_| {});
    let plan = computer.plan();
    let one = plan.items.iter().find(|it| it.place == ROAMING).unwrap();
    let answer = computer.execute(&plan, vec![one.id.clone()], false);
    assert_eq!(answer.items(), [(ROAMING.to_owned(), None)]);
    assert!(!computer.is_there(ROAMING));
    assert!(computer.is_there(LOCAL) && computer.is_there(USER_KEY));
    // They were seen and not chosen, so they are not offered again.
    assert!(answer.next().is_none());
}

#[test]
fn an_uninstaller_that_leaves_the_app_stops_everything() {
    let computer = Computer::new(|platform| platform.uninstaller_fails = true);
    let answer = computer.remove();
    assert_eq!(
        answer.error.as_ref().unwrap().code,
        ErrorCode::StillInstalled
    );
    assert_eq!(answer.items(), []);
    assert!(LEFTOVERS.iter().all(|place| computer.is_there(place)));
    assert_eq!(computer.removals.history().unwrap().entries, []);

    // Then the user can decide to go without it.
    let plan = computer.plan();
    let answer = computer.execute(&plan, ticked(&plan), true);
    assert_eq!(answer.error, None);
    assert_eq!(answer.left(PROGRAM), None);
    assert!(!computer.is_there(PROGRAM));
}

#[test]
fn a_plan_works_once_and_only_with_its_own_items() {
    let computer = Computer::new(|_| {});
    let old = computer.plan();
    let plan = computer.plan();
    let code = |answer: Answer| answer.error.unwrap().code;
    assert_eq!(
        code(computer.execute(&old, ticked(&old), false)),
        ErrorCode::PlanNotFound
    );
    // An item of another plan does not use the plan up.
    assert_eq!(
        code(computer.execute(&plan, ticked(&old), false)),
        ErrorCode::ItemNotFound
    );
    assert!(LEFTOVERS.iter().all(|place| computer.is_there(place)));
    assert_eq!(computer.execute(&plan, ticked(&plan), false).error, None);
    assert_eq!(
        code(computer.execute(&plan, ticked(&plan), false)),
        ErrorCode::PlanNotFound
    );
}

#[test]
fn what_changed_after_the_review_stays() {
    let computer = Computer::new(|_| {});
    let plan = computer.plan();
    computer
        .platform
        .changes()
        .replaced
        .extend([ROAMING.into(), SHARED.into()]);
    let answer = computer.execute(&plan, ticked(&plan), false);
    for place in [ROAMING, SHARED] {
        assert_eq!(answer.left(place).as_deref(), Some("changed"), "{place}");
        assert!(computer.is_there(place));
    }
    assert_eq!(answer.left(LOCAL), None);
}

#[test]
fn an_app_that_was_installed_after_the_review_keeps_its_files() {
    let computer = Computer::new(|_| {});
    let plan = computer.plan();
    let mut newer = app("Harbor Notes", Scope::CurrentUser, None);
    newer.publisher = Some("Somebody Else".into());
    computer.platform.changes().installed.push(newer);
    let answer = computer.execute(&plan, ticked(&plan), false);
    assert_eq!(answer.left(ROAMING).as_deref(), Some("changed"));
    assert!(computer.is_there(ROAMING));
}

#[test]
fn an_app_that_was_installed_inside_an_item_after_the_review_keeps_it() {
    let computer = Computer::new(|_| {});
    let plan = computer.plan();
    let inside = format!(r"{ROAMING}\inner");
    let newer = app("Tide", Scope::CurrentUser, Some(Path::new(&inside)));
    computer.platform.changes().installed.push(newer);
    let answer = computer.execute(&plan, ticked(&plan), false);
    assert!(answer.left(ROAMING).is_some());
    assert!(computer.is_there(ROAMING));
    assert_eq!(answer.left(LOCAL), None);
}

#[test]
fn an_item_in_use_stays_and_can_be_tried_again() {
    let computer = Computer::new(|platform| {
        platform.busy.insert(LOCAL.into());
    });
    let answer = computer.remove();
    assert_eq!(answer.left(LOCAL).as_deref(), Some("inUse"));
    assert!(computer.is_there(LOCAL));
    assert!(!computer.is_there(ROAMING));
    let next = answer.next().unwrap();
    assert_eq!(next["items"].as_array().unwrap().len(), 1);
    assert_eq!(next["items"][0]["place"], LOCAL);
    assert_eq!(next["uninstaller"], Value::Null);
}

#[test]
fn what_is_found_after_the_uninstaller_is_only_offered() {
    // The place is locked during the review and can be read after it.
    let late = r"C:\ProgramData\Harbor Notes Cache";
    let computer = Computer::new(|platform| {
        platform.files.push(format!(r"{late}\inner"));
        platform.uninstaller_removes.push("nothing".into());
    });
    computer.platform.changes().deleted.insert(late.into());
    let plan = computer.plan();
    computer.platform.changes().deleted.remove(late);
    let answer = computer.execute(&plan, ticked(&plan), false);
    let next = answer.next().unwrap();
    assert_eq!(next["items"][0]["place"], late);
    assert!(computer.is_there(late));
}

#[test]
fn without_administrator_rights_only_those_items_stay() {
    let computer = Computer::new(|platform| platform.admin = None);
    let answer = computer.remove();
    for place in [SHARED, ALL_KEY] {
        assert_eq!(answer.left(place).as_deref(), Some("declined"), "{place}");
        assert!(computer.is_there(place));
    }
    for place in [ROAMING, LOCAL, USER_KEY] {
        assert_eq!(answer.left(place), None, "{place}");
    }
}

#[test]
fn a_running_app_without_an_uninstaller_must_be_closed_first() {
    let computer = Computer::new(|platform| platform.is_running = true);
    let plan = computer.plan();
    let answer = computer.execute(&plan, ticked(&plan), true);
    assert_eq!(answer.error.unwrap().code, ErrorCode::AppRunning);
    assert!(computer.is_there(ROAMING));
    // The plan is still good after the app was closed.
    assert_eq!(computer.execute(&plan, ticked(&plan), false).error, None);
}

#[test]
fn a_key_that_cannot_be_copied_is_not_deleted() {
    let computer = Computer::new(|platform| {
        platform.locked.insert(USER_KEY.into());
        platform.locked.insert(ALL_KEY.into());
    });
    let answer = computer.remove();
    for key in [USER_KEY, ALL_KEY] {
        assert_eq!(answer.left(key).as_deref(), Some("denied"), "{key}");
        assert!(computer.is_there(key));
    }
}

#[test]
fn nothing_is_overwritten_when_it_comes_back() {
    let computer = Computer::new(|_| {});
    computer.remove();
    let entry = computer.removals.history().unwrap().entries.remove(0);
    let item = entry.items.iter().find(|it| it.place == ROAMING).unwrap();
    // The app was installed again and made a new folder.
    let bin = format!("bin:{ROAMING}");
    let original = computer
        .platform
        .changes()
        .moved
        .insert(bin.clone(), "elsewhere".into());
    assert_eq!(original.as_deref(), Some(ROAMING));
    let returned = computer
        .removals
        .put_back(&entry.id, std::slice::from_ref(&item.id))
        .unwrap();
    assert!(returned[0].left.is_some());
    assert!(computer.is_there(ROAMING) && computer.is_there(&bin));
}

#[test]
fn a_changed_journal_cannot_put_something_into_a_protected_place() {
    let computer = Computer::new(|_| {});
    computer.remove();
    let journal = computer.journal();
    let text = fs::read_to_string(&journal).unwrap();
    let json = |place: &str| serde_json::to_string(place).unwrap();
    let protected = r"C:\Windows\System32\Harbor Notes";
    let changed = text.replace(&json(ROAMING), &json(protected));
    assert_ne!(changed, text);
    fs::write(&journal, changed).unwrap();
    let entry = computer.removals.history().unwrap().entries.remove(0);
    let item = entry.items.iter().find(|it| it.place == protected).unwrap();
    let returned = computer
        .removals
        .put_back(&entry.id, std::slice::from_ref(&item.id))
        .unwrap();
    assert_eq!(returned[0].left, Some(Why::Protected));
    assert!(!computer.is_there(protected));
}

#[test]
fn a_stop_after_any_line_is_told_right_at_the_next_start() {
    let count = {
        let computer = Computer::new(|_| {});
        computer.remove();
        fs::read_to_string(computer.journal())
            .unwrap()
            .lines()
            .count()
    };
    for kept in 1..count {
        let computer = Computer::new(|_| {});
        computer.remove();
        let text = fs::read_to_string(computer.journal()).unwrap();
        let lines: Vec<_> = text.lines().take(kept).collect();
        // The last line was only written in part.
        fs::write(computer.journal(), lines.join("\n") + "\n{\"line\":\"do").unwrap();
        computer.removals.recover().unwrap();
        let entries = computer.removals.history().unwrap().entries;
        let intents: Vec<_> = lines
            .iter()
            .filter(|it| it.contains(r#""line":"intent""#))
            .collect();
        if intents.is_empty() {
            continue;
        }
        assert!(entries[0].was_interrupted);
        // Everything that was moved is known, with its place.
        assert_eq!(entries[0].items.len(), intents.len(), "after line {kept}");
        let ids: Vec<_> = entries[0].items.iter().map(|it| it.id.clone()).collect();
        let returned = computer.removals.put_back(&entries[0].id, &ids).unwrap();
        assert!(
            returned.iter().all(|it| it.left.is_none()),
            "after line {kept}"
        );
        // A second look changes nothing.
        computer.removals.recover().unwrap();
        assert_eq!(computer.removals.history().unwrap().entries.len(), 1);
    }
}

#[test]
fn a_stop_between_the_line_and_the_move_leaves_the_item() {
    let computer = Computer::new(|_| {});
    computer.remove();
    let text = fs::read_to_string(computer.journal()).unwrap();
    let until = text
        .lines()
        .position(|it| it.contains(r#""line":"intent""#))
        .unwrap();
    let lines: Vec<_> = text.lines().take(until + 1).collect();
    fs::write(computer.journal(), lines.join("\n")).unwrap();
    // As if nothing had been moved.
    *computer.platform.changes() = Default::default();
    computer.removals.recover().unwrap();
    let entries = computer.removals.history().unwrap().entries;
    assert!(entries[0].items.is_empty() && entries[0].uninstaller_ran);
}

#[test]
fn only_the_quarantine_can_be_deleted_for_good() {
    let computer = Computer::new(|_| {});
    computer.remove();
    let entry = computer.removals.history().unwrap().entries.remove(0);
    let (inside, outside): (Vec<_>, Vec<_>) =
        entry.items.iter().partition(|item| item.is_in_quarantine);
    let id = |item: &phu_core::execute::HistoryItem| item.id.clone();
    let refused = computer.removals.purge(&entry.id, &[id(outside[0])]);
    assert_eq!(refused.unwrap_err().code, ErrorCode::ItemNotFound);
    let ids: Vec<_> = inside.iter().map(|item| id(item)).collect();
    let purged = computer.removals.purge(&entry.id, &ids).unwrap();
    assert!(purged.iter().all(|item| item.left.is_none()));
    let entry = computer.removals.history().unwrap().entries.remove(0);
    let gone = entry
        .items
        .iter()
        .filter(|it| it.state == HistoryState::Gone);
    assert_eq!(gone.count(), ids.len());
}

/// Asks the helper directly, as an attacker would.
fn ask(computer: &Computer, wanted: Wanted) -> Option<String> {
    let request = Request {
        id: Uuid::new_v4(),
        removal: Uuid::new_v4(),
        operation: Operation::Quarantine {
            items: vec![wanted.clone()],
            other_apps: Vec::new(),
        },
    };
    let bytes = serde_json::to_vec(&request).unwrap();
    let file = computer.folder.path().join("request");
    fs::write(&file, &bytes).unwrap();
    let folder = computer.platform.admin.clone().unwrap();
    let platform = computer.platform.as_ref();
    let installed = [r"C:\Program Files\Other\App".to_owned()];
    elevated::run(
        &file,
        &elevated::hash(&bytes),
        &folder,
        &installed,
        platform,
        platform,
    )
    .unwrap();
    let answer = elevated::read_answer(&folder, request.id).unwrap();
    let why = answer[&wanted.item]?;
    Some(serde_json::to_value(why).unwrap().as_str().unwrap().into())
}

#[test]
fn the_helper_checks_everything_itself() {
    let computer = Computer::new(|platform| {
        platform.files.extend(
            [
                r"C:\Windows\System32\inner",
                r"C:\Users\Sam\Documents\inner",
                r"C:\Program Files\Other\App\inner",
                r"HKLM\SOFTWARE\Microsoft\inner",
            ]
            .map(Into::into),
        );
    });
    let wanted = |place: &str| {
        let target = FakePlatform::target(place);
        Wanted {
            item: Uuid::new_v4(),
            id: computer.platform.facts(&target).id,
            target,
        }
    };
    for place in [
        r"C:\Windows\System32",
        r"C:\Users\Sam\Documents",
        r"C:\Program Files\Other",
        r"HKLM\SOFTWARE\Microsoft",
        USER_KEY,
    ] {
        assert_eq!(
            ask(&computer, wanted(place)).as_deref(),
            Some("protected"),
            "{place}"
        );
        assert!(computer.is_there(place), "{place}");
    }
    let without_id = Wanted {
        id: None,
        ..wanted(SHARED)
    };
    assert_eq!(ask(&computer, without_id).as_deref(), Some("changed"));
    assert_eq!(ask(&computer, wanted(SHARED)), None);
    assert!(!computer.is_there(SHARED));
}

#[test]
fn the_helper_refuses_a_request_that_was_changed_or_is_unknown() {
    let computer = Computer::new(|_| {});
    let folder = computer.platform.admin.clone().unwrap();
    let file = computer.folder.path().join("request");
    let platform = computer.platform.as_ref();
    let run = |hash: &str| elevated::run(&file, hash, &folder, &[], platform, platform);
    let target = Target::File(SHARED.into());
    let text = serde_json::json!({
        "id": Uuid::new_v4(),
        "removal": Uuid::new_v4(),
        "operation": { "quarantine": {
            "items": [{ "item": Uuid::new_v4(), "target": target, "id": null }],
            "otherApps": [],
        }},
    })
    .to_string();
    fs::write(&file, text.replace("Harbor", "Hidden")).unwrap();
    assert!(run(&elevated::hash(text.as_bytes())).is_err());
    let unknown = text.replace("quarantine", "deleteForGood");
    let more = text.replacen('{', r#"{"command":"x","#, 1);
    for text in [unknown, more, String::new()] {
        fs::write(&file, &text).unwrap();
        assert!(run(&elevated::hash(text.as_bytes())).is_err(), "{text}");
    }
    assert!(!folder.exists());
    assert!(computer.is_there(SHARED));
}
