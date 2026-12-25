//! The changes that a removal makes on the real system.

use std::io;
use std::path::{Path, PathBuf};

use phu_core::actions::{Actions, HelperEnd, KeyCopy, UninstallEnd};
use phu_core::error::{EngineError, ErrorCode};
use phu_core::features::startup::StartupPlace;
use phu_core::model::app::App;
use phu_core::model::target::{FileId, RegistryKey};

#[cfg(target_os = "macos")]
use crate::macos::changes as system;
#[cfg(windows)]
use crate::windows::changes as system;

/// Lets a debug build remove real files.
const ALLOW: &str = "PHU_ALLOW_REAL_REMOVAL";

/// The system this program runs on, for changes.
pub struct Changes;

#[cfg(any(windows, target_os = "macos"))]
impl Actions for Changes {
    fn is_allowed(&self) -> bool {
        !cfg!(debug_assertions) || std::env::var_os(ALLOW).is_some_and(|it| it == "1")
    }

    fn recycle(&self, path: &Path) -> io::Result<PathBuf> {
        system::recycle(path)
    }

    fn find_in_bin(&self, id: FileId, _original: &Path) -> Option<PathBuf> {
        #[cfg(windows)]
        return system::find_in_bin(id, _original);
        #[cfg(not(windows))]
        system::find_in_bin(id)
    }

    fn relocate(&self, from: &Path, to: &Path) -> io::Result<()> {
        system::relocate(from, to)
    }

    fn read_key(&self, key: &RegistryKey) -> io::Result<KeyCopy> {
        #[cfg(windows)]
        return system::read_key(key);
        #[cfg(not(windows))]
        no_registry(key)
    }

    fn delete_key(&self, key: &RegistryKey) -> io::Result<()> {
        #[cfg(windows)]
        return system::delete_key(key);
        #[cfg(not(windows))]
        no_registry(key)
    }

    fn write_key(&self, key: &RegistryKey, copy: &KeyCopy) -> io::Result<()> {
        #[cfg(windows)]
        return system::write_key(key, copy);
        #[cfg(not(windows))]
        {
            let _ = copy;
            no_registry(key)
        }
    }

    fn uninstall(
        &self,
        app: &App,
        is_cancelled: &dyn Fn() -> bool,
        is_gone: &dyn Fn() -> bool,
    ) -> Result<UninstallEnd, EngineError> {
        #[cfg(windows)]
        let result = uninstall(app, is_cancelled, is_gone);
        #[cfg(not(windows))]
        let result = {
            let _ = (app, is_cancelled, is_gone);
            Err(io::Error::from(io::ErrorKind::Unsupported))
        };
        result.map_err(|error| EngineError::new(ErrorCode::UninstallerFailed, error.to_string()))
    }

    fn switch_startup(&self, place: &StartupPlace, is_on: bool) -> io::Result<()> {
        #[cfg(windows)]
        return crate::windows::startup::switch(place, is_on);
        #[cfg(not(windows))]
        crate::macos::system::switch_startup(place, is_on)
    }

    fn admin_folder(&self) -> Option<PathBuf> {
        admin_folder()
    }

    fn run_helper(&self, request: &Path, hash: &str) -> io::Result<HelperEnd> {
        let name = if cfg!(windows) {
            "phu-helper.exe"
        } else {
            "phu-helper"
        };
        let helper = std::env::current_exe()?.with_file_name(name);
        if !helper.is_file() {
            return Err(io::Error::new(io::ErrorKind::NotFound, name));
        }
        #[cfg(windows)]
        return crate::windows::uninstaller::run_helper(&helper, request, hash);
        #[cfg(not(windows))]
        system::run_helper(&helper, request, hash)
    }
}

/// Runs the uninstaller that the list of Windows names.
#[cfg(windows)]
fn uninstall(
    app: &App,
    is_cancelled: &dyn Fn() -> bool,
    is_gone: &dyn Fn() -> bool,
) -> io::Result<UninstallEnd> {
    use phu_core::model::app::AppSource;

    use crate::windows::{entry, uninstaller};

    let missing = || io::Error::from(io::ErrorKind::NotFound);
    let identifier = || app.identifier.as_deref().ok_or_else(missing);
    match app.source {
        AppSource::WindowsStore => {
            uninstaller::remove_package(identifier()?).map(|()| UninstallEnd::Ended)
        }
        // The recorded command sometimes opens the repair window instead.
        AppSource::WindowsMsi | AppSource::WindowsMsi32 => {
            let code = identifier()?;
            if !entry::is_product_code(code) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            uninstaller::run("msiexec.exe", &format!("/x {code}"), is_cancelled, is_gone)
        }
        _ => {
            let command = app.uninstall.as_deref().ok_or_else(missing)?;
            let (program, args) = entry::split_command(command).ok_or_else(missing)?;
            uninstaller::run(program, args, is_cancelled, is_gone)
        }
    }
}

