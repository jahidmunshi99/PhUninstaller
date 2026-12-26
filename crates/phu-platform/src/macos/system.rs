//! Asks macOS.

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::extensions::Browsers;
use phu_core::features::startup::{StartupFound, StartupPlace};
use phu_core::features::updates::{UpdatesFound, is_web_page};
use phu_core::matching::rules::PlaceKind;
use phu_core::measure::measure;
use phu_core::model::app::{App, Extras, RunState, Scope, Signature};
use phu_core::model::size::Size;
use phu_core::model::target::Target;
use phu_core::platform::{
    AppPlace, AppsFound, CleanupPlace, FoundEntry, FullDiskAccess, Platform, SettingsPage,
    Surroundings, Uninstaller,
};
use phu_core::safety::paths::Facts;

use super::{answers, bundle, launchd, places, updates};
use crate::process::{Output, run};
use crate::{browsers, cleanup, own_folders, running, tree, web};

/// Finds apps and panes of the settings on all drives that are connected.
const APPS_QUERY: &str = "kMDItemContentType == 'com.apple.application-bundle' || kMDItemContentType == 'com.apple.systempreference.prefpane'";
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
            bundle::apps_in(Path::new("/Applications"), Scope::AllUsers).map(|mut found| {
                // The apps of macOS itself are not in the list, but their files are not leftovers.
                let system = bundle::apps_in(Path::new("/System/Applications"), Scope::AllUsers);
                match system {
                    Ok(system) => found.hidden_apps.extend(system.hidden_apps),
                    Err(error) => tracing::warn!(%error, "The apps of macOS are unknown"),
                }
                found
            })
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

    fn publisher(&self, app: &App) -> Option<String> {
        app.publisher.clone().or_else(|| {
            let location = app.location.as_ref()?;
            answers::publisher(&named_signer(location.path.as_os_str()))
        })
    }

    fn programs(&self, app: &App) -> Vec<String> {
        let Some(location) = &app.location else {
            return Vec::new();
        };
        tree::look_in(&location.path.join("Contents/MacOS"), |_| None)
            .unwrap_or_default()
            .into_iter()
            .map(|entry| entry.name)
            .collect()
    }

    fn uninstaller(&self, _app: &App) -> Option<Uninstaller> {
        None
    }

    fn surroundings(&self) -> Result<Surroundings, EngineError> {
        let home = self.home.as_ref().and_then(|home| home.to_str());
        let home =
            home.ok_or_else(|| EngineError::new(ErrorCode::PlacesUnknown, "no home folder"))?;
        Ok(places::surroundings(home, own_folders()))
    }

    fn look_in(&self, target: &Target, kind: PlaceKind) -> io::Result<Vec<FoundEntry>> {
        let Target::File(folder) = target else {
            return Ok(Vec::new());
        };
        tree::look_in(folder, |file| {
            (kind == PlaceKind::Starters)
                .then(|| bundle::program_of_agent(file))
                .flatten()
        })
    }

    fn exists(&self, target: &Target) -> io::Result<bool> {
        match target {
            Target::File(path) => tree::exists(path),
            Target::RegistryKey(_) => Ok(false),
        }
    }

    fn real_place(&self, path: &Path) -> Option<String> {
        tree::real_place(path)
    }

    fn facts(&self, target: &Target) -> Facts {
        let Target::File(path) = target else {
            return Facts::default();
        };
        let facts = tree::facts(path);
        Facts {
            is_remote: path.parent().is_none_or(is_remote),
            ..facts
        }
    }

    fn needs_admin(&self, target: &Target) -> bool {
        let Target::File(path) = target else {
            return true;
        };
        let owner = |path: &Path| fs::symlink_metadata(path).ok().map(|it| it.uid());
        let me = self.home.as_deref().and_then(owner);
        me.is_none() || owner(path) != me
    }

    fn used_programs(&self) -> io::Result<Vec<String>> {
        running::programs()
    }

    fn apps_elsewhere(&self) -> io::Result<Vec<App>> {
        let answer = run("/usr/bin/mdfind", ["-0", APPS_QUERY], LIMIT)?;
        // Every Mac has apps, so an empty answer means that Spotlight is off or not ready.
        if !answer.status.success() || answer.stdout.is_empty() {
            return Err(io::Error::other("Spotlight does not know any app"));
        }
        Ok(answers::apps(&answer.stdout)
            .filter_map(|path| bundle::read(Path::new(path), Scope::AllUsers))
            .map(|(app, _)| app)
            .collect())
    }

    fn is_broken(&self, _app: &App) -> bool {
        // The list of macOS is the bundles themselves.
        false
    }

    fn is_program_missing(&self, program: &Path) -> bool {
        // A disk that is not connected has no folder in /Volumes.
        let is_connected = match program.strip_prefix("/Volumes") {
            Ok(rest) => rest
                .iter()
                .next()
                .is_some_and(|disk| Path::new("/Volumes").join(disk).is_dir()),
            Err(_) => program.is_absolute(),
        };
        is_connected && matches!(tree::exists(program), Ok(false))
    }

    fn cleanup_places(&self) -> Vec<CleanupPlace> {
        self.home
            .as_deref()
            .map(cleanup::of_mac)
            .unwrap_or_default()
    }

    fn extension_places(&self) -> Vec<CleanupPlace> {
        self.home
            .as_deref()
            .map(cleanup::extensions_of_mac)
            .unwrap_or_default()
    }

    fn browser_extensions(&self) -> Browsers {
        self.home
            .as_deref()
            .map(browsers::of_mac)
            .unwrap_or_default()
    }

    fn startup_items(&self) -> StartupFound {
        let of_user = switches(&user_domain());
        let of_system = switches("system");
        let mut found = StartupFound::default();
        if let Some(home) = &self.home {
            let folder = home.join("Library/LaunchAgents");
            let scope = Scope::CurrentUser;
            launchd::items_in(&folder, scope, false, of_user.as_ref(), &mut found);
        }
        for (folder, is_daemon, known) in [
            ("/Library/LaunchAgents", false, of_user.as_ref()),
            ("/Library/LaunchDaemons", true, of_system.as_ref()),
        ] {
            let folder = Path::new(folder);
            launchd::items_in(folder, Scope::AllUsers, is_daemon, known, &mut found);
        }
        found
    }

    fn age(&self, path: &Path) -> Option<Duration> {
        tree::age(path)
    }

    fn bin_size(&self) -> Size {
        // Only the Trash of this user on the start disk.
        let Some(home) = &self.home else {
            return Size::Unknown;
        };
        measure(&home.join(".Trash"), || false).unwrap_or(Size::Unknown)
    }

    fn look_for_updates(
        &self,
        apps: &[App],
        is_cancelled: &(dyn Fn() -> bool + Sync),
    ) -> UpdatesFound {
        let version = sysinfo::System::os_version().unwrap_or_default();
        let locale = run("/usr/bin/defaults", ["read", "-g", "AppleLocale"], LIMIT);
        let country = locale.ok().and_then(|it| updates::country(&it.stdout));
        let world = updates::World {
            fetch: &web::fetch,
            system: &version,
            // Most apps are sold there.
            country: country.as_deref().unwrap_or("us"),
            is_cancelled,
        };
        updates::look(apps, &world)
    }

    fn fetch(&self, address: &str) -> io::Result<String> {
        web::fetch(address)
    }

    fn open_page(&self, address: &str) -> Result<(), EngineError> {
        // Without this check `open` could also start a program.
        if !is_web_page(address) {
            return Err(EngineError::new(ErrorCode::OpenFailed, "not a web page"));
        }
        open(&[OsStr::new(address)])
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
            SettingsPage::Startup => {
                "x-apple.systempreferences:com.apple.LoginItems-Settings.extension"
            }
        };
        open(&[OsStr::new(address)])
    }
}

