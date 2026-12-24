//! Finds out if a program from a folder is running.
#![cfg_attr(
    not(any(windows, target_os = "macos")),
    allow(dead_code, reason = "used on Windows and macOS")
)]

use std::path::{Path, PathBuf};

use phu_core::model::app::RunState;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Looks at the running programs once.
pub fn state(folder: &Path) -> RunState {
    let Ok(mut system) = System::new() else {
        return RunState::Unknown;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        false,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    judge(
        folder,
        system.processes().values().map(|process| Program {
            path: process.exe().map(PathBuf::from),
            name: PathBuf::from(process.name()),
        }),
        |file| folder.join(file).exists(),
    )
}

/// A running program. The system does not always tell its path.
struct Program {
    path: Option<PathBuf>,
    name: PathBuf,
}

fn judge(
    folder: &Path,
    programs: impl Iterator<Item = Program>,
    is_in_folder: impl Fn(&Path) -> bool,
) -> RunState {
    let folder = comparable(folder);
    let mut state = RunState::NotRunning;
    for program in programs {
        match program.path {
            Some(path) if comparable(&path).starts_with(&folder) => return RunState::Running,
            // The path is a secret, but a program with this name is in the folder.
            None if !program.name.as_os_str().is_empty() && is_in_folder(&program.name) => {
                state = RunState::Unknown;
            }
            _ => {}
        }
    }
    state
}

/// Windows does not tell capital and small letters apart.
fn comparable(path: &Path) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(path.to_string_lossy().to_lowercase())
    } else {
        path.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(path: Option<&str>, name: &str) -> Program {
        Program {
            path: path.map(PathBuf::from),
            name: name.into(),
        }
    }

    #[test]
    fn only_programs_inside_the_folder_count() {
        let folder = Path::new("/apps/Example");
        let judge = |programs: Vec<Program>| {
            judge(folder, programs.into_iter(), |file| {
                file == Path::new("example")
            })
        };
        assert_eq!(
            judge(vec![program(Some("/apps/Example/bin/x"), "x")]),
            RunState::Running
        );
        assert_eq!(
            judge(vec![program(Some("/apps/Example Two/x"), "x")]),
            RunState::NotRunning
        );
        assert_eq!(judge(vec![program(None, "example")]), RunState::Unknown);
        assert_eq!(judge(vec![program(None, "other")]), RunState::NotRunning);
        assert_eq!(judge(vec![program(None, "")]), RunState::NotRunning);
    }

    #[test]
    fn this_test_itself_is_found() {
        let me = std::env::current_exe().unwrap();
        assert_eq!(state(me.parent().unwrap()), RunState::Running);
    }
}
