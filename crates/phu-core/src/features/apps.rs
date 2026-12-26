//! The list of installed apps. It only reads.
//!
//! The list comes in two steps, so that it shows at once: first the names, then icons and sizes.

use std::collections::HashMap;
use std::num::NonZero;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::Serialize;

use crate::error::{EngineError, ErrorCode};
use crate::jobs::JobContext;
use crate::measure::measure;
use crate::model::app::{App, AppId, AppSource, RunState, Scope, Signature, size_of};
use crate::model::size::Size;
use crate::platform::{AppPlace, Platform};

/// More threads do not help, because they all wait for the same disk.
const MAX_THREADS: usize = 4;

/// Half of the processor at most, so that the window and other programs stay quick.
fn threads() -> usize {
    let all = thread::available_parallelism().map_or(1, NonZero::get);
    (all / 2).clamp(1, MAX_THREADS)
}

/// What the scan sends to the interface.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AppRow {
    /// A new app.
    App(AppSummary),
    /// More about an app that was sent before. A field that is missing did not change.
    #[serde(rename_all = "camelCase")]
    Update {
        /// The app.
        id: AppId,
        /// Its size.
        #[serde(skip_serializing_if = "Option::is_none")]
        size: Option<Size>,
        /// Its icon, as a `data:` address.
        #[serde(skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
        /// Its publisher.
        #[serde(skip_serializing_if = "Option::is_none")]
        publisher: Option<String>,
        /// The day it was installed.
        #[serde(skip_serializing_if = "Option::is_none")]
        installed: Option<String>,
    },
    /// A place was read to the end.
    Place {
        /// Which one.
        place: AppPlace,
        /// How many entries belong to the system and are not shown.
        hidden: u64,
        /// How many entries could not be read.
        unreadable: u64,
    },
    /// A place could not be read. The list has a hole.
    PlaceFailed {
        /// Which one.
        place: AppPlace,
    },
}

/// The part of an app that a row shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSummary {
    id: AppId,
    name: String,
    publisher: Option<String>,
    version: Option<String>,
    installed: Option<String>,
    scope: Scope,
}

/// Everything that is shown for one selected app.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDetails {
    /// The app.
    pub id: AppId,
    /// Where the system keeps it.
    pub source: AppSource,
    /// The key, package name or bundle identifier.
    pub identifier: Option<String>,
    /// Its folder as text, only to be shown.
    pub location: Option<String>,
    /// False if the folder was worked out and not recorded by the system.
    pub is_location_recorded: bool,
    /// Who signed it.
    pub signature: Signature,
    /// If it is running.
    pub state: RunState,
}

/// All apps of this computer.
#[derive(Debug, Clone)]
pub struct Everything {
    /// The apps in the list.
    pub apps: Vec<App>,
    /// Apps of the system.
    pub hidden: Vec<App>,
    /// False if something could not be read, so that an app may be missing.
    pub is_complete: bool,
}

/// Finds the apps and remembers them, so that later questions need only an id.
pub struct Apps {
    platform: Arc<dyn Platform>,
    found: Mutex<HashMap<AppId, App>>,
}

impl Apps {
    /// Uses the given system.
    pub fn new(platform: Arc<dyn Platform>) -> Self {
        Self {
            platform,
            found: Mutex::default(),
        }
    }

    /// Reads all apps, then their icons and sizes, and sends everything to the job.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if not a single place could be read.
    pub fn scan(&self, job: &JobContext) -> Result<(), EngineError> {
        let apps = self.list(|row| {
            job.row(to_value(&row));
            // The next place can take seconds.
            if !matches!(row, AppRow::App(_)) {
                job.flush();
            }
        })?;
        self.look_closer(&apps, job);
        Ok(())
    }

