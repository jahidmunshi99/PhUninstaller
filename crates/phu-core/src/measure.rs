//! Measuring folders.

use std::path::Path;

use walkdir::WalkDir;

use crate::model::size::Size;

/// Adds up all files in a folder, or takes the size of one file. Links are not followed, so nothing
/// outside is counted. Returns `None` if `is_cancelled` said so.
pub fn measure(path: &Path, is_cancelled: impl Fn() -> bool) -> Option<Size> {
    let (mut bytes, mut read, mut failed) = (0_u64, 0_u64, 0_u64);
    for entry in WalkDir::new(path)
        .follow_links(false)
        .follow_root_links(false)
    {
        if is_cancelled() {
            return None;
        }
        // The size of a folder's own entry is left out; file managers do the same.
        match entry.and_then(|entry| entry.metadata()) {
            Ok(data) if data.is_file() => {
                bytes = bytes.saturating_add(data.len());
                read += 1;
            }
            Ok(_) => read += 1,
            Err(_) => failed += 1,
        }
    }
    Some(match (read, failed) {
        (0, _) => Size::Unknown,
        // Only the folder itself was seen, and nothing in it.
        (1, 1..) if bytes == 0 => Size::Unknown,
        (_, 0) => Size::Known { bytes },
        _ => Size::Partial { bytes },
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn all_files_are_counted_and_an_empty_folder_is_zero() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(
            measure(folder.path(), || false),
            Some(Size::Known { bytes: 0 })
        );
        fs::create_dir(folder.path().join("inner")).unwrap();
        fs::write(folder.path().join("a"), [0; 10]).unwrap();
        fs::write(folder.path().join("inner/b"), [0; 5]).unwrap();
        assert_eq!(
            measure(folder.path(), || false),
            Some(Size::Known { bytes: 15 })
        );
        assert_eq!(
            measure(&folder.path().join("a"), || false),
            Some(Size::Known { bytes: 10 })
        );
    }

    #[test]
    fn a_missing_folder_is_unknown_and_not_zero() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(
            measure(&folder.path().join("gone"), || false),
            Some(Size::Unknown)
        );
    }

    #[test]
    fn it_stops_when_cancelled() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(measure(folder.path(), || true), None);
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        let folder = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("big"), [0; 10_000]).unwrap();
        std::os::unix::fs::symlink(outside.path(), folder.path().join("link")).unwrap();
        // A link has a length of its own, but it is not a file.
        assert_eq!(
            measure(folder.path(), || false),
            Some(Size::Known { bytes: 0 })
        );
    }
}
