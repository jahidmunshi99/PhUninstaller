//! Finds out if a program from a folder is running.
#![cfg_attr(
    not(any(windows, target_os = "macos")),
    allow(dead_code, reason = "used on Windows and macOS")
)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use phu_core::model::app::RunState;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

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

/// The paths of all running programs. The system does not always tell the path of a program of
/// another user, so services and programs that start by themselves are asked for as well.
///
/// # Errors
///
/// If the system does not list them.
pub fn programs() -> std::io::Result<Vec<String>> {
    let mut system = System::new().map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        false,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let found: Vec<String> = system
        .processes()
        .values()
        .filter_map(|it| Some(it.exe()?.to_string_lossy().into_owned()))
        .filter(|it| !it.is_empty())
        .collect();
    // At least this program runs.
    if found.is_empty() {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(found)
}

/// A program and everything that it started, also through programs that have ended.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows has uninstallers")
)]
pub struct Family {
    system: Option<System>,
    /// Everybody who was seen, and nobody is taken off: a child still names its ended parent.
    members: HashSet<Pid>,
    /// Another program can get the number of one that has ended. It would have started earlier.
    since: u64,
}

#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows has uninstallers")
)]
impl Family {
    /// Starts with one program.
    pub fn new(first: u32) -> Self {
        Self {
            system: System::new().ok(),
            members: HashSet::from([Pid::from_u32(first)]),
            since: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                // The start of a program is known only in whole seconds.
                .map_or(0, |now| now.as_secs().saturating_sub(2)),
        }
    }

    /// Looks for new members, and tells if any member is running.
    pub fn has_others(&mut self) -> bool {
        let Some(system) = &mut self.system else {
            return false;
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        let mut is_running = false;
        loop {
            let before = self.members.len();
            for (id, process) in system.processes() {
                let is_child = process
                    .parent()
                    .is_some_and(|parent| self.members.contains(&parent))
                    && process.start_time() >= self.since;
                if is_child {
                    self.members.insert(*id);
                }
                is_running |= self.members.contains(id);
            }
            if self.members.len() == before {
                return is_running;
            }
        }
    }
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

    #[cfg(unix)]
    #[test]
    fn a_child_is_found_while_it_runs() {
        use std::process::Command;
        let mut child = Command::new("/bin/sh")
            .args(["-c", "sleep 30; true"])
            .spawn()
            .unwrap();
        let mut family = Family::new(child.id());
        assert!(family.has_others());
        child.kill().unwrap();
        child.wait().unwrap();
        // The shell is gone, and its own child was seen or is seen now.
        let mut alone = Family::new(u32::MAX - 1);
        assert!(!alone.has_others());
    }

    #[test]
    fn this_test_itself_is_found() {
        let me = std::env::current_exe().unwrap();
        let all = programs().unwrap();
        assert!(all.iter().any(|it| Path::new(it) == me));
        assert_eq!(state(me.parent().unwrap()), RunState::Running);
    }
}
