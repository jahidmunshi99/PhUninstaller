//! Reads the `Uninstall` keys.
//! <https://learn.microsoft.com/en-us/windows/win32/msi/uninstall-registry-key>

use std::io;
use std::path::Path;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::model::app::Scope;
use phu_core::model::target::{Hive, RegistryKey, Target};
use phu_core::platform::{AppPlace, AppsFound, FoundEntry};
use winreg::RegKey;
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};

use super::entry::{Entry, Listed, to_app};
use super::shared::SharedFolders;

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

/// Reads one of the three registry places.
pub fn apps(place: AppPlace, shared: &SharedFolders) -> Result<AppsFound, EngineError> {
    let unreadable =
        |error: io::Error| EngineError::new(ErrorCode::AppsUnreadable, error.to_string());
    let (root, view, scope) = match place {
        AppPlace::RegistryAllUsers => (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, Scope::AllUsers),
        AppPlace::RegistryAllUsers32 => (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, Scope::AllUsers),
        _ => (HKEY_CURRENT_USER, KEY_WOW64_64KEY, Scope::CurrentUser),
    };
    let list = match RegKey::predef(root).open_subkey_with_flags(UNINSTALL, KEY_READ | view) {
        Ok(key) => key,
        // A new user has no such key.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(AppsFound::default()),
        Err(error) => return Err(unreadable(error)),
    };
    let mut found = AppsFound::default();
    for name in list.enum_keys() {
        let name = name.map_err(unreadable)?;
        let Ok(key) = list.open_subkey_with_flags(&name, KEY_READ | view) else {
            found.unreadable += 1;
            continue;
        };
        let app = to_app(
            read(name, &key),
            scope,
            place == AppPlace::RegistryAllUsers32,
            shared,
            |folder| Path::new(folder).is_dir(),
        );
        match app {
            Some(Listed {
                app,
                is_hidden: false,
            }) => found.apps.push(app),
            hidden => {
                found.hidden += 1;
                found.hidden_apps.extend(hidden.map(|it| it.app));
            }
        }
    }
    Ok(found)
}

/// Lists the keys in a key. One that does not exist is empty.
///
/// # Errors
///
/// If it cannot be read.
pub fn look_in(key: &RegistryKey) -> io::Result<Vec<FoundEntry>> {
    let Some(found) = open(key)? else {
        return Ok(Vec::new());
    };
    found
        .enum_keys()
        .map(|name| {
            let name = name?;
            Ok(FoundEntry {
                target: Target::RegistryKey(RegistryKey {
                    path: format!("{}\\{name}", key.path),
                    ..key.clone()
                }),
                name,
                is_folder: true,
                starts: None,
            })
        })
        .collect()
}

/// Tells if a key is there.
///
/// # Errors
///
/// If Windows does not say.
pub fn exists(key: &RegistryKey) -> io::Result<bool> {
    Ok(open(key)?.is_some())
}

fn open(key: &RegistryKey) -> io::Result<Option<RegKey>> {
    let hive = match key.hive {
        Hive::CurrentUser => HKEY_CURRENT_USER,
        Hive::AllUsers => HKEY_LOCAL_MACHINE,
    };
    let view = if key.is_32_bit {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    };
    match RegKey::predef(hive).open_subkey_with_flags(&key.path, KEY_READ | view) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        found => found.map(Some),
    }
}

fn read(name: String, key: &RegKey) -> Entry {
    // A value of the wrong kind is treated like a missing one, as Windows does.
    let text = |value: &str| key.get_value::<String, _>(value).ok();
    let number = |value: &str| key.get_value::<u32, _>(value).ok();
    let path = |value: &str| text(value).map(|text| expand(&text));
    Entry {
        key: name,
        name: text("DisplayName"),
        version: text("DisplayVersion"),
        publisher: text("Publisher"),
        installed: text("InstallDate"),
        location: path("InstallLocation"),
        icon: path("DisplayIcon"),
        uninstall: path("UninstallString"),
        size_kb: number("EstimatedSize"),
        is_system: number("SystemComponent") == Some(1),
        is_msi: number("WindowsInstaller") == Some(1),
        parent: text("ParentKeyName"),
        release_type: text("ReleaseType"),
    }
}

/// Replaces `%ProgramFiles%` and the like. An unknown name stays as it is.
fn expand(text: &str) -> String {
    let mut parts = text.split('%');
    let mut result = parts.next().unwrap_or_default().to_owned();
    let mut rest: Vec<&str> = parts.collect();
    rest.reverse();
    while let Some(name) = rest.pop() {
        match (std::env::var(name), rest.is_empty()) {
            (Ok(value), false) => {
                result.push_str(&value);
                result.push_str(rest.pop().unwrap_or_default());
            }
            _ => {
                result.push('%');
                result.push_str(name);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_between_percent_signs_are_replaced() {
        let root = std::env::var("SystemRoot").unwrap();
        assert_eq!(expand(r"%SystemRoot%\a.exe"), format!(r"{root}\a.exe"));
        assert_eq!(expand(r"%SystemRoot%%SystemRoot%"), format!("{root}{root}"));
        for same in ["", "a", "100%", "%no such name%", r"C:\50% off\a.exe"] {
            assert_eq!(expand(same), same);
        }
    }

    #[test]
    fn this_computer_has_a_readable_list() {
        // Only reads. Every Windows has entries for all users.
        let found = apps(
            AppPlace::RegistryAllUsers,
            &SharedFolders::of_this_computer(),
        )
        .unwrap();
        assert!(!found.apps.is_empty() || found.hidden > 0);
    }
}
