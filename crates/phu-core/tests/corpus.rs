//! The matching and the safety rules on made-up computers. The form of the files is in
//! `tests/corpus/README.md`.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test stops at the first surprise"
)]

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use phu_core::features::apps::Apps;
use phu_core::matching::rules::Confidence;
use phu_core::model::app::{App, AppId, AppSource, Location, Scope};
use phu_core::plan::Item;
use phu_core::plan::store::Plans;
use phu_platform::fake::FakePlatform;

/// The lines after one `remove`.
struct Block {
    app: AppId,
    title: String,
    expected: Vec<(String, String)>,
}

fn read(text: &str) -> (FakePlatform, Vec<Block>) {
    let mut computer = FakePlatform::default();
    let mut blocks: Vec<Block> = Vec::new();
    let lines = text.lines().map(str::trim);
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let pair = |text: &str| {
            let (from, to) = text.split_once(" => ").unwrap();
            (from.to_owned(), to.to_owned())
        };
        if let Some(system) = line.strip_prefix("system ") {
            computer.is_mac = system == "mac";
        } else if let Some(text) = line.strip_prefix("app ") {
            let app = app(text, Scope::AllUsers, computer.is_mac);
            computer.all_users.push(app);
        } else if let Some(text) = line.strip_prefix("user app ") {
            let app = app(text, Scope::CurrentUser, computer.is_mac);
            computer.current_user.push(app);
        } else if let Some(text) = line.strip_prefix("hidden app ") {
            let app = app(text, Scope::AllUsers, computer.is_mac);
            computer.hidden_apps.push(app);
        } else if let Some(text) = line.strip_prefix("link ") {
            computer.links.extend([pair(text)]);
        } else if let Some(text) = line.strip_prefix("starts ") {
            let (file, program) = pair(text);
            computer.files.push(file.clone());
            computer.starts.insert(file, program);
        } else if let Some(text) = line.strip_prefix("remove ") {
            let (name, number) = match text.strip_prefix("2 ") {
                Some(name) => (name, 1),
                None => (text, 0),
            };
            let mut same = computer
                .all_users
                .iter()
                .chain(&computer.current_user)
                .filter(|app| app.name == name);
            blocks.push(Block {
                app: same
                    .nth(number)
                    .unwrap_or_else(|| panic!("{name}"))
                    .id
                    .clone(),
                title: text.into(),
                expected: Vec::new(),
            });
        } else {
            let (path, expected) = pair(line);
            computer.files.push(path.clone());
            blocks.last_mut().unwrap().expected.push((path, expected));
        }
    }
    // An app in an "app" line exists too. A trailing separator makes it a folder.
    let sign = if computer.is_mac { '/' } else { '\\' };
    let folders: Vec<String> = computer
        .files
        .iter()
        .filter(|path| !path.ends_with(".lnk") && !path.ends_with(".plist"))
        .map(|path| format!("{path}{sign}content"))
        .collect();
    computer.files.extend(folders);
    (computer, blocks)
}

fn app(text: &str, scope: Scope, is_mac: bool) -> App {
    let fields: Vec<&str> = text.split('|').map(str::trim).collect();
    let field = |index: usize| {
        let text = fields.get(index).copied().unwrap_or_default();
        (!text.is_empty()).then(|| text.to_owned())
    };
    let source = if is_mac {
        AppSource::MacBundle
    } else if field(3).is_some_and(|id| id.starts_with('{')) {
        AppSource::WindowsMsi
    } else {
        AppSource::WindowsRegistry
    };
    App {
        id: AppId::new(source, scope, text),
        name: field(0).unwrap(),
        source,
        scope,
        version: None,
        publisher: field(1),
        installed: None,
        location: field(2).map(|path| Location {
            path: path.into(),
            is_recorded: true,
        }),
        identifier: field(3),
        recorded_size: None,
        icon: None,
        uninstall: None,
    }
}

fn verdict(item: &Item) -> String {
    match (item.is_ticked, item.shared_with.first(), item.confidence) {
        (true, _, _) => "tick".into(),
        (_, Some(other), _) => format!("shared {other}"),
        (_, _, Confidence::Likely) => "likely".into(),
        (_, _, Confidence::Weak) => "weak".into(),
        (_, _, Confidence::Exact) => "exact, not ticked".into(),
    }
}

#[test]
fn every_made_up_computer_gets_the_expected_plans() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus");
    let mut problems = String::new();
    let (mut files, mut missed) = (0, 0);
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|end| end != "txt") {
            continue;
        }
        files += 1;
        let (computer, blocks) = read(&fs::read_to_string(&path).unwrap());
        let platform = Arc::new(computer);
        let apps = Arc::new(Apps::new(platform.clone()));
        let plans = Plans::new(platform, apps);
        for block in blocks {
            let plan = plans.create(&block.app).unwrap();
            let mut found: BTreeMap<String, String> = plan
                .items
                .iter()
                .map(|item| (FakePlatform::text(&item.target), verdict(item)))
                .collect();
            let mut problem = |place: &str, expected: &str, found: &str| {
                writeln!(
                    problems,
                    "{} | remove {} | {place}: expected {expected}, found {found}",
                    path.file_stem().unwrap().display(),
                    block.title,
                )
                .unwrap();
            };
            for (place, expected) in &block.expected {
                let found = found.remove(place).unwrap_or("none".into());
                if expected == "missed" && found == "none" {
                    missed += 1;
                } else if *expected != found {
                    problem(place, expected, &found);
                }
            }
            for (place, found) in found {
                problem(&place, "nothing here", &found);
            }
        }
    }
    println!("{files} computers, {missed} missed leftovers");
    assert!(files >= 5);
    assert_eq!(problems, "");
}
