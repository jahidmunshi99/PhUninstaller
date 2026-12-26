//! Changes files: the Trash, moves on one drive, and the start of the helper.

use std::ffi::{CStr, CString, c_char, c_void};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use objc2::Message;
use objc2::rc::autoreleasepool;
use objc2_foundation::{NSError, NSFileManager, NSString, NSURL};
use phu_core::actions::HelperEnd;
use phu_core::model::target::{FileId, Form};
use rustix::fs::{CWD, RenameFlags, renameat_with};

use crate::tree;

/// Moves something to the Trash. macOS tells the new place, because it may give a new name.
/// <https://developer.apple.com/documentation/foundation/filemanager/trashitem(at:resultingitemurl:)>
pub fn recycle(path: &Path) -> io::Result<PathBuf> {
    let facts = tree::facts(path);
    let id = facts.id.ok_or(io::ErrorKind::NotFound)?;
    let text = path.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    let result = autoreleasepool(|_| {
        let place = NSString::from_str(text);
        // Said here, because Foundation would look itself and follow a link.
        let url = NSURL::fileURLWithPath_isDirectory(&place, id.form == Form::Folder);
        let mut new = None;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, Some(&mut new))
            .map_err(|error| to_io(&error))?;
        let new = new.and_then(|url| url.path()).map(|path| path.to_string());
        Ok(new.map(PathBuf::from))
    });
    if tree::exists(path)? {
        return Err(result.err().unwrap_or_else(|| io::ErrorKind::Other.into()));
    }
    // The id decides where it is, whatever Foundation says.
    result
        .ok()
        .flatten()
        .filter(|place| tree::facts(place).id == Some(id))
        .or_else(|| find_in_bin(id))
        .ok_or_else(|| io::Error::other("it left its place and is not in the Trash"))
}

/// Finds the error of the system inside the error of Foundation.
fn to_io(error: &NSError) -> io::Error {
    let text = error.localizedDescription().to_string();
    let mut current = Some(error.retain());
    while let Some(error) = current {
        if error.domain().to_string() == "NSPOSIXErrorDomain"
            && let Ok(code) = i32::try_from(error.code())
        {
            return io::Error::new(io::Error::from_raw_os_error(code).kind(), text);
        }
        // "You do not have permission", for writing and for reading.
        if error.domain().to_string() == "NSCocoaErrorDomain" && matches!(error.code(), 513 | 257) {
            return io::Error::new(io::ErrorKind::PermissionDenied, text);
        }
        current = error.underlyingErrors().firstObject();
    }
    io::Error::other(text)
}

/// Looks through the Trash of the user.
pub fn find_in_bin(id: FileId) -> Option<PathBuf> {
    fs::read_dir(dirs::home_dir()?.join(".Trash"))
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .find(|path| tree::facts(path).id == Some(id))
}

/// Moves something on its drive. It never overwrites and never copies.
pub fn relocate(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)?)
}

/// `AuthorizationRef`
type Authorization = *const c_void;

#[allow(unsafe_code)]
#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn AuthorizationCreate(
        rights: *const c_void,
        environment: *const c_void,
        flags: u32,
        authorization: *mut Authorization,
    ) -> i32;
    fn AuthorizationExecuteWithPrivileges(
        authorization: Authorization,
        program: *const c_char,
        flags: u32,
        arguments: *const *const c_char,
        pipe: *mut *mut libc::FILE,
    ) -> i32;
    fn AuthorizationFree(authorization: Authorization, flags: u32) -> i32;
}

/// Starts the helper as root, after macOS asked for a password, and waits for it.
///
/// The function is marked as deprecated since macOS 10.7 and still works. Its replacement,
/// `SMAppService`, needs an Apple Developer ID. Everything else puts a shell in between.
#[allow(unsafe_code)]
pub fn run_helper(program: &Path, request: &Path, hash: &str) -> io::Result<HelperEnd> {
    const CANCELED: i32 = -60006;
    const DESTROY_RIGHTS: u32 = 1 << 3;
    let text = |bytes: &[u8]| CString::new(bytes).map_err(|_| io::ErrorKind::InvalidInput);
    let program = text(program.as_os_str().as_bytes())?;
    let (request, hash) = (
        text(request.as_os_str().as_bytes())?,
        text(hash.as_bytes())?,
    );
    let arguments: [*const c_char; 3] = [request.as_ptr(), hash.as_ptr(), std::ptr::null()];
    let failed = |code: i32| io::Error::other(format!("macOS did not start the helper: {code}"));

    let mut authorization: Authorization = std::ptr::null();
    let mut pipe: *mut libc::FILE = std::ptr::null_mut();
    // SAFETY: all texts and the list live until the end of this function. The list ends with null.
    // The authorization is freed once, and the pipe is read until its end and closed once.
    unsafe {
        let code = AuthorizationCreate(
            std::ptr::null(),
            std::ptr::null(),
            0,
            &raw mut authorization,
        );
        if code != 0 {
            return Err(failed(code));
        }
        let code = AuthorizationExecuteWithPrivileges(
            authorization,
            program.as_ptr(),
            0,
            arguments.as_ptr(),
            &raw mut pipe,
        );
        if code == 0 && !pipe.is_null() {
            // The helper holds the other end until it ends, and writes only problems.
            let mut line = [0 as c_char; 512];
            while !libc::fgets(line.as_mut_ptr(), 512, pipe).is_null() {
                let line = CStr::from_ptr(line.as_ptr()).to_string_lossy();
                tracing::warn!(line = line.trim(), "The helper says");
            }
            libc::fclose(pipe);
        }
        AuthorizationFree(authorization, DESTROY_RIGHTS);
        match code {
            0 => Ok(HelperEnd::Finished),
            CANCELED => Ok(HelperEnd::Declined),
            code => Err(failed(code)),
        }
    }
}
