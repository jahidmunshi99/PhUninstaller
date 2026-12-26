//! Reads one entry of an `Uninstall` key. It works on text only, so it is tested on every system.

use std::path::PathBuf;

use phu_core::model::app::{App, AppId, AppSource, Location, Scope};
use phu_core::safety::text::{Style, comparable, is_inside};
use time::{Date, Month};

use super::shared::SharedFolders;

/// The values of one entry that matter here, as they are in the registry.
#[derive(Debug, Clone, Default)]
pub struct Entry {
    /// The name of the key.
    pub key: String,
    /// `DisplayName`.
    pub name: Option<String>,
    /// `DisplayVersion`.
    pub version: Option<String>,
    /// `Publisher`.
    pub publisher: Option<String>,
    /// `InstallDate`.
    pub installed: Option<String>,
    /// `InstallLocation`.
    pub location: Option<String>,
    /// `DisplayIcon`.
    pub icon: Option<String>,
    /// `UninstallString`.
    pub uninstall: Option<String>,
    /// `EstimatedSize`, in KB.
    pub size_kb: Option<u32>,
    /// `SystemComponent` is 1.
    pub is_system: bool,
    /// `WindowsInstaller` is 1.
    pub is_msi: bool,
    /// `ParentKeyName`: the entry is an update of another one.
    pub parent: Option<String>,
    /// `ReleaseType`: for example "Security Update".
    pub release_type: Option<String>,
}

/// An entry with a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The app.
    pub app: App,
    /// If Windows does not show it either: parts of the system, updates, and entries without a way
    /// to uninstall them.
    pub is_hidden: bool,
}

/// Turns an entry into an app. `None` if it has no name.
pub fn to_app(
    entry: Entry,
    scope: Scope,
    is_32_bit: bool,
    shared: &SharedFolders,
    folder_exists: impl Fn(&str) -> bool,
) -> Option<Listed> {
    let name = filled(entry.name)?;
    let uninstall = filled(entry.uninstall);
    let is_update = filled(entry.parent).is_some()
        || entry
            .release_type
            .is_some_and(|kind| kind.contains("Update") || kind == "Hotfix");
    let is_hidden = entry.is_system || is_update || (uninstall.is_none() && !entry.is_msi);
    let source = match (entry.is_msi, is_32_bit) {
        (false, false) => AppSource::WindowsRegistry,
        (false, true) => AppSource::WindowsRegistry32,
        (true, false) => AppSource::WindowsMsi,
        (true, true) => AppSource::WindowsMsi32,
    };
    let icon = filled(entry.icon);
    let is_usable = |folder: &String| !shared.contains(folder) && folder_exists(folder);
    let recorded = filled(entry.location)
        .map(|path| {
            path.trim_matches('"')
                .trim_end_matches(['\\', '/'])
                .to_owned()
        })
        .filter(is_usable);
    let is_recorded = recorded.is_some();
    let location = recorded.or_else(|| {
        let from_icon = icon.as_deref().map(|text| split_icon(text).0);
        // MSI entries name msiexec, which is in the folder of Windows and so never usable.
        let from_uninstaller = uninstall.as_deref().and_then(program_of);
        let mut folders = [from_icon, from_uninstaller]
            .into_iter()
            .flatten()
            .filter_map(|file| Some(file.rsplit_once('\\')?.0.to_owned()))
            .filter(is_usable);
        let first = folders.next()?;
        // An icon is often in a folder such as `images` inside the folder of the app.
        let outer = folders.find(|it| {
            is_inside(
                &comparable(&first, Style::Windows),
                &comparable(it, Style::Windows),
                Style::Windows,
            )
        });
        Some(outer.unwrap_or(first))
    });
    let app = App {
        id: AppId::new(source, scope, &entry.key),
        name,
        source,
        scope,
        version: filled(entry.version),
        publisher: filled(entry.publisher),
        installed: entry.installed.as_deref().and_then(day),
        location: location.map(|path| Location {
            path: PathBuf::from(path),
            is_recorded,
        }),
        identifier: Some(entry.key),
        used_folder: None,
        recorded_size: entry
            .size_kb
            .filter(|&size| size > 0)
            .map(|size| u64::from(size) * 1024),
        icon,
        uninstall,
    };
    Some(Listed { app, is_hidden })
}

/// The file and the number of an icon.
pub fn icon_place(text: &str) -> (PathBuf, i32) {
    let (file, index) = split_icon(text);
    (PathBuf::from(file), index)
}

