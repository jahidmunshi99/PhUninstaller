//! Finds app bundles and reads what they say about themselves.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use phu_core::model::app::{App, AppId, AppSource, Location, Scope};
use phu_core::platform::AppsFound;
use plist::Value;

/// Apps can be in folders such as "Utilities", and in a folder in there.
const MAX_DEPTH: usize = 2;

/// Reads all apps in a folder. A folder that does not exist has none.
///
/// # Errors
///
/// If the folder exists and cannot be read.
pub fn apps_in(folder: &Path, scope: Scope) -> io::Result<AppsFound> {
    let mut found = AppsFound::default();
    match look(folder, scope, MAX_DEPTH, &mut found) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(found),
        Err(error) => Err(error),
        Ok(()) => Ok(found),
    }
}

fn look(folder: &Path, scope: Scope, depth: usize, found: &mut AppsFound) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        // A link points to an app that is counted where it really is, or belongs to the system.
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|end| end.eq_ignore_ascii_case("app"))
        {
            match read(&path, scope) {
                Some((app, false)) => found.apps.push(app),
                hidden => {
                    found.hidden += 1;
                    found.hidden_apps.extend(hidden.map(|(app, _)| app));
                }
            }
        } else if depth > 0
            && !entry.file_name().as_encoded_bytes().starts_with(b".")
            && look(&path, scope, depth - 1, found).is_err()
        {
            found.unreadable += 1;
        }
    }
    Ok(())
}

