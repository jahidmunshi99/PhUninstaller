//! Newer versions of installed apps, and of PhUninstaller itself. It installs nothing.
//! The download of a new PhUninstaller is in the desktop app, see `own_update.rs` there.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use super::apps::Apps;
use super::versions::compare;
use crate::error::{EngineError, ErrorCode};
use crate::jobs::JobContext;
use crate::model::app::AppId;
use crate::platform::Platform;

/// What GitHub says about the newest release that is no draft and no preview.
/// <https://docs.github.com/en/rest/releases/releases#get-the-latest-release>
const OWN_RELEASE: &str =
    "https://api.github.com/repos/jahidmunshi99/PhUninstaller/releases/latest";
const OWN_PAGE: &str = "https://github.com/jahidmunshi99/PhUninstaller/releases/latest";

/// Who was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateSource {
    /// The address that the app itself asks.
    OwnFeed,
    /// The Mac App Store.
    AppStore,
    /// The list of Homebrew.
    Homebrew,
    /// WinGet, a part of Windows.
    WinGet,
}

/// What a source says about one app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The app.
    pub app: AppId,
    /// The newest version.
    pub newest: String,
    /// If that is newer than the installed one.
    pub is_newer: bool,
    /// Who said so.
    pub source: UpdateSource,
    /// The page of the publisher.
    pub page: Option<String>,
}

/// Everything that was found out. An app that is missing here was not checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdatesFound {
    /// The apps that a source knows.
    pub checked: Vec<Checked>,
    /// The sources that did not answer.
    pub failed: Vec<UpdateSource>,
}

/// An app that has the newest version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentApp {
    /// Its name.
    pub name: String,
    /// The version on this computer.
    pub version: Option<String>,
}

/// What the scan sends to the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum UpdateRow {
    /// An app with a newer version.
    #[serde(rename_all = "camelCase")]
    Update {
        /// The app.
        id: AppId,
        /// Its name.
        name: String,
        /// The version on this computer.
        installed: Option<String>,
        /// The newest version.
        newest: String,
        /// Who said so.
        source: UpdateSource,
        /// If its page can be opened.
        has_page: bool,
    },
    /// The last row.
    #[serde(rename_all = "camelCase")]
    Summary {
        /// The apps that have the newest version.
        current: Vec<CurrentApp>,
        /// The names of the apps that no source knows.
        not_checked: Vec<String>,
        /// The sources that did not answer.
        failed: Vec<UpdateSource>,
    },
}

/// What is known about PhUninstaller itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnUpdate {
    /// The newest version. `None` if nothing was released yet.
    pub newest: Option<String>,
    /// If that is newer than this one.
    pub is_newer: bool,
}

/// Looks for newer versions and remembers the pages, so that the interface needs only an id.
pub struct Updates {
    platform: Arc<dyn Platform>,
    apps: Arc<Apps>,
    pages: Mutex<HashMap<AppId, String>>,
}

impl Updates {
    /// Uses the given system and its apps.
    pub fn new(platform: Arc<dyn Platform>, apps: Arc<Apps>) -> Self {
        Self {
            platform,
            apps,
            pages: Mutex::default(),
        }
    }

    /// Asks the sources about all apps.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if not a single place could be read.
    pub fn scan(&self, job: &JobContext) -> Result<(), EngineError> {
        let apps = self.apps.everything()?.apps;
        let found = self
            .platform
            .look_for_updates(&apps, &|| job.is_cancelled());
        if job.is_cancelled() {
            return Ok(());
        }
        let mut checked: HashMap<AppId, Checked> = found
            .checked
            .into_iter()
            .map(|it| (it.app.clone(), it))
            .collect();
        let mut pages = HashMap::new();
        let mut rows = Vec::new();
        let (mut current, mut not_checked) = (Vec::new(), Vec::new());
        for app in apps {
            match checked.remove(&app.id) {
                None => not_checked.push(app.name),
                Some(it) if !it.is_newer => current.push(CurrentApp {
                    name: app.name,
                    version: app.version,
                }),
                Some(it) => {
                    let page = it.page.filter(|page| is_web_page(page));
                    rows.push(UpdateRow::Update {
                        id: app.id.clone(),
                        name: app.name,
                        installed: app.version,
                        newest: it.newest,
                        source: it.source,
                        has_page: page.is_some(),
                    });
                    pages.extend(page.map(|page| (app.id, page)));
                }
            }
        }
        // No names here: a log file may be sent to somebody.
        tracing::info!(
            newer = rows.len(),
            current = current.len(),
            not_checked = not_checked.len(),
            failed = ?found.failed,
            "The updates were looked for"
        );
        rows.push(UpdateRow::Summary {
            current,
            not_checked,
            failed: found.failed,
        });
        *self.pages.lock().unwrap_or_else(PoisonError::into_inner) = pages;
        job.partial(
            rows.iter()
                // Rows hold only text and numbers, so this cannot fail.
                .map(|row| serde_json::to_value(row).unwrap_or_default())
                .collect(),
        );
        Ok(())
    }