/// `"C:\A, B\app.exe",-3` is the icon -3 in the file. The number and the quotes can be missing.
fn split_icon(text: &str) -> (&str, i32) {
    let text = text.trim();
    let (file, index) = match text.rsplit_once(',') {
        Some((file, number)) => match number.trim().parse() {
            Ok(index) => (file, index),
            Err(_) => (text, 0),
        },
        None => (text, 0),
    };
    (file.trim().trim_matches('"'), index)
}

/// The program at the start of a command. Windows allows a path with spaces and without quotes, so
/// such a path ends at the first `.exe`.
pub fn program_of(command: &str) -> Option<&str> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        return rest.split_once('"').map(|(program, _)| program);
    }
    let end = command.to_ascii_lowercase().find(".exe")? + ".exe".len();
    command.get(..end)
}

/// The program of a command, and everything after it as it is written.
pub fn split_command(command: &str) -> Option<(&str, &str)> {
    let command = command.trim();
    let program = program_of(command)?;
    let rest = command.trim_start_matches('"').strip_prefix(program)?;
    Some((program, rest.strip_prefix('"').unwrap_or(rest).trim()))
}

/// Tells if a text is the name of a product of Windows Installer, `{12345678-…}`, and nothing
/// more. It becomes part of a command.
pub fn is_product_code(text: &str) -> bool {
    let inner = text.strip_prefix('{').and_then(|it| it.strip_suffix('}'));
    inner.is_some_and(|inner| {
        let lengths: Vec<usize> = inner.split('-').map(str::len).collect();
        lengths == [8, 4, 4, 4, 12]
            && inner
                .bytes()
                .all(|sign| sign == b'-' || sign.is_ascii_hexdigit())
    })
}

/// `20261224` as `2026-12-24`. Some installers write other forms, which could be read in two ways.
fn day(text: &str) -> Option<String> {
    let text = text.trim();
    if text.len() != 8 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let month = Month::try_from(text[4..6].parse::<u8>().ok()?).ok()?;
    let date =
        Date::from_calendar_date(text[..4].parse().ok()?, month, text[6..].parse().ok()?).ok()?;
    (date.year() >= 1990).then(|| date.to_string())
}