#[cfg(target_os = "macos")]
fn no_registry<T>(_key: &RegistryKey) -> io::Result<T> {
    Err(io::ErrorKind::Unsupported.into())
}

/// The folder that only the helper can write to.
pub fn admin_folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::FOLDERID_ProgramData;
        let data = crate::windows::shared::known_folder(&FOLDERID_ProgramData)?;
        Some(Path::new(&data).join("PhUninstaller"))
    }
    #[cfg(target_os = "macos")]
    return Some("/Library/Application Support/PhUninstaller".into());
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

/// Makes the folders of the helper, which must be running with administrator rights, and checks
/// that nobody else can write to them.
///
/// # Errors
///
/// If they are not safe. Then the helper must not go on.
pub fn make_admin_folders() -> io::Result<PathBuf> {
    use phu_core::elevated::{ANSWERS, QUARANTINE};
    let folder = admin_folder().ok_or(io::ErrorKind::Unsupported)?;
    for (path, is_secret) in [
        (folder.clone(), false),
        (folder.join(QUARANTINE), true),
        (folder.join(ANSWERS), false),
    ] {
        #[cfg(windows)]
        system::make_admin_folder(&path, is_secret)?;
        #[cfg(not(windows))]
        make_admin_folder(&path, is_secret)?;
    }
    Ok(folder)
}

#[cfg(unix)]
fn make_admin_folder(folder: &Path, is_secret: bool) -> io::Result<()> {
    use std::fs;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let mode = if is_secret { 0o700 } else { 0o755 };
    match fs::DirBuilder::new().mode(mode).create(folder) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        made => made?,
    }
    let data = fs::symlink_metadata(folder)?;
    // Mine means root's, because the helper runs as root. Others may not write.
    let is_mine = data.uid() == 0 && data.mode() & 0o022 == 0;
    if data.is_dir() && is_mine {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "somebody else made the folder of the helper",
        ))
    }
}

/// Linux follows in Phase 8.
#[cfg(not(any(windows, target_os = "macos")))]
impl Actions for Changes {
    fn is_allowed(&self) -> bool {
        false
    }

    fn recycle(&self, _path: &Path) -> io::Result<PathBuf> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn find_in_bin(&self, _id: FileId, _original: &Path) -> Option<PathBuf> {
        None
    }

