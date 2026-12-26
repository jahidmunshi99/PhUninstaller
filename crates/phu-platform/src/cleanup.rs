//! The places with files that are made again when they are needed. See `docs/06-MATCHING-ENGINE.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phu_core::features::found::Category;
use phu_core::platform::{CleanupPlace, Reach};
use phu_core::safety::paths::Exception;

use crate::windows::places::Folders;

/// Temporary files that nobody changed for this long.
const OLD: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// Caches in the profile of a browser, or of an app that is built like one.
const BROWSER_CACHES: &[&str] = &["Cache", "Code Cache", "GPUCache"];
/// The file by which such an app is known.
const BROWSER_SIGN: &str = "Local State";
/// `Publisher\App\User Data` is the deepest place of one.
const BROWSER_DEPTH: usize = 3;
/// Folders of macOS and of this app in the caches, and those that are listed with the developer files.
const NOT_CACHES: &[&str] = &[
    "com.apple.*",
    "Animoji",
    "Apple",
    "AppleMediaServices",
    "askpermissiond",
    "CloudKit",
    "FamilyCircle",
    "familycircled",
    "GameKit",
    "GeoServices",
    "io.github.jahidmunshi99.phuninstaller",
    "Metadata",
    "PassKit",
    "pip",
    "SiriTTS",
    "softwareupdate",
];

/// A folder of a developer tool: where it is below its parent, and what it is called.
type Tool = (&'static [&'static str], &'static str);

/// Tools with the same folders below the home folder on every system.
const TOOLS: &[Tool] = &[
    (&[".npm", "_cacache"], "npm"),
    (&[".cargo", "registry", "cache"], "Cargo, downloads"),
    (&[".cargo", "registry", "src"], "Cargo, unpacked"),
    (&[".gradle", "caches"], "Gradle"),
];

/// The endings of installers. A new one needs the owner's approval, see the safety model.
const INSTALLERS: &[&str] = &[
    "exe", "msi", "msix", "dmg", "pkg", "iso", "deb", "rpm", "appimage",
];

