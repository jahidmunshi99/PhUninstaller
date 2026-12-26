//! What Windows starts when the user signs in: `Run` keys, startup folders and tasks of packages.
//! <https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys>

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use phu_core::features::startup::{Fixed, StartupEntry, StartupFound, StartupPlace, StartupState};
use phu_core::model::app::Scope;
use phu_core::model::target::{Hive, Target};
use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_32KEY,
    KEY_WOW64_64KEY, RegType,
};
use winreg::types::FromRegValue;
use winreg::{HKEY, RegKey, RegValue};

use super::entry::program_of;
use super::registry::expand;
use super::shared::known_folder;
use super::{approval, shortcut, store};
use crate::tree;

const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
/// The tasks of packages, as Windows keeps them. Observed on Windows 11 and Windows Server 2025.
const TASKS: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
/// Between 1601, where Windows starts to count, and 1970, in seconds.
const SECONDS_TO_1970: u64 = 11_644_473_600;

/// Lists everything. What cannot be read is named.
pub fn items() -> StartupFound {
    let mut found = StartupFound::default();
    for (hive, is_32_bit) in [
        (Hive::CurrentUser, false),
        (Hive::AllUsers, false),
        (Hive::AllUsers, true),
    ] {
        if let Err(error) = run_key(hive, is_32_bit, &mut found) {
            tracing::warn!(%error, "A Run key could not be read");
            let end = if is_32_bit { " (32-bit)" } else { "" };
            let name = root(hive).1;
            found.unreadable.push(format!(r"{name}\{RUN}{end}"));
        }
    }
    for (hive, id) in [
        (Hive::CurrentUser, &FOLDERID_Startup),
        (Hive::AllUsers, &FOLDERID_CommonStartup),
    ] {
        let Some(folder) = known_folder(id) else {
            continue;
        };
        if let Err(error) = startup_folder(hive, Path::new(&folder), &mut found) {
            tracing::warn!(%error, "A startup folder could not be read");
            found.unreadable.push(folder);
        }
    }
    if let Err(error) = store_tasks(&mut found) {
        tracing::warn!(%error, "The tasks of packages could not be read");
        found.unreadable.push(format!(r"HKEY_CURRENT_USER\{TASKS}"));
    }
    found
}

fn root(hive: Hive) -> (HKEY, &'static str) {
    match hive {
        Hive::CurrentUser => (HKEY_CURRENT_USER, "HKEY_CURRENT_USER"),
        Hive::AllUsers => (HKEY_LOCAL_MACHINE, "HKEY_LOCAL_MACHINE"),
    }
}

fn scope(hive: Hive) -> Scope {
    match hive {
        Hive::CurrentUser => Scope::CurrentUser,
        Hive::AllUsers => Scope::AllUsers,
    }
}

/// Opens a key. `None` if it does not exist.
fn open(hive: Hive, path: &str, view: u32) -> io::Result<Option<RegKey>> {
    match RegKey::predef(root(hive).0).open_subkey_with_flags(path, KEY_READ | view) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        key => key.map(Some),
    }
}

fn run_key(hive: Hive, is_32_bit: bool, found: &mut StartupFound) -> io::Result<()> {
    let view = if is_32_bit {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    };
    let Some(key) = open(hive, RUN, view)? else {
        return Ok(());
    };
    for value in key.enum_values() {
        let (name, value) = value?;
        // Windows starts nothing from a value that is no text.
        let Ok(command) = String::from_reg_value(&value) else {
            continue;
        };
        // A default value without text is only an empty line, and it starts nothing.
        if name.is_empty() && command.trim().is_empty() {
            continue;
        }
        let expanded = expand(&command);
        let program = program_of(&expanded).filter(|it| it.contains(":\\"));
        let place = StartupPlace::RunKey {
            hive,
            is_32_bit,
            name: name.clone(),
        };
        found.entries.push(StartupEntry {
            state: state_of(&place),
            fixed: name.is_empty().then_some(Fixed::NoName),
            place,
            program: program.map(PathBuf::from),
            name: if name.is_empty() {
                command.clone()
            } else {
                name
            },
            command: Some(command),
            scope: scope(hive),
            is_at_start: true,
        });
    }
    Ok(())
}

fn startup_folder(hive: Hive, folder: &Path, found: &mut StartupFound) -> io::Result<()> {
    for entry in tree::look_in(folder, shortcut::program)? {
        let Target::File(path) = &entry.target else {
            continue;
        };
        if entry.is_folder || entry.name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let place = StartupPlace::StartupFolder {
            hive,
            name: entry.name.clone(),
        };
        let shown = path.file_stem().unwrap_or_default().to_string_lossy();
        let program = entry.starts.clone();
        found.entries.push(StartupEntry {
            state: state_of(&place),
            place,
            name: shown.into_owned(),
            command: Some(program.as_ref().unwrap_or(path).display().to_string()),
            program,
            scope: scope(hive),
            is_at_start: true,
            fixed: None,
        });
    }
    Ok(())
}

