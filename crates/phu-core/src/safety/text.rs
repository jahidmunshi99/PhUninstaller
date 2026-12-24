//! Compares paths as text, so that the rules for Windows can be tested on every system.

use unicode_normalization::UnicodeNormalization;

/// How a system writes its paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// `C:\folder\file`
    Windows,
    /// `/folder/file`
    Unix,
}

impl Style {
    /// The sign between folders.
    pub fn separator(self) -> char {
        match self {
            Self::Windows => '\\',
            Self::Unix => '/',
        }
    }
}

/// Text in one Unicode form and without capital letters.
pub fn folded(text: &str) -> String {
    text.nfc()
        .collect::<String>()
        .to_lowercase()
        .nfc()
        .collect()
}

/// A path in the form that is compared. Capital letters count nowhere, because on macOS they
/// usually do not, and being too careful costs nothing.
pub fn comparable(path: &str, style: Style) -> String {
    let mut path = folded(path);
    if style == Style::Windows {
        path = path.replace('/', "\\");
        if let Some(rest) = path.strip_prefix(r"\\?\unc\") {
            path = format!(r"\\{rest}");
        } else if let Some(rest) = path.strip_prefix(r"\\?\") {
            path = rest.into();
        }
    }
    path.trim_end_matches(style.separator()).into()
}

/// Tells if a path is somewhere inside a folder. Both must be comparable.
pub fn is_inside(path: &str, folder: &str, style: Style) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with(style.separator()))
}

/// The same, or inside.
pub fn is_within(path: &str, folder: &str, style: Style) -> bool {
    path == folder || is_inside(path, folder, style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn different_ways_to_write_a_path_are_the_same() {
        for path in [
            r"C:\Program Files\A",
            "c:/program files/a/",
            r"\\?\C:\PROGRAM FILES\A",
        ] {
            assert_eq!(comparable(path, Style::Windows), r"c:\program files\a");
        }
        assert_eq!(comparable(r"\\?\UNC\nas\x", Style::Windows), r"\\nas\x");
        // An "é" can be one sign or two.
        assert_eq!(
            comparable("/Caf\u{e9}", Style::Unix),
            comparable("/Cafe\u{301}/", Style::Unix)
        );
    }

    #[test]
    fn a_similar_name_is_not_inside() {
        assert!(is_inside("/a/b", "/a", Style::Unix));
        assert!(!is_inside("/ab", "/a", Style::Unix));
        assert!(!is_inside("/a", "/a", Style::Unix));
    }
}