/// The part of `launchd` that belongs to the user who is signed in.
fn user_domain() -> String {
    format!("gui/{}", rustix::process::getuid().as_raw())
}

/// Asks `launchd` what was switched. `None` if it does not say.
fn switches(domain: &str) -> Option<launchd::Switches> {
    let answer = run("/bin/launchctl", ["print-disabled", domain], LIMIT)
        .inspect_err(|error| tracing::warn!(%error, "launchd did not answer"))
        .ok()?;
    let known = launchd::switches(&answer.stdout);
    if known.is_none() {
        tracing::warn!(domain, answer.stderr, "launchd did not list its switches");
    }
    known
}

/// Switches an agent for this user, or a daemon for the computer. A program that is running goes
/// on until its user signs out or the computer starts again.
///
/// # Errors
///
/// `Unsupported` for an item of another system, and the error of `launchctl`.
pub fn switch_startup(place: &StartupPlace, is_on: bool) -> io::Result<()> {
    let (domain, label) = match place {
        StartupPlace::Agent { label, .. } => (user_domain(), label),
        StartupPlace::Daemon { label, .. } => ("system".into(), label),
        _ => return Err(io::ErrorKind::Unsupported.into()),
    };
    let word = if is_on { "enable" } else { "disable" };
    let answer = run(
        "/bin/launchctl",
        [word, &format!("{domain}/{label}")],
        LIMIT,
    )?;
    if answer.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(answer.stderr))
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

/// Asks macOS if a folder is on another computer.
fn is_remote(folder: &Path) -> bool {
    /// The file system is on this computer.
    const MNT_LOCAL: u32 = 0x1000;
    rustix::fs::statfs(folder).map_or(true, |it| it.f_flags & MNT_LOCAL == 0)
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
