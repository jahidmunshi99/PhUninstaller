//! The desktop app around the engine: the window, the commands and the log. It holds no rules about
//! what may be removed. See `docs/04-ARCHITECTURE.md`.

pub mod commands;
pub mod logging;

use std::error::Error;

use phu_core::jobs::Jobs;
use phu_core::settings::SettingsStore;
use phu_platform::AppFolders;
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

    let store = SettingsStore::new(folders.data);
    let theme = match store.load() {
        Ok(settings) => commands::settings::window_theme(settings.theme),
        // The interface asks again and shows the problem.
        Err(error) => {
            tracing::error!(%error, "The settings cannot be read");
            None
        }
    };

    with_commands(tauri::Builder::default(), store)
        .setup(move |app| {
            open_window(app.handle(), theme)?;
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

/// Adds the state and every command. The tests use the same list as the app.
fn with_commands<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    store: SettingsStore,
) -> tauri::Builder<R> {
    builder
        .manage(store)
        .manage(Jobs::default())
        .invoke_handler(tauri::generate_handler![
            commands::info::app_info,
            commands::jobs::job_cancel,
            commands::jobs::job_start,
            commands::settings::settings_get,
            commands::settings::settings_set,
        ])
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;

    use super::*;

    /// The app without a real window, with its data in a temporary folder.
    struct TestApp {
        window: tauri::WebviewWindow<MockRuntime>,
        _app: tauri::App<MockRuntime>,
        _folder: tempfile::TempDir,
    }

    impl TestApp {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let app = with_commands(mock_builder(), SettingsStore::new(folder.path()))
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
            Ok(json!({ "theme": "system" }))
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
            json!({ "theme": "dark", "path": "C:\\" }),
            json!({}),
        ] {
            assert!(
                app.call("settings_set", json!({ "settings": wrong }))
                    .is_err()
            );
        }
        assert_eq!(
            app.call("settings_get", json!({})),
            Ok(json!({ "theme": "system" }))
        );
    }

    #[test]
    fn a_feature_that_is_not_built_is_refused() {
        let error = TestApp::new()
            .call(
                "job_start",
                json!({ "feature": "apps", "events": "__CHANNEL__:1" }),
            )
            .unwrap_err();
        assert_eq!(error, example("error"));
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
}