    /// Reads all apps without icons and sizes.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if not a single place could be read.
    pub fn list(&self, send: impl Fn(AppRow)) -> Result<Vec<App>, EngineError> {
        let places = self.platform.app_places();
        let mut apps = Vec::new();
        let mut last_error = None;
        let mut failed = 0;
        for &place in places {
            match self.platform.apps_in(place) {
                Ok(found) => {
                    for app in &found.apps {
                        send(AppRow::App(summary(app)));
                    }
                    send(AppRow::Place {
                        place,
                        hidden: found.hidden,
                        unreadable: found.unreadable,
                    });
                    apps.extend(found.apps);
                }
                Err(error) => {
                    tracing::warn!(?place, %error, "A place could not be read");
                    send(AppRow::PlaceFailed { place });
                    last_error = Some(error);
                    failed += 1;
                }
            }
        }
        if failed == places.len() {
            return Err(last_error.unwrap_or_else(|| {
                EngineError::new(ErrorCode::AppsUnreadable, "this system has no app list")
            }));
        }
        // No names here: a log file may be sent to somebody.
        tracing::info!(
            apps = apps.len(),
            failed_places = failed,
            "The app list was read"
        );
        *self.lock() = apps
            .iter()
            .map(|app| (app.id.clone(), app.clone()))
            .collect();
        Ok(apps)
    }

    /// Reads all apps again for a plan, with the hidden ones of the system.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if not a single place could be read.
    pub fn everything(&self) -> Result<Everything, EngineError> {
        let mut all = Everything {
            apps: Vec::new(),
            hidden: Vec::new(),
            is_complete: true,
        };
        let mut last_error = None;
        for &place in self.platform.app_places() {
            match self.platform.apps_in(place) {
                Ok(found) => {
                    all.apps.extend(found.apps);
                    all.hidden.extend(found.hidden_apps);
                    all.is_complete &= found.unreadable == 0;
                }
                Err(error) => {
                    all.is_complete = false;
                    last_error = Some(error);
                }
            }
        }
        match last_error {
            Some(error) if all.apps.is_empty() => Err(error),
            _ => Ok(all),
        }
    }

    /// The size of an app. `None` if `is_cancelled` said so.
    pub fn size(&self, app: &App, is_cancelled: impl Fn() -> bool) -> Option<Size> {
        let measured = match &app.location {
            Some(location) if !self.platform.is_shared_folder(&location.path) => {
                measure(&location.path, is_cancelled)?
            }
            _ => Size::Unknown,
        };
        Some(size_of(app, measured))
    }

    /// The app with the publisher and the day that take a moment to find out.
    pub fn complete(&self, app: &App) -> App {
        let extras = self.platform.extras(app);
        App {
            publisher: extras.publisher.or_else(|| app.publisher.clone()),
            installed: extras.installed.or_else(|| app.installed.clone()),
            ..app.clone()
        }
    }

    /// Everything about one app.
    ///
    /// # Errors
    ///
    /// `AppNotFound` if the last list has no such app.
    pub fn details(&self, id: &AppId) -> Result<AppDetails, EngineError> {
        let app = self.find(id)?;
        Ok(AppDetails {
            signature: self.platform.signature(&app),
            state: self.platform.run_state(&app),
            is_location_recorded: app.location.as_ref().is_some_and(|it| it.is_recorded),
            location: app.location.map(|it| it.path.display().to_string()),
            id: app.id,
            source: app.source,
            identifier: app.identifier,
        })
    }

    /// Shows the folder of an app in the file manager.
    ///
    /// # Errors
    ///
    /// `AppNotFound` if the last list has no such app, `OpenFailed` if its folder is unknown or gone.
    pub fn show_folder(&self, id: &AppId) -> Result<(), EngineError> {
        let folder: PathBuf = match self.find(id)?.location {
            Some(location) if location.path.exists() => location.path,
            _ => return Err(EngineError::new(ErrorCode::OpenFailed, "no such folder")),
        };
        self.platform.show_in_file_manager(&folder)
    }

    fn find(&self, id: &AppId) -> Result<App, EngineError> {
        self.lock()
            .get(id)
            .cloned()
            .ok_or_else(|| EngineError::new(ErrorCode::AppNotFound, id.as_str()))
    }

