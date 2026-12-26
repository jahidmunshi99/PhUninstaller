//! The app list on a made-up system.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test stops at the first surprise"
)]

use std::fs;
use std::path::Path;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use phu_core::error::ErrorCode;
use phu_core::features::apps::{AppRow, Apps};
use phu_core::jobs::{JobEvent, Jobs, Outcome};
use phu_core::model::app::{App, AppId, AppSource, Scope};
use phu_core::model::size::Size;
use phu_core::platform::AppPlace;
use phu_platform::fake::{FakePlatform, app};
use serde_json::{Value, json};

/// Runs a whole scan and returns its rows and its last message.
fn scan(platform: FakePlatform) -> (Vec<Value>, JobEvent) {
    let (sender, receiver) = channel();
    let apps = Arc::new(Apps::new(Arc::new(platform)));
    Jobs::default()
        .start(
            move |event| drop(sender.send(event)),
            move |job| apps.scan(job),
        )
        .unwrap();
    let mut rows = Vec::new();
    loop {
        match receiver.recv_timeout(Duration::from_secs(20)).unwrap() {
            JobEvent::Partial { rows: more } => rows.extend(more),
            JobEvent::Progress { .. } => {}
            last => return (rows, last),
        }
    }
}

fn of_type<'a>(rows: &'a [Value], kind: &str) -> Vec<&'a Value> {
    rows.iter().filter(|row| row["type"] == kind).collect()
}

fn folder_with(bytes: usize) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("file"), vec![0; bytes]).unwrap();
    folder
}

#[test]
fn names_come_first_and_then_every_icon_and_size() {
    let folder = folder_with(100);
    let (rows, last) = scan(FakePlatform {
        all_users: vec![app("A", Scope::AllUsers, Some(folder.path()))],
        current_user: vec![app("A", Scope::CurrentUser, None)],
        hidden: 3,
        ..FakePlatform::default()
    });
    assert_eq!(
        last,
        JobEvent::Done {
            outcome: Outcome::Finished
        }
    );
    let first_update = rows.iter().position(|row| row["type"] == "update").unwrap();
    assert!(
        rows[first_update..]
            .iter()
            .all(|row| row["type"] == "update")
    );

    let apps = of_type(&rows, "app");
    assert_eq!(apps.len(), 2, "one row for each installation");
    assert_ne!(apps[0]["id"], apps[1]["id"]);
    assert_eq!(apps[0]["scope"], "allUsers");
    assert_eq!(apps[1]["scope"], "currentUser");
    assert_eq!(of_type(&rows, "place")[0]["hidden"], 3);

    let updates = of_type(&rows, "update");
    let of = |id: &Value, field: &str| {
        updates
            .iter()
            .find(|row| row["id"] == *id && row.get(field).is_some())
            .map(|row| row[field].clone())
    };
    assert_eq!(
        of(&apps[0]["id"], "size"),
        Some(json!({ "kind": "known", "bytes": 100 }))
    );
    assert_eq!(
        of(&apps[1]["id"], "size"),
        Some(json!({ "kind": "unknown" }))
    );
    assert_eq!(
        of(&apps[0]["id"], "icon"),
        Some(json!("data:image/png;base64,cG5n"))
    );
}

#[test]
fn a_place_that_cannot_be_read_is_named_and_the_rest_is_shown() {
    let (rows, last) = scan(FakePlatform {
        current_user: vec![app("A", Scope::CurrentUser, None)],
        broken: vec![AppPlace::RegistryAllUsers],
        ..FakePlatform::default()
    });
    assert!(matches!(last, JobEvent::Done { .. }));
    assert_eq!(of_type(&rows, "app").len(), 1);
    assert_eq!(
        of_type(&rows, "placeFailed"),
        [&json!({ "type": "placeFailed", "place": "registryAllUsers" })]
    );
}

#[test]
fn if_nothing_can_be_read_the_scan_fails_and_is_not_empty() {
    let (_, last) = scan(FakePlatform {
        broken: vec![AppPlace::RegistryAllUsers, AppPlace::RegistryCurrentUser],
        ..FakePlatform::default()
    });
    let JobEvent::Failed { error } = last else {
        panic!("the scan did not fail");
    };
    assert_eq!(error.code, ErrorCode::AppsUnreadable);
}

fn size(platform: FakePlatform, app: &App) -> Option<Size> {
    Apps::new(Arc::new(platform)).size(app, || false)
}

#[test]
fn a_shared_folder_is_not_measured() {
    let folder = folder_with(100);
    let mut app = app("A", Scope::AllUsers, Some(folder.path()));
    let platform = || FakePlatform {
        shared: [folder.path().to_owned()].into(),
        ..FakePlatform::default()
    };
    assert_eq!(size(platform(), &app), Some(Size::Unknown));
    app.recorded_size = Some(7);
    assert_eq!(size(platform(), &app), Some(Size::Partial { bytes: 7 }));
    assert_eq!(
        size(FakePlatform::default(), &app),
        Some(Size::Known { bytes: 100 }),
        "a measured size is better than the recorded one"
    );
}

#[test]
fn questions_need_the_id_of_a_listed_app() {
    let folder = folder_with(1);
    let listed = app("A", Scope::AllUsers, Some(folder.path()));
    let gone = app("B", Scope::AllUsers, Some(Path::new("/no/such/folder")));
    let platform = Arc::new(FakePlatform {
        all_users: vec![listed.clone(), gone.clone()],
        ..FakePlatform::default()
    });
    let apps = Apps::new(platform.clone());
    let not_listed = apps.details(&listed.id).unwrap_err();
    assert_eq!(not_listed.code, ErrorCode::AppNotFound);

    let rows = Mutex::new(Vec::<AppRow>::new());
    apps.list(|row| rows.lock().unwrap().push(row)).unwrap();
    let details = serde_json::to_value(apps.details(&listed.id).unwrap()).unwrap();
    assert_eq!(details["state"], "notRunning");
    assert_eq!(details["signature"]["by"], "Example Ltd");
    assert_eq!(details["location"], folder.path().to_str().unwrap());

    apps.show_folder(&listed.id).unwrap();
    assert_eq!(*platform.opened.lock().unwrap(), [folder.path()]);
    assert_eq!(
        apps.show_folder(&gone.id).unwrap_err().code,
        ErrorCode::OpenFailed
    );
    let unknown = AppId::new(AppSource::MacBundle, Scope::AllUsers, "x");
    assert_eq!(
        apps.show_folder(&unknown).unwrap_err().code,
        ErrorCode::AppNotFound
    );
}
