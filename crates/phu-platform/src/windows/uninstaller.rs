//! Runs the app's own uninstaller, and the helper.
#![allow(unsafe_code)]

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use phu_core::actions::{HelperEnd, UninstallEnd};
use windows::Management::Deployment::PackageManager;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, GetProcessId, INFINITE, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

use super::store::join_apartment;
use crate::running::Family;

const LOOK_EVERY_MS: u32 = 250;
/// How long the app must be out of the list before PhUninstaller stops waiting for windows that
/// the uninstaller left open, such as a web page.
const GONE_FOR: Duration = Duration::from_secs(10);
/// Asking Windows for its apps is much slower than asking for a process.
const ASK_EVERY: Duration = Duration::from_secs(3);

/// A program that was started.
struct Process(HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Starts a program directly, without a shell that would read its arguments. Windows asks for
/// administrator rights if the program needs them, or always with `as_admin`.
fn start(program: &Path, args: &str, as_admin: bool) -> io::Result<Process> {
    let (file, args) = (HSTRING::from(program.as_os_str()), HSTRING::from(args));
    // Not the folder of the program, which could not be removed then.
    let folder = HSTRING::from(system_folder()?.as_os_str());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Without `NO_UI` Windows shows its own error window and waits for a click. The question
        // for administrator rights is still shown.
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: if as_admin {
            w!("runas")
        } else {
            PCWSTR::null()
        },
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        lpDirectory: PCWSTR(folder.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: all texts live until the call ends, and the size is right.
    unsafe { ShellExecuteExW(&raw mut info) }.map_err(|_| io::Error::last_os_error())?;
    if info.hProcess.is_invalid() {
        return Err(io::Error::other("Windows started no process"));
    }
    Ok(Process(info.hProcess))
}

fn system_folder() -> io::Result<PathBuf> {
    let windows = super::shared::known_folder(&windows::Win32::UI::Shell::FOLDERID_System);
    windows
        .map(PathBuf::from)
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}

fn is_declined(error: &io::Error) -> bool {
    error.raw_os_error() == i32::try_from(ERROR_CANCELLED.0).ok()
}

/// Runs an uninstaller and waits for it and for everything that it started. Many copy themselves
/// to another folder, start the copy and end at once.
pub fn run(
    program: &str,
    args: &str,
    is_cancelled: &dyn Fn() -> bool,
    is_gone: &dyn Fn() -> bool,
) -> io::Result<UninstallEnd> {
    // Only a program of Windows is named without its folder, and only there it is looked for.
    let program = if program.contains('\\') {
        PathBuf::from(program)
    } else {
        system_folder()?.join(program).with_extension("exe")
    };
    let is_program = program
        .extension()
        .is_some_and(|end| end.eq_ignore_ascii_case("exe"));
    if !program.is_absolute() || !is_program {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the uninstaller is not a program",
        ));
    }
    let process = match start(&program, args, false) {
        Err(error) if is_declined(&error) => return Ok(UninstallEnd::Refused),
        process => process?,
    };
    // SAFETY: the handle is open.
    let mut family = Family::new(unsafe { GetProcessId(process.0) });
    let mut has_ended = false;
    let (mut asked, mut gone_since) = (Instant::now(), None);
    loop {
        // SAFETY: the handle is open. Without a process this is only a pause.
        has_ended |= unsafe { WaitForSingleObject(process.0, LOOK_EVERY_MS) } != WAIT_TIMEOUT;
        if has_ended {
            std::thread::sleep(Duration::from_millis(LOOK_EVERY_MS.into()));
        }
        if is_cancelled() {
            return Ok(UninstallEnd::Cancelled);
        }
        let is_alone = !family.has_others();
        if has_ended && is_alone {
            break;
        }
        if has_ended && asked.elapsed() >= ASK_EVERY {
            if !is_gone() {
                gone_since = None;
            } else if gone_since.get_or_insert_with(Instant::now).elapsed() >= GONE_FOR {
                break;
            }
            asked = Instant::now();
        }
    }
    let mut code = 0;
    // SAFETY: the handle is open and the number can be written.
    unsafe { GetExitCodeProcess(process.0, &raw mut code) }?;
    tracing::info!(code, "The uninstaller ended");
    // Windows Installer: a restart is needed, or was started.
    Ok(if matches!(code, 0 | 3010 | 1641) {
        UninstallEnd::Ended
    } else {
        UninstallEnd::Refused
    })
}

/// Lets Windows remove a package.
pub fn remove_package(full_name: &str) -> io::Result<()> {
    join_apartment();
    let result = PackageManager::new()?
        .RemovePackageAsync(&full_name.into())?
        .join()?;
    let code = result.ExtendedErrorCode()?;
    code.ok().map_err(|_| {
        let text = result.ErrorText().unwrap_or_default();
        io::Error::other(text.to_string_lossy())
    })
}

/// Starts the helper with administrator rights.
pub fn run_helper(program: &Path, request: &Path, hash: &str) -> io::Result<HelperEnd> {
    // A file name cannot hold a quote, and the hash holds only digits and letters.
    let request = request.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    if request.contains('"') || !hash.bytes().all(|sign| sign.is_ascii_alphanumeric()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    debug_assert_eq!(program.extension(), Some(OsStr::new("exe")));
    let process = match start(program, &format!("\"{request}\" {hash}"), true) {
        Err(error) if is_declined(&error) => return Ok(HelperEnd::Declined),
        process => process?,
    };
    // SAFETY: the handle is open until the end of this function.
    unsafe { WaitForSingleObject(process.0, INFINITE) };
    Ok(HelperEnd::Finished)
}