    /// Reads icons first, because they are quick, then sizes.
    fn look_closer(&self, apps: &[App], job: &JobContext) {
        let icons = AtomicUsize::new(0);
        self.for_each(apps, job, |app| {
            let extras = self.platform.extras(app);
            if extras.icon.is_some() {
                icons.fetch_add(1, Ordering::Relaxed);
            }
            Some(AppRow::Update {
                id: app.id.clone(),
                size: None,
                icon: extras
                    .icon
                    .map(|png| format!("data:image/png;base64,{}", BASE64.encode(png))),
                publisher: extras.publisher,
                installed: extras.installed,
            })
        });
        tracing::info!(icons = icons.into_inner(), "The icons were read");
        let mut checked = 0;
        self.for_each_with(
            apps,
            job,
            true,
            |app| {
                Some(AppRow::Update {
                    id: app.id.clone(),
                    size: Some(self.size(app, || job.is_cancelled())?),
                    icon: None,
                    publisher: None,
                    installed: None,
                })
            },
            || {
                checked += 1;
                job.progress(checked);
            },
        );
    }

    fn for_each(
        &self,
        apps: &[App],
        job: &JobContext,
        work: impl Fn(&App) -> Option<AppRow> + Sync,
    ) {
        self.for_each_with(apps, job, false, work, || {});
    }

    /// Does the work for every app on a few threads. Rows are sent from this one.
    /// `is_quiet` lets everything else on the computer go first.
    fn for_each_with(
        &self,
        apps: &[App],
        job: &JobContext,
        is_quiet: bool,
        work: impl Fn(&App) -> Option<AppRow> + Sync,
        mut after_each: impl FnMut(),
    ) {
        let next = AtomicUsize::new(0);
        let (sender, receiver) = mpsc::channel();
        thread::scope(|scope| {
            for _ in 0..threads() {
                let (sender, next, work) = (sender.clone(), &next, &work);
                scope.spawn(move || {
                    if is_quiet {
                        self.platform.work_in_background();
                    }
                    while !job.is_cancelled()
                        && let Some(app) = apps.get(next.fetch_add(1, Ordering::Relaxed))
                        && let Some(row) = work(app)
                    {
                        // Fails only if the receiver is gone, and then nobody needs the row.
                        let _ = sender.send(row);
                    }
                });
            }
            drop(sender);
            for row in receiver {
                job.row(to_value(&row));
                after_each();
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<AppId, App>> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn summary(app: &App) -> AppSummary {
    AppSummary {
        id: app.id.clone(),
        name: app.name.clone(),
        publisher: app.publisher.clone(),
        version: app.version.clone(),
        installed: app.installed.clone(),
        scope: app.scope,
    }
}

fn to_value(row: &AppRow) -> serde_json::Value {
    // Rows hold only text and numbers, so this cannot fail.
    serde_json::to_value(row).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_have_the_agreed_form() {
        // The tests of the interface read the same file.
        let id = AppId::new(AppSource::WindowsStore, Scope::AllUsers, "Example");
        let rows = [
            AppRow::App(AppSummary {
                id: id.clone(),
                name: "Example".into(),
                publisher: Some("Example Ltd".into()),
                version: Some("1.0".into()),
                installed: Some("2026-12-24".into()),
                scope: Scope::AllUsers,
            }),
            AppRow::Update {
                id: id.clone(),
                size: Some(Size::Known { bytes: 100 }),
                icon: None,
                publisher: None,
                installed: None,
            },
            AppRow::Place {
                place: AppPlace::StorePackages,
                hidden: 3,
                unreadable: 1,
            },
            AppRow::PlaceFailed {
                place: AppPlace::RegistryAllUsers,
            },
        ];
        let mut agreed: serde_json::Value =
            serde_json::from_str(include_str!("../../../../tests/ipc/app-rows.json")).unwrap();
        for row in [0, 1] {
            agreed[row]["id"] = id.as_str().into();
        }
        assert_eq!(serde_json::to_value(rows).unwrap(), agreed);
    }
}
