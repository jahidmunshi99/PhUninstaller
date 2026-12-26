//! Newer versions on a made-up computer with a made-up internet.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test stops at the first surprise"
)]

use std::sync::{Arc, Mutex};

use phu_core::error::ErrorCode;
use phu_core::features::apps::Apps;
use phu_core::features::updates::{Checked, UpdateSource, Updates, UpdatesFound};
use phu_core::jobs::{JobContext, JobEvent};
use phu_core::model::app::{AppId, AppSource, Scope};
use phu_core::platform::AppPlace;
use phu_platform::fake::{FakePlatform, app};
use serde_json::{Value, json};

const RELEASE: &str = "https://api.github.com/repos/jahidmunshi99/PhUninstaller/releases/latest";

fn id(name: &str) -> AppId {
    AppId::new(AppSource::WindowsRegistry, Scope::AllUsers, name)
}

fn checked(name: &str, newest: &str, is_newer: bool, page: Option<&str>) -> Checked {
    Checked {
        app: id(name),
        newest: newest.into(),
        is_newer,
        source: UpdateSource::WinGet,
        page: page.map(Into::into),
    }
}

fn start(platform: FakePlatform) -> (Arc<FakePlatform>, Updates) {
    let platform = Arc::new(platform);
    let apps = Arc::new(Apps::new(platform.clone()));
    (platform.clone(), Updates::new(platform, apps))
}

fn scan(updates: &Updates) -> Vec<Value> {
    let rows = Arc::new(Mutex::new(Vec::new()));
    let all = Arc::clone(&rows);
    let job = JobContext::here(move |event| {
        if let JobEvent::Partial { rows } = event {
            all.lock().unwrap().extend(rows);
        }
    });
    updates.scan(&job).unwrap();
    rows.lock().unwrap().clone()
}

#[test]
fn what_nobody_knows_is_not_up_to_date() {
    let (platform, updates) = start(FakePlatform {
        all_users: ["New", "Same", "Odd", "Unknown"]
            .map(|name| app(name, Scope::AllUsers, None))
            .into(),
        updates: UpdatesFound {
            checked: vec![
                checked("New", "2.0", true, Some("https://example.com/new")),
                checked("Same", "1.0", false, Some("https://example.com/same")),
                checked("Odd", "2.0", true, Some("file:///C:/Windows")),
                checked("Not installed", "2.0", true, None),
            ],
            failed: vec![UpdateSource::Homebrew],
        },
        ..FakePlatform::default()
    });
    let rows = scan(&updates);
    let [new, odd, summary] = &rows[..] else {
        panic!("{rows:?}");
    };
    assert_eq!(new["installed"], "1.0");
    assert_eq!(new["newest"], "2.0");
    assert_eq!(new["hasPage"], true);
    assert_eq!(odd["hasPage"], false);
    assert_eq!(
        summary,
        &json!({ "type": "summary", "current": [{ "name": "Same", "version": "1.0" }], "notChecked": ["Unknown"], "failed": ["homebrew"] })
    );

    updates.open(&id("New")).unwrap();
    for other in ["Same", "Odd", "Unknown"] {
        let error = updates.open(&id(other)).unwrap_err();
        assert_eq!(error.code, ErrorCode::AppNotFound, "{other}");
    }
    assert_eq!(platform.changes().pages, ["https://example.com/new"]);
}

#[test]
fn without_a_list_of_apps_nothing_is_said() {
    let (_, updates) = start(FakePlatform {
        broken: vec![
            AppPlace::RegistryAllUsers,
            AppPlace::RegistryAllUsers32,
            AppPlace::RegistryCurrentUser,
            AppPlace::StorePackages,
        ],
        ..FakePlatform::default()
    });
    let error = updates.scan(&JobContext::here(|_| {})).unwrap_err();
    assert_eq!(error.code, ErrorCode::AppsUnreadable);
}

#[test]
fn a_newer_phuninstaller_is_found_and_only_its_page_is_opened() {
    let with = |answer: &str| FakePlatform {
        web: [(RELEASE.to_owned(), answer.to_owned())].into(),
        ..FakePlatform::default()
    };
    let (platform, updates) = start(with(r#"{"tag_name":"v1.10.0","draft":false}"#));
    let own = |version: &str| {
        let own = updates.own(version).unwrap();
        (own.newest.unwrap(), own.is_newer)
    };
    assert_eq!(own("1.9.0"), ("1.10.0".into(), true));
    assert_eq!(own("1.10.0"), ("1.10.0".into(), false));
    assert_eq!(own("2.0.0"), ("1.10.0".into(), false));
    updates.open_own().unwrap();
    assert_eq!(
        platform.changes().pages,
        ["https://github.com/jahidmunshi99/PhUninstaller/releases/latest"]
    );

    // Nothing was released yet.
    let (_, updates) = start(FakePlatform::default());
    assert_eq!(updates.own("0.1.0").unwrap().newest, None);
    // No answer is no "you have the newest version".
    let offline = FakePlatform {
        is_offline: true,
        ..FakePlatform::default()
    };
    for platform in [offline, with("<html>")] {
        let error = start(platform).1.own("0.1.0").unwrap_err();
        assert_eq!(error.code, ErrorCode::UpdateCheckFailed);
    }
}
