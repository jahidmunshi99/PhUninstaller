//! Lists folders and finds out facts about files, in the same way on every system.
#![cfg_attr(
    not(any(windows, target_os = "macos")),
    allow(dead_code, reason = "used on Windows and macOS")
)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use phu_core::model::target::{FileId, Form, Target};
use phu_core::platform::FoundEntry;
use phu_core::safety::paths::Facts;

/// Lists what is directly in a folder. `starts` reads which program a file starts.
///
/// # Errors
///
/// If the folder exists and cannot be read.
pub fn look_in(
    folder: &Path,
    starts: impl Fn(&Path) -> Option<PathBuf>,
) -> io::Result<Vec<FoundEntry>> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        // This does not follow links.
        let kind = entry.file_type()?;
        found.push(FoundEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_folder: kind.is_dir(),
            starts: kind.is_file().then(|| starts(&path)).flatten(),
            target: Target::File(path),
        });
    }
    // The system gives no order, and the same computer should give the same plan twice.
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// Follows every link above a path, but not the path itself.
pub fn facts(path: &Path) -> Facts {
    let is_there = fs::symlink_metadata(path).is_ok();
    Facts {
        real: is_there.then(|| real_place(path)).flatten(),
        is_mount: is_mount(path),
        is_remote: false,
        id: id(path).ok(),
    }
}

/// The same for a path whose last part may not exist.
pub fn real_place(path: &Path) -> Option<String> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        // The root has nothing above it.
        return Some(plain_prefix(fs::canonicalize(path).ok()?.to_str()?));
    };
    let real = fs::canonicalize(folder).ok()?.join(name);
    Some(plain_prefix(real.to_str()?))
}

/// Tells if something is at a path. A link counts as itself.
///
/// # Errors
///
/// If the system does not say.
pub fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// More files than this in one folder are not looked at.
const MOST_FILES: usize = 20_000;

/// How long ago anything in a file or folder changed or came there. `None` if a part of it cannot
/// be read, or if it is too large to know soon.
pub fn age(path: &Path) -> Option<Duration> {
    let now = SystemTime::now();
    let mut newest = Duration::MAX;
    let mut waiting = vec![path.to_owned()];
    let mut count = 0;
    while let Some(path) = waiting.pop() {
        count += 1;
        if count > MOST_FILES {
            return None;
        }
        let data = fs::symlink_metadata(&path).ok()?;
        // A file that was unpacked today keeps the old date of its last change.
        for time in [data.modified().ok(), data.created().ok()] {
            // A date in the future is not old.
            newest = newest.min(time.map_or(Duration::MAX, |time| {
                now.duration_since(time).unwrap_or_default()
            }));
        }
        if data.is_dir() {
            for entry in fs::read_dir(&path).ok()? {
                waiting.push(entry.ok()?.path());
            }
        }
    }
    (newest < Duration::MAX).then_some(newest)
}

fn form(kind: fs::FileType) -> Form {
    if kind.is_file() {
        Form::File
    } else if kind.is_dir() {
        Form::Folder
    } else {
        Form::Other
    }
}

/// Finds out which file it is.
#[cfg(unix)]
fn id(path: &Path) -> io::Result<FileId> {
    use std::os::unix::fs::MetadataExt;
    let data = fs::symlink_metadata(path)?;
    Ok(FileId {
        drive: data.dev(),
        number: data.ino(),
        form: form(data.file_type()),
    })
}

/// Finds out which file it is.
#[cfg(windows)]
#[allow(unsafe_code)]
fn id(path: &Path) -> io::Result<FileId> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;

    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        GetFileInformationByHandle,
    };

    // No access is asked for, so this also works for files that are in use. The flags open folders
    // too, and a link instead of its target.
    let file = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
        .open(path)?;
    let kind = file.metadata()?.file_type();
    let mut data = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open until the end of this function, and `data` can be written.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &raw mut data) }?;
    Ok(FileId {
        drive: data.dwVolumeSerialNumber.into(),
        number: u64::from(data.nFileIndexHigh) << 32 | u64::from(data.nFileIndexLow),
        form: form(kind),
    })
}

/// Rust writes real paths on Windows as `\\?\C:\…`.
fn plain_prefix(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
}

#[cfg(unix)]
fn is_mount(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let device = |path: &Path| fs::symlink_metadata(path).ok().map(|it| it.dev());
    device(path) != path.parent().and_then(device)
}

/// A drive that is shown as a folder looks like a link whose target has no folders above it.
#[cfg(windows)]
fn is_mount(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|it| it.file_type().is_symlink())
        && fs::canonicalize(path).map_or(true, |real| real.parent().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_is_empty_and_a_file_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("b"), "").unwrap();
        fs::create_dir(folder.path().join("a")).unwrap();
        let found = look_in(folder.path(), |path| Some(path.into())).unwrap();
        let names: Vec<_> = found.iter().map(|it| (&*it.name, it.is_folder)).collect();
        assert_eq!(names, [("a", true), ("b", false)]);
        assert_eq!(found[0].starts, None);
        assert!(found[1].starts.is_some());
        assert_eq!(look_in(&folder.path().join("no"), |_| None).unwrap(), []);
        assert!(look_in(&folder.path().join("b"), |_| None).is_err());
    }

    #[test]
    fn a_missing_file_has_no_real_place() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(facts(&folder.path().join("no")).real, None);
        fs::write(folder.path().join("yes"), "").unwrap();
        let facts = facts(&folder.path().join("yes"));
        assert!(facts.real.unwrap().ends_with("yes"));
        assert!(!facts.is_mount);
    }

    #[test]
    fn a_file_keeps_its_id_when_it_moves_and_another_has_a_different_one() {
        let folder = tempfile::tempdir().unwrap();
        let path = |name: &str| folder.path().join(name);
        fs::create_dir(path("a")).unwrap();
        let before = facts(&path("a")).id.unwrap();
        assert_eq!(before.form, Form::Folder);
        fs::rename(path("a"), path("b")).unwrap();
        assert_eq!(facts(&path("b")).id, Some(before));
        fs::create_dir(path("a")).unwrap();
        assert_ne!(facts(&path("a")).id, Some(before));
        assert_eq!(facts(&path("c")).id, None);
        assert!(exists(&path("a")).unwrap() && !exists(&path("c")).unwrap());
    }

    #[test]
    fn the_newest_file_in_a_folder_gives_its_age() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("old");
        fs::write(&path, "").unwrap();
        let week = Duration::from_secs(7 * 24 * 60 * 60);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(SystemTime::now() - 2 * week).unwrap();
        // It was made just now, whatever its date says. Not every system knows that, and macOS moves
        // the date of the creation too.
        if !cfg!(target_os = "macos") && fs::metadata(&path).unwrap().created().is_ok() {
            assert!(age(&path).unwrap() < week);
        }
        assert!(age(folder.path()).unwrap() < week);
        assert_eq!(age(&folder.path().join("no")), None);
    }

    #[cfg(unix)]
    #[test]
    fn links_above_are_followed_and_the_last_one_is_not() {
        use std::os::unix::fs::symlink;
        let folder = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(folder.path()).unwrap();
        fs::create_dir(root.join("documents")).unwrap();
        fs::write(root.join("documents/file"), "").unwrap();
        symlink(root.join("documents"), root.join("link")).unwrap();
        let real = |path: &str| facts(&root.join(path)).real.unwrap();
        assert!(real("link/file").ends_with("documents/file"));
        assert!(real("link").ends_with("/link"));
        let found = look_in(&root, |_| None).unwrap();
        assert!(!found.iter().find(|it| it.name == "link").unwrap().is_folder);
    }
}