    /// Opens the publisher's page in the browser.
    ///
    /// # Errors
    ///
    /// `AppNotFound` if the last check has no page for this app, `OpenFailed` if it did not open.
    pub fn open(&self, id: &AppId) -> Result<(), EngineError> {
        let pages = self.pages.lock().unwrap_or_else(PoisonError::into_inner);
        let page = pages
            .get(id)
            .cloned()
            .ok_or_else(|| EngineError::new(ErrorCode::AppNotFound, id.as_str()))?;
        drop(pages);
        self.platform.open_page(&page)
    }

    /// Asks GitHub for the newest version of PhUninstaller. Nothing is installed.
    ///
    /// # Errors
    ///
    /// `UpdateCheckFailed` if GitHub did not answer as expected.
    pub fn own(&self, version: &str) -> Result<OwnUpdate, EngineError> {
        #[derive(Deserialize)]
        struct Release {
            tag_name: String,
        }
        let failed =
            |error: String| EngineError::new(ErrorCode::UpdateCheckFailed, error.to_string());
        let answer = match self.platform.fetch(OWN_RELEASE) {
            Ok(answer) => answer,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(OwnUpdate {
                    newest: None,
                    is_newer: false,
                });
            }
            Err(error) => return Err(failed(error.to_string())),
        };
        let release: Release =
            serde_json::from_str(&answer).map_err(|error| failed(error.to_string()))?;
        let newest = release.tag_name.trim_start_matches('v').to_owned();
        Ok(OwnUpdate {
            is_newer: compare(&newest, version) == Ordering::Greater,
            newest: Some(newest),
        })
    }

    /// Opens the page with the releases of PhUninstaller.
    ///
    /// # Errors
    ///
    /// `OpenFailed` if it did not open.
    pub fn open_own(&self) -> Result<(), EngineError> {
        self.platform.open_page(OWN_PAGE)
    }
}

/// Tells if an address from outside may be given to the browser: a normal, encrypted page.
pub fn is_web_page(address: &str) -> bool {
    address.strip_prefix("https://").is_some_and(|rest| {
        rest.starts_with(|it: char| it.is_ascii_alphanumeric())
            && rest.len() < 2000
            && rest
                .bytes()
                .all(|it| it.is_ascii_graphic() && !br#""<>\^`{|}"#.contains(&it))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::app::{AppSource, Scope};

    #[test]
    fn only_normal_pages_are_opened() {
        assert!(is_web_page("https://example.com/a?b=c&d=%20#e"));
        for other in [
            "http://example.com",
            "HTTPS://example.com",
            "https://",
            "https:///etc",
            "https://-x",
            "https://example.com/a b",
            "https://example.com/\"",
            "https://example.com/\n",
            "file:///C:/Windows",
            "ms-settings:about",
            "C:\\Windows\\System32\\cmd.exe",
            "",
        ] {
            assert!(!is_web_page(other), "{other}");
        }
    }

    #[test]
    fn rows_have_the_agreed_form() {
        // The tests of the interface read the same file.
        let id = AppId::new(AppSource::WindowsRegistry, Scope::AllUsers, "Example");
        let rows = [
            UpdateRow::Update {
                id: id.clone(),
                name: "Harbor Notes".into(),
                installed: Some("4.1".into()),
                newest: "4.2".into(),
                source: UpdateSource::WinGet,
                has_page: true,
            },
            UpdateRow::Summary {
                current: vec![CurrentApp {
                    name: "Fern Weather".into(),
                    version: Some("2.0".into()),
                }],
                not_checked: vec!["Tidal Chat".into()],
                failed: vec![UpdateSource::Homebrew],
            },
        ];
        let mut agreed: serde_json::Value =
            serde_json::from_str(include_str!("../../../../tests/ipc/update-rows.json")).unwrap();
        agreed[0]["id"] = id.as_str().into();
        assert_eq!(serde_json::to_value(rows).unwrap(), agreed);
    }
}
