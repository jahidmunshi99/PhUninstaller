//! What `launchd` starts: agents when a user signs in, and daemons with the computer.
//! <https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingLaunchdJobs.html>

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use phu_core::features::startup::{Fixed, StartupEntry, StartupFound, StartupPlace, StartupState};
use phu_core::model::app::Scope;
use phu_core::model::target::Target;
use plist::{Dictionary, Value};

use crate::tree;

/// The switches of one part of `launchd`: a label, and if it was switched off.
pub type Switches = HashMap<String, bool>;

/// Reads the answer of `launchctl print-disabled`. The words differ between versions of macOS.
/// `None` if it is no such answer.
pub fn switches(answer: &str) -> Option<Switches> {
    let mut lines = answer
        .lines()
        .skip_while(|line| !line.contains("disabled services"));
    lines.next()?;
    Some(
        lines
            // Other lists can follow.
            .take_while(|line| line.trim() != "}")
            .filter_map(|line| {
                let (label, state) = line.trim().split_once("=>")?;
                let label = label.trim().strip_prefix('"')?.strip_suffix('"')?;
                let is_off = match state.trim() {
                    "disabled" | "true" => true,
                    "enabled" | "false" => false,
                    _ => return None,
                };
                Some((label.to_owned(), is_off))
            })
            .collect(),
    )
}

/// Reads the items of one folder. `switches` is `None` if macOS did not tell them.
pub fn items_in(
    folder: &Path,
    scope: Scope,
    is_daemon: bool,
    switches: Option<&Switches>,
    found: &mut StartupFound,
) {
    let entries = tree::look_in(folder, |_| None).unwrap_or_else(|error| {
        tracing::warn!(%error, "A folder of launchd could not be read");
        found.unreadable.push(folder.display().to_string());
        Vec::new()
    });
    for entry in entries {
        let Target::File(file) = entry.target else {
            continue;
        };
        if entry.is_folder || file.extension().is_none_or(|end| end != "plist") {
            continue;
        }
        let Some(job) = Value::from_file(&file)
            .ok()
            .and_then(Value::into_dictionary)
        else {
            found.unreadable.push(file.display().to_string());
            continue;
        };
        let label = text(&job, "Label").unwrap_or_default();
        // Parts of macOS.
        if !label.starts_with("com.apple.") {
            found
                .entries
                .push(item(file, &job, label, scope, is_daemon, switches));
        }
    }
}

fn text(job: &Dictionary, key: &str) -> Option<String> {
    Some(job.get(key)?.as_string()?.to_owned())
}