    fn relocate(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn read_key(&self, _key: &RegistryKey) -> io::Result<KeyCopy> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn delete_key(&self, _key: &RegistryKey) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn write_key(&self, _key: &RegistryKey, _copy: &KeyCopy) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn uninstall(
        &self,
        _app: &App,
        _is_cancelled: &dyn Fn() -> bool,
        _is_gone: &dyn Fn() -> bool,
    ) -> Result<UninstallEnd, EngineError> {
        Err(EngineError::new(ErrorCode::UninstallerFailed, ALLOW))
    }

    fn switch_startup(&self, _place: &StartupPlace, _is_on: bool) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    fn admin_folder(&self) -> Option<PathBuf> {
        admin_folder()
    }

    fn run_helper(&self, _request: &Path, _hash: &str) -> io::Result<HelperEnd> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Real moves in a temporary folder. The bins are those of the user, so these tests run only when
/// asked for, on the machines of the CI.
#[cfg(all(test, any(windows, target_os = "macos")))]
mod tests {
    use std::fs;

    use super::*;
    use crate::tree;

    fn is_wanted() -> bool {
        std::env::var_os("PHU_SYSTEM_TESTS").is_some_and(|it| it == "1")
    }

    #[test]
    fn a_folder_goes_to_the_bin_and_comes_back_unchanged() {
        if !is_wanted() {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        for name in ["Plain", "With ' quote & উদাহরণ 🗑", "a.txt"] {
            let path = folder.path().join(name);
            let inner = if name == "a.txt" {
                path.clone()
            } else {
                fs::create_dir_all(path.join("inner/deep")).unwrap();
                path.join("inner/deep/file")
            };
            fs::write(&inner, name).unwrap();
            let time = fs::metadata(&inner).unwrap().modified().unwrap();
            let id = tree::facts(&path).id;

            let place = Changes.recycle(&path).unwrap();
            assert!(!tree::exists(&path).unwrap(), "{name}");
            assert_eq!(tree::facts(&place).id, id, "{name}");
            assert_eq!(Changes.find_in_bin(id.unwrap(), &path), Some(place.clone()));

            // Something new is at the old place.
            fs::write(&path, "new").unwrap();
            let error = Changes.relocate(&place, &path).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists, "{name}");
            assert_eq!(fs::read_to_string(&path).unwrap(), "new");
            fs::remove_file(&path).unwrap();

            Changes.relocate(&place, &path).unwrap();
            assert!(!tree::exists(&place).unwrap());
            assert_eq!(fs::read_to_string(&inner).unwrap(), name);
            assert_eq!(fs::metadata(&inner).unwrap().modified().unwrap(), time);
        }
    }

    #[test]
    fn a_link_goes_to_the_bin_and_its_target_stays() {
        if !is_wanted() {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let (target, link) = (folder.path().join("target"), folder.path().join("link"));
        fs::create_dir(&target).unwrap();
        fs::write(target.join("file"), "important").unwrap();
        #[cfg(windows)]
        assert!(
            // A junction, which needs no special right.
            std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([&link, &target])
                .status()
                .unwrap()
                .success()
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let place = Changes.recycle(&link).unwrap();
        assert!(!tree::exists(&link).unwrap());
        assert_eq!(
            fs::read_to_string(target.join("file")).unwrap(),
            "important"
        );
        Changes.relocate(&place, &link).unwrap();
        assert_eq!(fs::read_to_string(link.join("file")).unwrap(), "important");
    }

    #[cfg(windows)]
    #[test]
    fn a_file_in_use_stays() {
        use std::os::windows::fs::OpenOptionsExt;
        if !is_wanted() {
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Busy");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("file"), "open").unwrap();
        let open = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path.join("file"))
            .unwrap();
        let error = Changes.recycle(&path).unwrap_err();
        println!("in use: {error:?}");
        assert!(tree::exists(&path.join("file")).unwrap());
        drop(open);
        assert_eq!(fs::read_to_string(path.join("file")).unwrap(), "open");
    }

    /// Works in a key of its own, which is not there on any computer.
    #[cfg(windows)]
    #[test]
    fn a_registry_key_comes_back_with_every_kind_of_value() {
        use phu_core::actions::ValueCopy;
        use phu_core::model::target::Hive;
        if !is_wanted() {
            return;
        }
        for (hive, is_32_bit) in [
            (Hive::CurrentUser, false),
            (Hive::AllUsers, false),
            (Hive::AllUsers, true),
        ] {
            let key = RegistryKey {
                hive,
                is_32_bit,
                path: format!(r"SOFTWARE\PhUninstaller-Test-{}", std::process::id()),
            };
            // Every kind that Windows knows, also with bytes that do not fit the kind. Only a text
            // needs its zero at the end, because Windows adds it.
            let values = (0..12).map(|kind| ValueCopy {
                name: format!("value {kind}"),
                kind,
                data: if matches!(kind, 1 | 2 | 7) {
                    "YQAAAA==".into()
                } else {
                    "AAEC/w==".into()
                },
            });
            let default = ValueCopy {
                name: String::new(),
                kind: 1,
                data: "YQAAAA==".into(),
            };
            let mut inner = KeyCopy::default();
            inner.values.push(default);
            let copy = KeyCopy {
                values: values.collect(),
                keys: vec![
                    // In the order in which Windows lists them.
                    ("empty".into(), KeyCopy::default()),
                    ("উদাহরণ".into(), inner),
                ],
            };
            Changes.write_key(&key, &copy).unwrap();
            let read = Changes.read_key(&key).unwrap();
            assert_eq!(read, copy);
            let error = Changes.write_key(&key, &KeyCopy::default()).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(Changes.read_key(&key).unwrap(), copy);
            Changes.delete_key(&key).unwrap();
            assert!(Changes.read_key(&key).is_err());
            Changes.write_key(&key, &read).unwrap();
            assert_eq!(Changes.read_key(&key).unwrap(), copy);
            Changes.delete_key(&key).unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn an_uninstaller_is_waited_for_with_all_its_children() {
        use std::time::Instant;

        use crate::windows::uninstaller;
        if !is_wanted() {
            return;
        }
        // Like many real ones: it starts another program and ends at once.
        let command = "/c start /b cmd /c ping -n 4 127.0.0.1 >nul";
        let start = Instant::now();
        let end = uninstaller::run("cmd.exe", command, &|| false, &|| false).unwrap();
        assert_eq!(end, UninstallEnd::Ended);
        assert!(start.elapsed().as_secs() >= 2, "{:?}", start.elapsed());
        let end = uninstaller::run("cmd.exe", "/c exit 5", &|| false, &|| false).unwrap();
        assert_eq!(end, UninstallEnd::Refused);
        assert!(uninstaller::run(r"C:\no\such.exe", "", &|| false, &|| false).is_err());
        assert!(uninstaller::run(r"C:\no\such.bat", "", &|| false, &|| false).is_err());
    }
}