/// Text that is not empty.
fn filled(text: Option<String>) -> Option<String> {
    let text = text?.trim_matches(['\0', ' ', '\t', '\r', '\n']).to_owned();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> Entry {
        Entry {
            key: "Example".into(),
            name: Some("Example Editor".into()),
            uninstall: Some(r#""C:\Program Files\Example\unins000.exe" /SILENT"#.into()),
            ..Entry::default()
        }
    }

    fn shared() -> SharedFolders {
        SharedFolders::new(
            [r"C:\Program Files".into(), r"C:\ProgramData".into()],
            Some(r"C:\Windows".into()),
        )
    }

    fn read(entry: Entry) -> Option<App> {
        to_app(entry, Scope::AllUsers, false, &shared(), |_| true)
            .filter(|it| !it.is_hidden)
            .map(|it| it.app)
    }

    fn folder(entry: Entry) -> Option<(String, bool)> {
        let location = read(entry).unwrap().location?;
        Some((location.path.to_str().unwrap().into(), location.is_recorded))
    }

    #[test]
    fn an_icon_in_an_inner_folder_does_not_hide_the_folder_of_the_app() {
        let with_icon = |icon: &str| {
            folder(Entry {
                icon: Some(icon.into()),
                ..entry()
            })
        };
        let app = || Some((r"C:\Program Files\Example".to_owned(), false));
        assert_eq!(with_icon(r"C:\Program Files\Example\images\app.ico"), app());
        assert_eq!(
            with_icon(r"D:\Example\app.exe,0"),
            Some((r"D:\Example".into(), false))
        );
    }

    #[test]
    fn entries_that_windows_hides_are_hidden() {
        assert!(read(entry()).is_some());
        for hidden in [
            Entry {
                name: None,
                ..entry()
            },
            Entry {
                name: Some("  ".into()),
                ..entry()
            },
            Entry {
                is_system: true,
                ..entry()
            },
            Entry {
                parent: Some("Office".into()),
                ..entry()
            },
            Entry {
                release_type: Some("Security Update".into()),
                ..entry()
            },
            Entry {
                uninstall: None,
                ..entry()
            },
        ] {
            assert_eq!(read(hidden.clone()), None, "{hidden:?}");
        }
        let msi = Entry {
            uninstall: None,
            is_msi: true,
            ..entry()
        };
        assert_eq!(read(msi).unwrap().source, AppSource::WindowsMsi);
    }

    #[test]
    fn the_recorded_folder_comes_first() {
        let recorded = Entry {
            location: Some(r#""D:\Apps\Example\""#.into()),
            icon: Some(r"C:\Other\example.exe,0".into()),
            ..entry()
        };
        assert_eq!(folder(recorded), Some((r"D:\Apps\Example".into(), true)));
    }

    #[test]
    fn a_missing_or_shared_folder_is_worked_out() {
        for location in [None, Some(""), Some(r"C:\Program Files\"), Some(r"C:\")] {
            let entry = Entry {
                location: location.map(Into::into),
                ..entry()
            };
            assert_eq!(
                folder(entry),
                Some((r"C:\Program Files\Example".into(), false)),
                "{location:?}"
            );
        }
    }

    #[test]
    fn a_shared_folder_is_never_the_folder_of_an_app() {
        for command in [
            r"MsiExec.exe /X{12345678-0000-0000-0000-000000000000}",
            r"C:\Windows\System32\msiexec.exe /x {1}",
            r"C:\Program Files\uninstall.exe",
            "rundll32 something",
        ] {
            let entry = Entry {
                uninstall: Some(command.into()),
                ..entry()
            };
            assert_eq!(folder(entry), None, "{command}");
        }
    }

    #[test]
    fn a_folder_that_is_gone_is_not_used() {
        let entry = Entry {
            location: Some(r"D:\Gone".into()),
            ..entry()
        };
        let app = to_app(entry, Scope::AllUsers, false, &shared(), |_| false).unwrap();
        assert_eq!(app.app.location, None);
    }

    #[test]
    fn programs_are_found_in_commands() {
        for (command, program) in [
            (r#""C:\A B\u.exe" /S"#, Some(r"C:\A B\u.exe")),
            (r"C:\A B\u.exe /S", Some(r"C:\A B\u.exe")),
            (r"C:\A\Update.EXE --uninstall", Some(r"C:\A\Update.EXE")),
            (r#""C:\not closed"#, None),
            ("", None),
        ] {
            assert_eq!(program_of(command), program, "{command}");
        }
    }

    #[test]
    fn arguments_stay_as_they_are_written() {
        for (command, program, args) in [
            (r#""C:\A B\u.exe" /S "x y""#, r"C:\A B\u.exe", r#"/S "x y""#),
            (r"C:\A B\u.exe /S", r"C:\A B\u.exe", "/S"),
            (r"C:\A\u.exe", r"C:\A\u.exe", ""),
            ("rundll32.exe a.dll,Run", "rundll32.exe", "a.dll,Run"),
        ] {
            assert_eq!(split_command(command), Some((program, args)), "{command}");
        }
        assert_eq!(split_command("uninstall.bat"), None);
    }

    #[test]
    fn only_a_product_code_is_one() {
        assert!(is_product_code("{7FC31B21-4F4E-39CB-ACE0-1E4E75460E5E}"));
        for other in [
            "",
            "Example",
            "{7FC31B21-4F4E-39CB-ACE0-1E4E75460E5E} /quiet",
            "{7FC31B21-4F4E-39CB-ACE0-1E4E7546 /q}",
            "7FC31B21-4F4E-39CB-ACE0-1E4E75460E5E",
        ] {
            assert!(!is_product_code(other), "{other}");
        }
    }

    #[test]
    fn icons_can_have_commas_quotes_and_numbers() {
        for (text, file, index) in [
            (r"C:\A\a.exe", r"C:\A\a.exe", 0),
            (r"C:\A\a.exe,-3", r"C:\A\a.exe", -3),
            (r#""C:\A, B\a.exe",1"#, r"C:\A, B\a.exe", 1),
            (r"C:\A, B\a.ico", r"C:\A, B\a.ico", 0),
        ] {
            assert_eq!(split_icon(text), (file, index), "{text}");
        }
    }

    #[test]
    fn only_clear_dates_are_used() {
        assert_eq!(day("20261224"), Some("2026-12-24".into()));
        for unclear in [
            "",
            "20261324",
            "20260230",
            "12/24/2026",
            "00000000",
            "১২৩৪৫৬৭৮",
        ] {
            assert_eq!(day(unclear), None, "{unclear}");
        }
    }

    #[test]
    fn the_size_is_in_kilobytes_and_zero_is_unknown() {
        let size = |size_kb| read(Entry { size_kb, ..entry() }).unwrap().recorded_size;
        assert_eq!(size(Some(2)), Some(2048));
        assert_eq!(size(Some(0)), None);
        assert_eq!(size(None), None);
    }

    #[test]
    fn bangla_names_and_empty_values_are_fine() {
        let app = read(Entry {
            name: Some("উদাহরণ".into()),
            publisher: Some(String::new()),
            version: Some("1.0\0".into()),
            ..entry()
        })
        .unwrap();
        assert_eq!(app.name, "উদাহরণ");
        assert_eq!(app.publisher, None);
        assert_eq!(app.version.as_deref(), Some("1.0"));
    }
}