/// A place for plug-ins: what is in it, where it is below `Library`, and the endings.
type PlugIn = (Category, &'static str, &'static [&'static str]);

/// The places where apps add something to macOS, below `/Library` and the one of the user.
/// <https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html>
pub const PLUG_INS: &[PlugIn] = &[
    (Category::ScreenSavers, "Screen Savers", &["saver", "qtz"]),
    (Category::SettingsPanes, "PreferencePanes", &["prefpane"]),
    (
        Category::PlugIns,
        "Audio/Plug-Ins/Components",
        &["component"],
    ),
    (
        Category::PlugIns,
        "Audio/Plug-Ins/HAL",
        &["driver", "plugin"],
    ),
    (Category::PlugIns, "Audio/Plug-Ins/VST", &["vst"]),
    (Category::PlugIns, "Audio/Plug-Ins/VST3", &["vst3"]),
    (Category::PlugIns, "ColorPickers", &["colorpicker"]),
    (Category::PlugIns, "Input Methods", &["app"]),
    (
        Category::PlugIns,
        "Internet Plug-Ins",
        &["plugin", "webplugin"],
    ),
    (Category::PlugIns, "QuickLook", &["qlgenerator"]),
    (Category::PlugIns, "Services", &["service", "workflow"]),
    (Category::PlugIns, "Spotlight", &["mdimporter"]),
];

/// The installers in the folder for downloads.
pub fn installers(downloads: &Path) -> CleanupPlace {
    CleanupPlace {
        category: Category::Installers,
        folder: downloads.into(),
        reach: Reach::Named {
            endings: INSTALLERS,
            only_files: true,
        },
        name: None,
        except: &[],
    }
}

/// Lets the safety rules allow them.
pub fn installers_in(downloads: &str) -> Exception {
    Exception {
        folder: downloads.into(),
        endings: INSTALLERS,
    }
}

/// The installers and plug-ins of a Mac.
pub fn extensions_of_mac(home: &Path) -> Vec<CleanupPlace> {
    let mut places = vec![installers(&home.join("Downloads"))];
    for library in [home.join("Library"), "/Library".into()] {
        places.extend(
            PLUG_INS
                .iter()
                .map(|(category, path, endings)| CleanupPlace {
                    category: *category,
                    folder: library.join(path),
                    reach: Reach::Named {
                        endings,
                        only_files: false,
                    },
                    name: None,
                    except: &[],
                }),
        );
    }
    places
}

fn itself(category: Category, folder: PathBuf, name: &str) -> CleanupPlace {
    CleanupPlace {
        category,
        folder,
        reach: Reach::Itself,
        name: Some(name.into()),
        except: &[],
    }
}

fn inside(category: Category, folder: PathBuf, except: &'static [&'static str]) -> CleanupPlace {
    CleanupPlace {
        category,
        folder,
        reach: Reach::Inside,
        name: None,
        except,
    }
}

fn tools(parent: &Path, tools: &[Tool]) -> Vec<CleanupPlace> {
    tools
        .iter()
        .map(|(path, name)| {
            let folder = path.iter().fold(parent.to_owned(), |all, it| all.join(it));
            itself(Category::Developer, folder, name)
        })
        .collect()
}

/// The places of a Mac.
pub fn of_mac(home: &Path) -> Vec<CleanupPlace> {
    let library = home.join("Library");
    let mut places = vec![
        inside(Category::AppCaches, library.join("Caches"), NOT_CACHES),
        inside(
            Category::Logs,
            library.join("Logs"),
            &["com.apple.*", "DiagnosticReports", "CrashReporter"],
        ),
        inside(
            Category::CrashReports,
            library.join("Logs/DiagnosticReports"),
            &[],
        ),
    ];
    places.extend(tools(home, TOOLS));
    places.extend(tools(
        home,
        &[
            (
                &["Library", "Developer", "Xcode", "DerivedData"],
                "Xcode, build output",
            ),
            (&["Library", "Caches", "pip"], "pip"),
            (&[".local", "share", "NuGet", "http-cache"], "NuGet"),
        ],
    ));
    places
}

/// The places of Windows.
pub fn of_windows(folders: &Folders) -> Vec<CleanupPlace> {
    let local = Path::new(&folders.local);
    let mut places = Vec::new();
    for parent in [local, Path::new(&folders.roaming)] {
        browsers(parent, parent, BROWSER_DEPTH, &mut places);
    }
    let reports = local.join("Microsoft").join("Windows").join("WER");
    places.extend([
        inside(Category::CrashReports, local.join("CrashDumps"), &[]),
        inside(Category::CrashReports, reports.join("ReportArchive"), &[]),
        inside(Category::CrashReports, reports.join("ReportQueue"), &[]),
        CleanupPlace {
            category: Category::TemporaryFiles,
            folder: local.join("Temp"),
            reach: Reach::OlderThan(OLD),
            name: None,
            except: &[],
        },
    ]);
    places.extend(tools(Path::new(&folders.profile), TOOLS));
    places.extend(tools(
        local,
        &[
            (&["npm-cache"], "npm"),
            (&["pip", "Cache"], "pip"),
            (&["NuGet", "v3-cache"], "NuGet"),
        ],
    ));
    places
}

/// Finds browsers and apps that are built like one, by the file that all of them have.
fn browsers(root: &Path, folder: &Path, depth: usize, places: &mut Vec<CleanupPlace>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        // This does not follow links.
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect();
    folders.sort();
    if folder != root && folder.join(BROWSER_SIGN).is_file() {
        let shown = folder.strip_prefix(root).unwrap_or(folder);
        let words: Vec<_> = shown
            .iter()
            .map(|part| part.to_string_lossy())
            .filter(|part| part != "User Data")
            .collect();
        let name = words.join(" ");
        let mut add = |folder: &Path, name: &str| {
            for cache in BROWSER_CACHES {
                let cache = folder.join(cache);
                if cache.is_dir() {
                    places.push(itself(Category::AppCaches, cache, name));
                }
            }
        };
        add(folder, &name);
        for profile in folders.iter().filter(|it| it.join("Preferences").is_file()) {
            let own = profile.file_name().unwrap_or_default().to_string_lossy();
            add(profile, &format!("{name}, {own}"));
        }
        return;
    }
    // Temporary files have a place of their own, and packages of the Store belong to Windows.
    let is_other =
        |it: &PathBuf| folder == root && (it.ends_with("Temp") || it.ends_with("Packages"));
    if depth > 0 {
        for inner in folders.iter().filter(|it| !is_other(it)) {
            browsers(root, inner, depth - 1, places);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_are_found_by_their_file_and_only_caches_are_taken() {
        let root = tempfile::tempdir().unwrap();
        let make = |folder: &str, file: &str| {
            let folder = root.path().join(folder);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join(file), "").unwrap();
        };
        make("Example/Browser/User Data", "Local State");
        make("Example/Browser/User Data/Default", "Preferences");
        make("Example/Browser/User Data/Default/Cache", "1");
        make("Example/Browser/User Data/Default/Network", "Cookies");
        make("Example/Browser/User Data/Other/Cache", "1");
        make("Chat", "Local State");
        make("Chat/GPUCache", "1");
        make("Plain/Cache", "1");
        make("Temp/Chat", "Local State");
        make("Temp/Chat/Cache", "1");
        let mut places = Vec::new();
        browsers(root.path(), root.path(), BROWSER_DEPTH, &mut places);
        let found: Vec<_> = places
            .iter()
            .map(|it| (it.name.as_deref().unwrap(), it.folder.file_name().unwrap()))
            .collect();
        assert_eq!(
            found,
            [
                ("Chat", "GPUCache".as_ref()),
                ("Example Browser, Default", "Cache".as_ref())
            ]
        );
    }

    #[test]
    fn no_place_is_somebody_elses_folder() {
        use phu_core::safety::paths::{Facts, check};
        // What is offered must pass the safety rules, or the user could never clear it.
        let mut mac = of_mac(Path::new("/Users/sam"));
        mac.extend(extensions_of_mac(Path::new("/Users/sam")));
        let around = crate::macos::places::surroundings("/Users/sam", Vec::new());
        for place in mac {
            // Windows joins the made-up folders of a Mac with its own sign.
            let folder = place.folder.to_str().unwrap().replace('\\', "/");
            let path = match place.reach {
                Reach::Itself => folder,
                Reach::Named { endings, .. } => format!("{folder}/x.{}", endings[0]),
                _ => format!("{folder}/x"),
            };
            let facts = Facts {
                real: Some(path.clone()),
                ..Facts::default()
            };
            assert_eq!(
                check(&path, &around.protection, &facts, &[]),
                Ok(()),
                "{path}"
            );
        }
    }
}
