//! Asks macOS.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::model::app::{App, Extras, RunState, Scope, Signature};
use phu_core::platform::{AppPlace, AppsFound, FullDiskAccess, Platform, SettingsPage};

use super::{answers, bundle};
use crate::process::{Output, run};
use crate::running;

const LIMIT: Duration = Duration::from_secs(10);
/// Twice the size in the list, for sharp screens.
const ICON_SIZE: &str = "64";

/// macOS 15 and later.
pub struct Macos {
    home: Option<PathBuf>,
}

impl Macos {
    /// Asks macOS for the home folder.
    pub fn new() -> Self {
        Self {
            home: dirs::home_dir(),
        }
    }
}

impl Platform for Macos {
    fn app_places(&self) -> &'static [AppPlace] {
        &[AppPlace::Applications, AppPlace::UserApplications]
    }

    fn apps_in(&self, place: AppPlace) -> Result<AppsFound, EngineError> {
        let unreadable = |detail: String| EngineError::new(ErrorCode::AppsUnreadable, detail);
        let found = if place == AppPlace::UserApplications {
            let home = self
                .home
                .as_ref()
                .ok_or_else(|| unreadable("no home folder".into()))?;
            bundle::apps_in(&home.join("Applications"), Scope::CurrentUser)
        } else {
            bundle::apps_in(Path::new("/Applications"), Scope::AllUsers)
        };
        found.map_err(|error| unreadable(error.to_string()))
    }

    fn extras(&self, app: &App) -> Extras {
        let Some(location) = &app.location else {
            return Extras::default();
        };
        let path = location.path.as_os_str();
        let added = ask(
            "/usr/bin/mdls",
            &["-raw", "-name", "kMDItemDateAdded"].map(OsStr::new),
            path,
        );
        Extras {
            icon: app.icon.as_deref().and_then(icon),
            publisher: answers::publisher(&named_signer(path)),
            installed: added.and_then(|answer| answers::day_added(&answer.stdout)),
        }
    }

    fn is_shared_folder(&self, folder: &Path) -> bool {
        // A bundle always belongs to one app, and macOS apps have no other folder here.
        !folder
            .extension()
            .is_some_and(|end| end.eq_ignore_ascii_case("app"))
    }

    fn run_state(&self, app: &App) -> RunState {
        app.location
            .as_ref()
            .map_or(RunState::Unknown, |it| running::state(&it.path))
    }

    fn signature(&self, app: &App) -> Signature {
        let Some(location) = &app.location else {
            return Signature::Unknown;
        };
        let path = location.path.as_os_str();
        let signature = named_signer(path);
        if !matches!(signature, Signature::Signed { .. }) {
            return signature;
        }
        // Checks the program but not every file next to it, which takes minutes for a large app.
        let check = &["--verify", "--ignore-resources"].map(OsStr::new);
        match ask("/usr/bin/codesign", check, path) {
            Some(answer) if answer.status.success() => signature,
            Some(_) => Signature::Invalid,
            None => Signature::Unknown,
        }
    }

    fn show_in_file_manager(&self, path: &Path) -> Result<(), EngineError> {
        // -R shows the item and does not open it.
        open(&[OsStr::new("-R"), path.as_os_str()])
    }

    fn full_disk_access(&self) -> FullDiskAccess {
        // The usual test: only programs with the permission can open this file. It is not read,
        // and macOS shows no question.
        let Some(home) = &self.home else {
            return FullDiskAccess::Unknown;
        };
        match File::open(home.join("Library/Application Support/com.apple.TCC/TCC.db")) {
            Ok(_) => FullDiskAccess::Granted,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                FullDiskAccess::Missing
            }
            Err(_) => FullDiskAccess::Unknown,
        }
    }

    fn open_settings(&self, page: SettingsPage) -> Result<(), EngineError> {
        let address = match page {
            SettingsPage::FullDiskAccess => {
                "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_AllFiles"
            }
        };
        open(&[OsStr::new(address)])
    }
}

/// Runs a program with a path as its last argument. The path is whole, so it never starts with "-".
fn ask(program: &str, args: &[&OsStr], path: &OsStr) -> Option<Output> {
    run(program, args.iter().copied().chain([path]), LIMIT)
        .inspect_err(|error| tracing::warn!(program, %error, "No answer"))
        .ok()
}

fn named_signer(path: &OsStr) -> Signature {
    ask("/usr/bin/codesign", &[OsStr::new("-dvv")], path)
        .map_or(Signature::Unknown, |answer| answers::signer(&answer.stderr))
}

/// Lets macOS turn an icon file into a PNG picture, in a folder that is removed again.
fn icon(file: &str) -> Option<Vec<u8>> {
    let folder = tempfile::tempdir().ok()?;
    let picture = folder.path().join("icon.png");
    let args = ["-s", "format", "png", "-Z", ICON_SIZE, file, "--out"].map(OsStr::new);
    let answer = ask("/usr/bin/sips", &args, picture.as_os_str())?;
    answer.status.success().then_some(())?;
    std::fs::read(picture).ok()
}

fn open(args: &[&OsStr]) -> Result<(), EngineError> {
    let failed = |detail: String| EngineError::new(ErrorCode::OpenFailed, detail);
    let answer = run("/usr/bin/open", args, LIMIT).map_err(|error| failed(error.to_string()))?;
    if answer.status.success() {
        Ok(())
    } else {
        Err(failed(answer.stderr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_of_macos_answers_every_question() {
        // Only reads. Calculator is part of every macOS.
        let mut found =
            bundle::apps_in(Path::new("/System/Applications"), Scope::AllUsers).unwrap();
        assert!(found.hidden > 0);
        found.apps.clear();
        let path = Path::new("/System/Applications/Calculator.app");
        assert_eq!(
            named_signer(path.as_os_str()),
            Signature::Signed { by: "Apple".into() }
        );
        let icon = icon("/System/Applications/Calculator.app/Contents/Resources/AppIcon.icns");
        assert!(icon.unwrap().starts_with(b"\x89PNG"));
    }
}