fn item(
    file: PathBuf,
    job: &Dictionary,
    label: String,
    scope: Scope,
    is_daemon: bool,
    switches: Option<&Switches>,
) -> StartupEntry {
    let is_true = |key: &str| job.get(key).and_then(Value::as_boolean) == Some(true);
    let mut words: Vec<String> = job
        .get("ProgramArguments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|it| Some(it.as_string()?.to_owned()))
        .collect();
    let program = text(job, "Program").or_else(|| words.first().cloned());
    // The first argument is only the name that the program is told.
    if let Some((first, program)) = words.first_mut().zip(program.as_ref()) {
        first.clone_from(program);
    } else {
        words.extend(program.clone());
    }
    let state = switches.map_or(StartupState::Unknown, |switches| {
        let is_off = switches.get(&label).copied();
        (!is_off.unwrap_or_else(|| is_true("Disabled"))).into()
    });
    // The label becomes the last part of a target such as `gui/501/com.example.agent`.
    let is_plain =
        !label.is_empty() && !label.contains(|sign: char| sign == '/' || sign.is_control());
    let fixed = if !is_plain {
        Some(Fixed::NoName)
    } else if state == StartupState::Unknown {
        Some(Fixed::NoState)
    } else {
        None
    };
    let name = if label.is_empty() {
        file.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    } else {
        label.clone()
    };
    let is_kept_alive = job
        .get("KeepAlive")
        .is_some_and(|it| it.as_boolean() != Some(false));
    StartupEntry {
        place: if is_daemon {
            StartupPlace::Daemon { label, file }
        } else {
            StartupPlace::Agent { label, file }
        },
        name,
        command: (!words.is_empty()).then(|| words.join(" ")),
        program: program.map(PathBuf::from).filter(|it| it.is_absolute()),
        scope,
        state,
        is_at_start: is_true("RunAtLoad") || is_kept_alive,
        fixed,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn both_kinds_of_answers_are_read() {
        let new = "disabled services = {\n\t\t\"com.example.a\" => disabled\n\t\t\"com.example.b\" => enabled\n\t}\n\tlogin item associations = {\n\t\t\"com.example.c\" => disabled\n\t}\n";
        let old = "\tdisabled services = {\n\t\t\"com.example.a\" => true\n\t\t\"com.example.b\" => false\n\t\t\"odd\" => maybe\n\t}\n";
        let expected: Switches = [
            ("com.example.a".into(), true),
            ("com.example.b".into(), false),
        ]
        .into();
        assert_eq!(switches(new), Some(expected.clone()));
        assert_eq!(switches(old), Some(expected));
        assert_eq!(switches("disabled services = {\n}"), Some(Switches::new()));
        assert_eq!(switches("Could not find domain"), None);
    }

    #[test]
    fn a_job_is_on_unless_its_file_or_a_switch_says_no() {
        let folder = tempfile::tempdir().unwrap();
        let add = |name: &str, inner: &str| {
            let text = format!("<plist><dict>{inner}</dict></plist>");
            fs::write(folder.path().join(name), text).unwrap();
        };
        let label = |label: &str| format!("<key>Label</key><string>{label}</string>");
        let off = "<key>Disabled</key><true/>";
        add(
            "a.plist",
            &format!(
                "{}<key>RunAtLoad</key><true/><key>Program</key><string>/a b/run</string><key>ProgramArguments</key><array><string>run</string><string>-x</string></array>",
                label("com.example.a")
            ),
        );
        add("b.plist", &format!("{}{off}", label("com.example.b")));
        add("c.plist", &format!("{}{off}", label("com.example.c")));
        add("d.plist", &label("com.example.d"));
        add("e.plist", &label("com.apple.e"));
        add("f.plist", &label("../f"));
        add("g.plist", "<key>KeepAlive</key><true/>");
        fs::write(folder.path().join("h.plist"), "?").unwrap();
        fs::write(folder.path().join("notes.txt"), "?").unwrap();

        let known: Switches = [
            ("com.example.c".into(), false),
            ("com.example.d".into(), true),
        ]
        .into();
        let look = |known: Option<&Switches>| {
            let mut found = StartupFound::default();
            items_in(folder.path(), Scope::AllUsers, false, known, &mut found);
            found
        };
        let found = look(Some(&known));
        let states: Vec<_> = found
            .entries
            .iter()
            .map(|it| (&*it.name, it.state, it.fixed, it.is_at_start))
            .collect();
        use StartupState::{Off, On};
        assert_eq!(
            states,
            [
                ("com.example.a", On, None, true),
                ("com.example.b", Off, None, false),
                ("com.example.c", On, None, false),
                ("com.example.d", Off, None, false),
                ("../f", On, Some(Fixed::NoName), false),
                ("g", On, Some(Fixed::NoName), true),
            ]
        );
        assert_eq!(found.entries[0].command.as_deref(), Some("/a b/run -x"));
        assert_eq!(
            found.entries[0].program.as_deref(),
            Some(Path::new("/a b/run"))
        );
        assert_eq!(found.entries[1].command, None);
        assert_eq!(found.unreadable.len(), 1);
        assert!(found.unreadable[0].ends_with("h.plist"));

        // Without the switches nothing is known, and nothing can be switched.
        let blind = look(None);
        assert_eq!(blind.entries[0].state, StartupState::Unknown);
        assert_eq!(blind.entries[0].fixed, Some(Fixed::NoState));
    }

    #[test]
    fn a_missing_folder_is_empty() {
        let mut found = StartupFound::default();
        items_in(
            Path::new("/no/such/folder"),
            Scope::AllUsers,
            true,
            None,
            &mut found,
        );
        assert_eq!(found, StartupFound::default());
    }
}
