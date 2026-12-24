//! Folders that never belong to one app alone.

/// The folders of Windows and of the user, prepared for comparing.
#[derive(Debug, Clone)]
pub struct SharedFolders {
    /// Folders in which apps have folders of their own.
    parents: Vec<String>,
    /// The folder of Windows. Everything in it is shared.
    windows: Option<String>,
}

impl SharedFolders {
    /// Uses the given folders.
    pub fn new(parents: impl IntoIterator<Item = String>, windows: Option<String>) -> Self {
        Self {
            parents: parents.into_iter().map(|path| comparable(&path)).collect(),
            windows: windows.map(|path| comparable(&path)),
        }
    }

    /// Asks Windows for its folders, which can be on any drive.
    #[cfg(windows)]
    pub fn of_this_computer() -> Self {
        use windows::Win32::UI::Shell::{
            FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads,
            FOLDERID_LocalAppData, FOLDERID_LocalAppDataLow, FOLDERID_Profile,
            FOLDERID_ProgramData, FOLDERID_ProgramFiles, FOLDERID_ProgramFilesCommon,
            FOLDERID_ProgramFilesCommonX86, FOLDERID_ProgramFilesX86, FOLDERID_Programs,
            FOLDERID_PublicDesktop, FOLDERID_RoamingAppData, FOLDERID_UserProgramFiles,
            FOLDERID_UserProgramFilesCommon, FOLDERID_Windows,
        };
        let mut parents: Vec<String> = [
            &FOLDERID_ProgramFiles,
            &FOLDERID_ProgramFilesX86,
            &FOLDERID_ProgramFilesCommon,
            &FOLDERID_ProgramFilesCommonX86,
            &FOLDERID_ProgramData,
            &FOLDERID_Profile,
            &FOLDERID_RoamingAppData,
            &FOLDERID_LocalAppData,
            &FOLDERID_LocalAppDataLow,
            &FOLDERID_UserProgramFiles,
            &FOLDERID_UserProgramFilesCommon,
            &FOLDERID_Programs,
            &FOLDERID_CommonPrograms,
            &FOLDERID_Desktop,
            &FOLDERID_PublicDesktop,
            &FOLDERID_Documents,
            &FOLDERID_Downloads,
        ]
        .into_iter()
        .filter_map(known_folder)
        .collect();
        // Installers keep a copy of themselves here, for many apps in one folder.
        if let Some(data) = known_folder(&FOLDERID_ProgramData) {
            parents.push(format!("{data}\\Package Cache"));
        }
        Self::new(parents, known_folder(&FOLDERID_Windows))
    }

    /// Tells if a folder is shared: one of the known folders, a folder above one, the root of a
    /// drive, or anything of Windows itself.
    pub fn contains(&self, folder: &str) -> bool {
        let folder = comparable(folder);
        // "c:" is a drive, and a path without any "\" is not a whole path.
        if !folder.trim_start_matches('\\').contains('\\') {
            return true;
        }
        let is_windows = |windows: &String| folder == *windows || is_inside(&folder, windows);
        self.windows.as_ref().is_some_and(is_windows)
            || self
                .parents
                .iter()
                .any(|known| folder == *known || is_inside(known, &folder))
    }
}

/// Asks Windows for one of its folders.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn known_folder(id: &windows::core::GUID) -> Option<String> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    // SAFETY: the id is a constant of Windows. The text is copied and then given back once, as the
    // function asks for.
    unsafe {
        let text = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast()));
        copy
    }
}

fn is_inside(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('\\'))
}

/// Windows does not tell capital and small letters apart, nor the two kinds of slashes.
fn comparable(path: &str) -> String {
    let path = path.replace('/', "\\").to_lowercase();
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    path.trim_end_matches('\\').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_folders_and_everything_above_them_are_shared() {
        let shared = SharedFolders::new(
            [
                r"C:\Program Files".into(),
                r"C:\Users\Sam\AppData\Local\Programs".into(),
            ],
            Some(r"C:\Windows".into()),
        );
        for folder in [
            r"C:\",
            "c:",
            r"D:\",
            "",
            "relative",
            r"C:\Program Files",
            r"c:/program files/",
            r"\\?\C:\Program Files",
            r"C:\Users",
            r"C:\Users\Sam",
            r"C:\Users\Sam\AppData\Local",
            r"C:\Windows",
            r"C:\WINDOWS\System32",
        ] {
            assert!(shared.contains(folder), "{folder} is shared");
        }
        for folder in [
            r"C:\Program Files\Example",
            r"C:\Program Files (x86)\Example",
            r"C:\Users\Sam\AppData\Local\Programs\Example\",
            r"C:\Windows Tools\Example",
            r"D:\Games\Example",
            r"D:\Example",
        ] {
            assert!(!shared.contains(folder), "{folder} belongs to one app");
        }
    }
}
