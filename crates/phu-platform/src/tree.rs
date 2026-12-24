//! Lists folders and finds out facts about files, in the same way on every system.
#![cfg_attr(
    not(any(windows, target_os = "macos")),
    allow(dead_code, reason = "used on Windows and macOS")
)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use phu_core::model::target::Target;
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
    let real = || {
        let folder = fs::canonicalize(path.parent()?).ok()?;
        fs::symlink_metadata(path).ok()?;
        let real = folder.join(path.file_name()?);
        Some(plain_prefix(real.to_str()?))
    };
    Facts {
        real: real(),
        is_mount: is_mount(path),
        is_remote: false,
    }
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
