//! The desktop app around the engine: the window, the commands and the log. It holds no rules about
//! what may be removed. See `docs/04-ARCHITECTURE.md`.

pub mod commands;
pub mod logging;
pub mod own_update;

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;

use phu_core::actions::Actions;
use phu_core::execute::Removals;
use phu_core::features::apps::Apps;
use phu_core::features::updates::Updates;
use phu_core::jobs::Jobs;
use phu_core::plan::store::Plans;
use phu_core::platform::Platform;
use phu_core::settings::SettingsStore;
use phu_platform::AppFolders;
use tauri::Manager;
use tauri::webview::NewWindowResponse;

/// Opens the window and runs until the user quits.
///
/// # Errors
///
/// If the user's folders are unknown, or the window or the web view cannot be created.
pub fn run() -> Result<(), Box<dyn Error>> {
    let folders = AppFolders::of_current_user().ok_or("the system does not name a home folder")?;
    // Without a log the app still works, so a problem here must not stop the start.
    if let Err(error) = logging::start(&folders.logs) {
        eprintln!("The log cannot be written: {error}");
    }
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Started");

    let store = SettingsStore::new(&folders.data);
    let theme = match store.load() {
        Ok(settings) => commands::settings::window_theme(settings.theme),
        // The interface asks again and shows the problem.
        Err(error) => {
            tracing::error!(%error, "The settings cannot be read");
            None
        }
    };

    let system = Computer {
        platform: phu_platform::current(),
        actions: Arc::new(phu_platform::Changes),
        data: folders.data,
    };
    with_commands(tauri::Builder::default(), store, system)
        .setup(move |app| {
            open_window(app.handle(), theme)?;
            let removals = Arc::clone(&app.state::<Arc<Removals>>());
            std::thread::spawn(move || {
                if let Err(error) = removals.recover() {
                    tracing::warn!(%error, "The journals were not looked through");
                }
            });
            Ok(())
        })
        .run(context())?;
    Ok(())
}

/// Opens the window from `tauri.conf.json`. It only ever shows the app itself and opens no other.
fn open_window(app: &tauri::AppHandle, theme: Option<tauri::Theme>) -> tauri::Result<()> {
    tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
        .theme(theme)
        .on_navigation(is_app_page)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;
    Ok(())
}

/// Tells if an address is a page of the app: its own in a release, the Vite server while developing.
fn is_app_page(url: &tauri::Url) -> bool {
    let is_dev_server =
        cfg!(debug_assertions) && url.host_str() == Some("localhost") && url.port() == Some(1430);
    url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost") || is_dev_server
}

/// The settings from `tauri.conf.json` and the permissions. The macro may be used only once, because
/// on macOS it also defines a symbol; the app and the tests share this function.
fn context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

/// The system that the engine works on, and the folder of PhUninstaller.
struct Computer {
    platform: Arc<dyn Platform>,
    actions: Arc<dyn Actions>,
    data: PathBuf,
}