/// Reads one bundle, and if it is hidden because it belongs to macOS. An app whose description cannot be
/// read is still listed, with its name.
pub fn read(path: &Path, scope: Scope) -> Option<(App, bool)> {
    // An iPad app is packed in another bundle, and this link leads to it.
    let inner = path.join("WrappedBundle");
    let contents = if inner.exists() {
        inner
    } else {
        path.join("Contents")
    };
    let info = Value::from_file(contents.join("Info.plist")).ok();
    let text = |key: &str| {
        let text = info
            .as_ref()?
            .as_dictionary()?
            .get(key)?
            .as_string()?
            .trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    let is_from_store = path.join("Contents/_MASReceipt/receipt").exists()
        || path.join("Wrapper/iTunesMetadata.plist").exists();
    let identifier = text("CFBundleIdentifier");
    // Apple's apps from the App Store, such as Pages, are normal apps that can be removed.
    let is_apple = identifier
        .as_deref()
        .is_some_and(|id| id.starts_with("com.apple."));
    let source = if is_from_store {
        AppSource::MacAppStore
    } else {
        AppSource::MacBundle
    };
    let app = App {
        id: AppId::new(source, scope, &path.to_string_lossy()),
        // The Finder shows the name of the file too.
        name: path.file_stem()?.to_string_lossy().into_owned(),
        source,
        scope,
        version: text("CFBundleShortVersionString").or_else(|| text("CFBundleVersion")),
        publisher: None,
        installed: None,
        location: Some(Location {
            path: path.into(),
            is_recorded: true,
        }),
        identifier,
        used_folder: None,
        recorded_size: None,
        icon: text("CFBundleIconFile")
            .and_then(|name| icon_file(&contents.join("Resources"), &name))
            .map(|file| file.to_string_lossy().into_owned()),
        uninstall: None,
    };
    Some((app, is_apple && !is_from_store))
}

/// The program that a launch agent starts.
/// <https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingLaunchdJobs.html>
pub fn program_of_agent(file: &Path) -> Option<PathBuf> {
    file.extension().filter(|end| *end == "plist")?;
    let agent = Value::from_file(file).ok()?;
    let agent = agent.as_dictionary()?;
    let program = agent.get("Program").or_else(|| {
        let arguments = agent.get("ProgramArguments")?.as_array()?;
        arguments.first()
    });
    Some(PathBuf::from(program?.as_string()?))
}

/// The icon file. Its name comes from the app, so it must not lead out of the folder.
fn icon_file(folder: &Path, name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        return None;
    }
    [folder.join(name), folder.join(format!("{name}.icns"))]
        .into_iter()
        .find(|file| file.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(folder: &Path, name: &str, id: &str) -> PathBuf {
        let contents = folder.join(name).join("Contents");
        fs::create_dir_all(contents.join("Resources")).unwrap();
        fs::write(contents.join("Resources/icon.icns"), "").unwrap();
        fs::write(
            contents.join("Info.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
                <plist version="1.0"><dict>
                <key>CFBundleIdentifier</key><string>{id}</string>
                <key>CFBundleShortVersionString</key><string>2.1</string>
                <key>CFBundleIconFile</key><string>icon</string>
                </dict></plist>"#
            ),
        )
        .unwrap();
        folder.join(name)
    }

    fn names(found: &AppsFound) -> Vec<&str> {
        let mut names: Vec<_> = found.apps.iter().map(|app| app.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn apps_in_subfolders_are_found_and_apps_inside_apps_are_not() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let first = bundle(root, "First.app", "com.example.first");
        bundle(&first.join("Contents"), "Helper.app", "com.example.helper");
        bundle(&root.join("Office"), "Second.app", "com.example.second");
        bundle(&root.join("Office/Tools"), "Third.app", "com.example.third");
        bundle(&root.join("a/b/c"), "Too deep.app", "com.example.deep");
        let found = apps_in(root, Scope::AllUsers).unwrap();
        assert_eq!(names(&found), ["First", "Second", "Third"]);
        let first = found.apps.iter().find(|app| app.name == "First").unwrap();
        assert_eq!(first.version.as_deref(), Some("2.1"));
        assert_eq!(first.identifier.as_deref(), Some("com.example.first"));
        assert!(first.icon.as_deref().unwrap().ends_with("icon.icns"));
    }

    #[test]
    fn apps_of_the_system_are_hidden_but_not_apples_store_apps() {
        let folder = tempfile::tempdir().unwrap();
        bundle(folder.path(), "Safari.app", "com.apple.Safari");
        let pages = bundle(folder.path(), "Pages.app", "com.apple.iWork.Pages");
        fs::create_dir_all(pages.join("Contents/_MASReceipt")).unwrap();
        fs::write(pages.join("Contents/_MASReceipt/receipt"), "").unwrap();
        let found = apps_in(folder.path(), Scope::AllUsers).unwrap();
        assert_eq!(names(&found), ["Pages"]);
        assert_eq!(found.hidden, 1);
        assert_eq!(found.apps[0].source, AppSource::MacAppStore);
    }

    #[test]
    fn a_damaged_app_is_listed_with_its_name() {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir_all(folder.path().join("Broken.app/Contents")).unwrap();
        fs::write(folder.path().join("Broken.app/Contents/Info.plist"), "?").unwrap();
        let found = apps_in(folder.path(), Scope::CurrentUser).unwrap();
        assert_eq!(names(&found), ["Broken"]);
        assert_eq!(found.apps[0].version, None);
    }

    #[test]
    fn a_missing_folder_is_empty_and_an_unreadable_one_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        let gone = apps_in(&folder.path().join("gone"), Scope::CurrentUser);
        assert_eq!(gone.unwrap(), AppsFound::default());
        let file = folder.path().join("file");
        fs::write(&file, "").unwrap();
        assert!(apps_in(&file, Scope::CurrentUser).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn links_to_apps_are_not_listed() {
        let folder = tempfile::tempdir().unwrap();
        let real = tempfile::tempdir().unwrap();
        let app = bundle(real.path(), "Real.app", "com.example.real");
        std::os::unix::fs::symlink(app, folder.path().join("Link.app")).unwrap();
        assert!(
            apps_in(folder.path(), Scope::AllUsers)
                .unwrap()
                .apps
                .is_empty()
        );
    }

    #[test]
    fn a_launch_agent_names_its_program_in_one_of_two_ways() {
        let folder = tempfile::tempdir().unwrap();
        let program = |text: &str| {
            let file = folder.path().join("a.plist");
            fs::write(&file, format!("<plist><dict>{text}</dict></plist>")).unwrap();
            program_of_agent(&file)
        };
        let expected = Some(PathBuf::from("/a b/run"));
        assert_eq!(
            program("<key>Program</key><string>/a b/run</string>"),
            expected
        );
        assert_eq!(
            program(
                "<key>ProgramArguments</key><array><string>/a b/run</string><string>x</string></array>"
            ),
            expected
        );
        assert_eq!(program("<key>Label</key><string>x</string>"), None);
    }

    #[test]
    fn an_icon_name_cannot_lead_out_of_the_app() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("secret.icns"), "").unwrap();
        let resources = folder.path().join("Resources");
        fs::create_dir(&resources).unwrap();
        assert_eq!(icon_file(&resources, "../secret"), None);
    }
}