/// The tasks of installed packages. Windows has a function for them, but only for the package that
/// asks. <https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask>
fn store_tasks(found: &mut StartupFound) -> io::Result<()> {
    let Some(packages) = open(Hive::CurrentUser, TASKS, 0)? else {
        return Ok(());
    };
    let names = store::shown_names().map_err(|error| io::Error::other(error.detail))?;
    for family in packages.enum_keys() {
        let family = family?;
        // What a package leaves behind here does not start anything.
        let Some(shown) = names.get(&family) else {
            continue;
        };
        let Ok(package) = packages.open_subkey_with_flags(&family, KEY_READ) else {
            continue;
        };
        for task in package.enum_keys() {
            let task = task?;
            let state = package
                .open_subkey_with_flags(&task, KEY_READ)
                .and_then(|key| key.get_value::<u32, _>("State"));
            // Other keys of the package have no state.
            let Ok(state) = state else {
                continue;
            };
            // <https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptaskstate>
            let (state, fixed) = match state {
                0 | 1 => (StartupState::Off, Fixed::Store),
                2 => (StartupState::On, Fixed::Store),
                3 => (StartupState::Off, Fixed::Policy),
                4 => (StartupState::On, Fixed::Policy),
                _ => (StartupState::Unknown, Fixed::Store),
            };
            found.entries.push(StartupEntry {
                place: StartupPlace::StoreTask {
                    package: family.clone(),
                    name: task,
                },
                name: shown.clone(),
                command: None,
                program: None,
                scope: Scope::CurrentUser,
                state,
                is_at_start: true,
                fixed: Some(fixed),
            });
        }
    }
    Ok(())
}

/// The key with the switch of an item, and the name of the value in it.
fn switch_of(place: &StartupPlace) -> Option<(Hive, String, &str)> {
    let (hive, key, name) = match place {
        StartupPlace::RunKey {
            hive,
            is_32_bit,
            name,
        } => (hive, if *is_32_bit { "Run32" } else { "Run" }, name),
        StartupPlace::StartupFolder { hive, name } => (hive, "StartupFolder", name),
        _ => return None,
    };
    Some((*hive, format!(r"{APPROVED}\{key}"), name))
}

fn state_of(place: &StartupPlace) -> StartupState {
    let Some((hive, path, name)) = switch_of(place) else {
        return StartupState::Unknown;
    };
    let value = open(hive, &path, KEY_WOW64_64KEY).and_then(|key| match key {
        None => Ok(None),
        Some(key) => match key.get_raw_value(name) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            value => value.map(Some),
        },
    });
    match value {
        Ok(value) => approval::state(value.as_ref().map(|it| &*it.bytes)),
        Err(error) => {
            tracing::warn!(%error, "A switch could not be read");
            StartupState::Unknown
        }
    }
}

/// Switches an item in the way of Task Manager. The entry itself stays as it is.
///
/// # Errors
///
/// `Unsupported` for a task of a package, and the errors of Windows.
pub fn switch(place: &StartupPlace, is_on: bool) -> io::Result<()> {
    let (hive, path, name) = switch_of(place).ok_or(io::ErrorKind::Unsupported)?;
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |it| (it.as_secs() + SECONDS_TO_1970) * 10_000_000);
    let (key, _) = RegKey::predef(root(hive).0)
        .create_subkey_with_flags(path, KEY_SET_VALUE | KEY_WOW64_64KEY)?;
    let bytes = approval::value(is_on, time).to_vec();
    key.set_raw_value(
        name,
        &RegValue {
            bytes: bytes.into(),
            vtype: RegType::REG_BINARY,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_has_a_readable_list() {
        // Only reads.
        assert_eq!(items().unreadable, Vec::<String>::new());
    }

    /// Makes an entry of its own that starts nothing, and takes it away again.
    #[test]
    fn a_switch_is_read_back_and_the_entry_stays() {
        if std::env::var_os("PHU_SYSTEM_TESTS").is_none() {
            return;
        }
        for (hive, view, is_32_bit) in [
            (Hive::CurrentUser, KEY_WOW64_64KEY, false),
            (Hive::AllUsers, KEY_WOW64_64KEY, false),
            (Hive::AllUsers, KEY_WOW64_32KEY, true),
        ] {
            let name = format!("PhUninstaller উদাহরণ {}", std::process::id());
            let (run, _) = RegKey::predef(root(hive).0)
                .create_subkey_with_flags(RUN, KEY_READ | KEY_SET_VALUE | view)
                .unwrap();
            run.set_value(&name, &r#""C:\no\such program.exe" /quiet"#)
                .unwrap();
            let find = || {
                let entries = items().entries;
                let mut own = entries.into_iter().filter(|it| it.name == name);
                (own.next().unwrap(), own.next().is_none())
            };
            let (entry, is_alone) = find();
            assert!(is_alone);
            assert_eq!(entry.state, StartupState::On);
            assert_eq!(
                entry.program.as_deref(),
                Some(Path::new(r"C:\no\such program.exe"))
            );
            assert_eq!(
                entry.place,
                StartupPlace::RunKey {
                    hive,
                    is_32_bit,
                    name: name.clone()
                }
            );
            for is_on in [false, true, false] {
                switch(&entry.place, is_on).unwrap();
                let expected = StartupEntry {
                    state: is_on.into(),
                    ..entry.clone()
                };
                assert_eq!(find().0, expected);
            }
            run.delete_value(&name).unwrap();
            let (hive, path, name) = switch_of(&entry.place).unwrap();
            let approved = RegKey::predef(root(hive).0)
                .open_subkey_with_flags(path, KEY_SET_VALUE | KEY_WOW64_64KEY)
                .unwrap();
            approved.delete_value(name).unwrap();
        }
    }
}