/// Adds the state and every command. The tests use the same list as the app.
fn with_commands<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    store: SettingsStore,
    computer: Computer,
) -> tauri::Builder<R> {
    let Computer {
        platform,
        actions,
        data,
    } = computer;
    let apps = Arc::new(Apps::new(Arc::clone(&platform)));
    let updates = Arc::new(Updates::new(Arc::clone(&platform), Arc::clone(&apps)));
    let plans = Arc::new(Plans::new(Arc::clone(&platform), Arc::clone(&apps)));
    let removals = Removals::new(Arc::clone(&platform), actions, Arc::clone(&plans), &data);
    builder
        // Its own commands stay closed to the interface: the capabilities do not name them.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(store)
        .manage(Jobs::default())
        .manage(apps)
        .manage(plans)
        .manage(Arc::new(removals))
        .manage(updates)
        .manage(platform)
        .invoke_handler(tauri::generate_handler![
            commands::apps::apps_details,
            commands::apps::apps_show_folder,
            commands::info::app_info,
            commands::jobs::job_cancel,
            commands::jobs::job_start,
            commands::plans::plan_choose,
            commands::plans::plan_create,
            commands::plans::plan_measure,
            commands::removals::history_list,
            commands::removals::history_restore,
            commands::removals::plan_execute,
            commands::removals::quarantine_purge,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::startup::startup_set,
            commands::system::system_access,
            commands::system::system_open,
            commands::updates::own_update,
            commands::updates::own_update_install,
            commands::updates::own_update_open,
            commands::updates::update_open,
        ])
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use phu_core::model::app::Scope;
    use phu_platform::fake::{self, FakePlatform};
    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;

    use super::*;

    const RELEASE: &str =
        "https://api.github.com/repos/jahidmunshi99/PhUninstaller/releases/latest";

    /// The app without a real window, with its data in a temporary folder.
    struct TestApp {
        window: tauri::WebviewWindow<MockRuntime>,
        _app: tauri::App<MockRuntime>,
        _folder: tempfile::TempDir,
    }

    impl TestApp {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let platform = FakePlatform {
                all_users: vec![fake::app("Example", Scope::AllUsers, None)],
                web: [(RELEASE.into(), r#"{"tag_name":"v2.0.0"}"#.into())].into(),
                files: vec![r"C:\ProgramData\Example\file".into()],
                ..FakePlatform::default()
            };
            let store = SettingsStore::new(folder.path());
            let platform = Arc::new(platform);
            let computer = Computer {
                platform: platform.clone(),
                actions: platform,
                data: folder.path().into(),
            };
            let app = with_commands(mock_builder(), store, computer)
                .build(context())
                .unwrap();
            let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
                .build()
                .unwrap();
            Self {
                window,
                _app: app,
                _folder: folder,
            }
        }

        /// Calls a command the way the interface does, with permissions and all.
        fn call(&self, command: &str, body: Value) -> Result<Value, Value> {
            let url = if cfg!(windows) {
                "http://tauri.localhost"
            } else {
                "tauri://localhost"
            };
            let request = InvokeRequest {
                cmd: command.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: url.parse().unwrap(),
                body: InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            };
            get_ipc_response(&self.window, request).map(|answer| answer.deserialize().unwrap())
        }
    }

    /// An example that the tests of the interface read too, so that both sides agree.
    fn example(name: &str) -> Value {
        let file = format!("{}/../../tests/ipc/{name}.json", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
    }

    #[test]
    fn app_info_has_the_agreed_form() {
        let mut expected = example("app-info");
        expected["version"] = json!(env!("CARGO_PKG_VERSION"));
        expected["platform"] = json!(phu_platform::System::CURRENT);
        assert_eq!(TestApp::new().call("app_info", json!({})), Ok(expected));
    }

    #[test]
    fn settings_are_saved_and_read_back() {
        let app = TestApp::new();
        assert_eq!(
            app.call("settings_get", json!({})),
            Ok(json!({ "theme": "system", "isExpert": false, "checksForUpdates": true }))
        );
        let dark = example("settings");
        assert_eq!(
            app.call("settings_set", json!({ "settings": dark })),
            Ok(dark.clone())
        );
        assert_eq!(app.call("settings_get", json!({})), Ok(dark));
    }

    #[test]
    fn wrong_settings_are_refused_and_change_nothing() {
        let app = TestApp::new();
        for wrong in [
            json!({ "theme": "purple" }),
            json!({ "theme": "dark", "isExpert": true, "checksForUpdates": false, "path": "C:\\" }),
            json!({ "theme": "dark" }),
            json!({}),
        ] {
            assert!(
                app.call("settings_set", json!({ "settings": wrong }))
                    .is_err()
            );
        }
        assert_eq!(
            app.call("settings_get", json!({})),
            Ok(json!({ "theme": "system", "isExpert": false, "checksForUpdates": true }))
        );
    }

    #[test]
    fn a_feature_without_a_scan_is_refused() {
        let error = TestApp::new()
            .call(
                "job_start",
                json!({ "feature": "history", "events": "__CHANNEL__:1" }),
            )
            .unwrap_err();
        assert_eq!(error, example("error"));
    }

    #[test]
    fn a_question_needs_an_app_of_the_list() {
        let app = TestApp::new();
        let id = fake::app("Example", Scope::AllUsers, None).id;
        let ask = |command: &str| app.call(command, json!({ "appId": id }));
        assert_eq!(ask("apps_details").unwrap_err()["code"], "APP_NOT_FOUND");

        let start = json!({ "feature": "apps", "events": "__CHANNEL__:1" });
        assert!(app.call("job_start", start).unwrap().is_string());
        // The list is there a moment after the start.
        let end = Instant::now() + Duration::from_secs(20);
        let details = loop {
            match ask("apps_details") {
                Ok(details) => break details,
                Err(error) => assert!(Instant::now() < end, "{error}"),
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let mut expected = example("app-details");
        expected["id"] = json!(id);
        assert_eq!(details, expected);
        assert_eq!(ask("apps_show_folder").unwrap_err()["code"], "OPEN_FAILED");
        let path = json!({ "appId": "C:\\Windows" });
        let refused = app.call("apps_show_folder", path).unwrap_err();
        assert_eq!(refused["code"], "APP_NOT_FOUND");
    }

    #[test]
    fn a_plan_has_the_agreed_form_and_can_be_measured() {
        let app = TestApp::new();
        let id = fake::app("Example", Scope::AllUsers, None).id;
        let plan = app.call("plan_create", json!({ "appId": id })).unwrap();
        let mut expected = example("plan");
        // The ids are new every time.
        expected["id"] = plan["id"].clone();
        expected["appId"] = json!(id);
        expected["items"][0]["id"] = plan["items"][0]["id"].clone();
        assert_eq!(plan, expected);

        let measure = json!({ "planId": plan["id"], "events": "__CHANNEL__:1" });
        assert!(app.call("plan_measure", measure).unwrap().is_string());
        let missing = json!({ "appId": "C:\\ProgramData\\Example" });
        let refused = app.call("plan_create", missing).unwrap_err();
        assert_eq!(refused["code"], "APP_NOT_FOUND");
    }

    #[test]
    fn only_items_of_a_scan_can_be_chosen() {
        let app = TestApp::new();
        let choose = |feature: &str| {
            let id = "00000000-0000-0000-0000-000000000000";
            let input = json!({ "feature": feature, "itemIds": [id] });
            app.call("plan_choose", input).unwrap_err()["code"].clone()
        };
        let path = json!({ "feature": "leftovers", "itemIds": ["C:\\Windows"] });
        assert!(app.call("plan_choose", path).is_err());
        assert_eq!(choose("leftovers"), "PLAN_EXPIRED");
        assert_eq!(choose("startup"), "FEATURE_UNAVAILABLE");
        let start = json!({ "feature": "cleanup", "events": "__CHANNEL__:1" });
        assert!(app.call("job_start", start).unwrap().is_string());
    }

    #[test]
    fn only_startup_items_of_the_list_can_be_switched() {
        let app = TestApp::new();
        let switch = |id: &str| {
            let input = json!({ "itemId": id, "isOn": false });
            app.call("startup_set", input).unwrap_err()
        };
        let unknown = switch("00000000-0000-0000-0000-000000000000");
        assert_eq!(unknown["code"], "ITEM_NOT_FOUND");
        assert!(switch("C:\\Windows").get("code").is_none());
    }

    #[test]
    fn newer_versions_are_asked_for_and_only_known_pages_open() {
        let app = TestApp::new();
        assert_eq!(app.call("own_update", json!({})), Ok(example("own-update")));
        assert_eq!(app.call("own_update_open", json!({})), Ok(Value::Null));
        // The interface cannot go around the engine and ask the plug-in itself.
        for command in ["check", "download_and_install"] {
            let command = format!("plugin:updater|{command}");
            assert!(app.call(&command, json!({})).is_err());
        }
        let start = json!({ "feature": "updates", "events": "__CHANNEL__:1" });
        assert!(app.call("job_start", start).unwrap().is_string());
        let open = json!({ "appId": "https://example.com" });
        let refused = app.call("update_open", open).unwrap_err();
        assert_eq!(refused["code"], "APP_NOT_FOUND");
    }

    #[test]
    fn only_known_settings_pages_can_be_opened() {
        let app = TestApp::new();
        assert_eq!(
            app.call("system_access", json!({})),
            Ok(json!({ "fullDiskAccess": "notNeeded" }))
        );
        let open = |page: &str| {
            app.call("system_open", json!({ "page": page }))
                .unwrap_err()
        };
        assert_eq!(open("fullDiskAccess")["code"], "OPEN_FAILED");
        assert!(open("https://example.com").get("code").is_none());
    }

    #[test]
    fn an_unknown_job_cannot_be_cancelled() {
        let error = TestApp::new()
            .call("job_cancel", json!({ "jobId": "made-up" }))
            .unwrap_err();
        assert_eq!(error["code"], "JOB_NOT_FOUND");
    }

    #[test]
    fn job_messages_have_the_agreed_form() {
        use phu_core::error::{EngineError, ErrorCode};
        use phu_core::jobs::{JobEvent, Outcome};
        let messages = [
            JobEvent::Progress { checked: 12 },
            JobEvent::Partial {
                rows: vec![json!({ "id": "example" })],
            },
            JobEvent::Done {
                outcome: Outcome::Finished,
            },
            JobEvent::Done {
                outcome: Outcome::Cancelled,
            },
            JobEvent::Failed {
                error: EngineError::new(ErrorCode::Internal, "for the log"),
            },
        ];
        assert_eq!(
            serde_json::to_value(messages).unwrap(),
            example("job-events")
        );
    }

    #[test]
    fn the_window_stays_on_the_pages_of_the_app() {
        for (address, allowed) in [
            ("tauri://localhost/", true),
            ("http://tauri.localhost/index.html", true),
            ("https://example.com/", false),
            ("https://tauri.localhost.example.com/", false),
            ("file:///etc/passwd", false),
        ] {
            assert_eq!(is_app_page(&address.parse().unwrap()), allowed, "{address}");
        }
    }

    #[test]
    fn a_plan_is_carried_out_and_comes_back_with_ids_only() {
        let app = TestApp::new();
        let id = fake::app("Example", Scope::AllUsers, None).id;
        let plan = app.call("plan_create", json!({ "appId": id })).unwrap();
        let execute = |items: Value| {
            let input = json!({
                "planId": plan["id"],
                "itemIds": items,
                "skipUninstaller": true,
                "events": "__CHANNEL__:1",
            });
            app.call("plan_execute", input)
        };
        assert!(execute(json!(["C:\\Windows"])).is_err());
        assert!(
            execute(json!([plan["items"][0]["id"]]))
                .unwrap()
                .is_string()
        );

        // The made-up user says no to administrator rights, so nothing was moved.
        let history = app.call("history_list", json!({})).unwrap();
        assert_eq!(history, json!({ "entries": [], "unreadable": 0 }));
        for command in ["history_restore", "quarantine_purge"] {
            let input = json!({ "entryId": "../settings", "itemIds": [] });
            let error = app.call(command, input).unwrap_err();
            // Or the removal above is still going on.
            assert!(["REMOVAL_NOT_FOUND", "BUSY"].contains(&error["code"].as_str().unwrap()));
        }
    }
}
