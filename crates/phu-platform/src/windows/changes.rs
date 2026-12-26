//! Changes files and the registry: the Recycle Bin, moves on one drive, and the folder of the
//! helper.
#![allow(unsafe_code)]

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use phu_core::actions::{KeyCopy, ValueCopy};
use phu_core::model::target::{FileId, Hive, RegistryKey};
use windows::Win32::Foundation::{HLOCAL, LocalFree, RPC_E_CHANGED_MODE};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows::Win32::Security::{
    IsWellKnownSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES,
    WinBuiltinAdministratorsSid, WinLocalSystemSid,
};
use windows::Win32::Storage::FileSystem::{CreateDirectoryW, MOVE_FILE_FLAGS, MoveFileExW};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::{
    BHID_Transfer, COPYENGINE_E_ACCESS_DENIED_SRC, COPYENGINE_E_RECYCLE_BIN_NOT_FOUND,
    COPYENGINE_E_RECYCLE_FORCE_NUKE, COPYENGINE_E_RECYCLE_PATH_TOO_LONG,
    COPYENGINE_E_RECYCLE_SIZE_TOO_BIG, COPYENGINE_E_REQUIRES_ELEVATION,
    COPYENGINE_E_SHARING_VIOLATION_SRC, FOLDERID_RecycleBinFolder, IShellItem, ITransferSource,
    KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderItem, SIGDN_FILESYSPATH,
    TSF_NORMAL,
};
use windows::core::{HRESULT, HSTRING, PCWSTR};
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ALL_ACCESS, KEY_READ, KEY_WOW64_32KEY,
    KEY_WOW64_64KEY, RegType,
};
use winreg::{RegKey, RegValue};

use crate::tree;

/// Lets a thread use the Shell, until it is dropped.
struct Apartment(bool);

impl Apartment {
    fn enter() -> io::Result<Self> {
        // SAFETY: every success is paired with one `CoUninitialize` on the same thread, because
        // the value never leaves the function that made it.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // The thread already has the other kind, which works too.
        if result == RPC_E_CHANGED_MODE {
            return Ok(Self(false));
        }
        result.ok()?;
        Ok(Self(true))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: see `enter`.
            unsafe { CoUninitialize() };
        }
    }
}

/// Moves something to the Recycle Bin. `RecycleItem` is used and not `IFileOperation`, because
/// the latter can delete for good what the bin cannot take. The way was learned from the crate
/// `trash` 5.4.2, see `THIRD_PARTY_NOTICES.md`.
pub fn recycle(path: &Path) -> io::Result<PathBuf> {
    let id = tree::facts(path).id.ok_or(io::ErrorKind::NotFound)?;
    let result = Apartment::enter().and_then(|_apartment| ask_shell(path));
    if tree::exists(path)? {
        return Err(result.err().unwrap_or_else(|| io::ErrorKind::Other.into()));
    }
    // The id decides where it is, whatever the Shell says.
    result
        .ok()
        .filter(|place| tree::facts(place).id == Some(id))
        .or_else(|| find_in_bin(id, path))
        .ok_or_else(|| io::Error::other("it left its place and is not in the Recycle Bin"))
}

fn ask_shell(path: &Path) -> io::Result<PathBuf> {
    let name = HSTRING::from(path.as_os_str());
    let shell = || -> windows::core::Result<PathBuf> {
        // SAFETY: the texts and items live until the calls end, and the text from the Shell is
        // copied. It is small and freed below.
        unsafe {
            let bin: IShellItem =
                SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
            let item: IShellItem = SHCreateItemFromParsingName(&name, None)?;
            let source: ITransferSource = item.GetParent()?.BindToHandler(None, &BHID_Transfer)?;
            let moved = source.RecycleItem(&item, &bin, TSF_NORMAL.0 as u32)?;
            let text = moved.GetDisplayName(SIGDN_FILESYSPATH)?;
            let place = PathBuf::from(HSTRING::from_wide(text.as_wide()).to_os_string());
            windows::Win32::System::Com::CoTaskMemFree(Some(text.0.cast()));
            Ok(place)
        }
    };
    shell().map_err(|error| io::Error::new(kind(error.code()), error))
}

fn kind(code: HRESULT) -> io::ErrorKind {
    match code {
        COPYENGINE_E_SHARING_VIOLATION_SRC => io::ErrorKind::ResourceBusy,
        COPYENGINE_E_ACCESS_DENIED_SRC | COPYENGINE_E_REQUIRES_ELEVATION => {
            io::ErrorKind::PermissionDenied
        }
        COPYENGINE_E_RECYCLE_SIZE_TOO_BIG => io::ErrorKind::FileTooLarge,
        COPYENGINE_E_RECYCLE_FORCE_NUKE
        | COPYENGINE_E_RECYCLE_BIN_NOT_FOUND
        | COPYENGINE_E_RECYCLE_PATH_TOO_LONG => io::ErrorKind::Unsupported,
        other => busy_or(io::Error::from_raw_os_error(other.0 & 0xFFFF)).kind(),
    }
}

/// Rust has no kind for "another program uses it" on Windows.
fn busy_or(error: io::Error) -> io::Error {
    const SHARING_VIOLATION: i32 = 32;
    const LOCK_VIOLATION: i32 = 33;
    match error.raw_os_error() {
        Some(SHARING_VIOLATION | LOCK_VIOLATION) => {
            io::Error::new(io::ErrorKind::ResourceBusy, error)
        }
        _ => error,
    }
}

/// Looks through the Recycle Bin of the drive. The user can only read their own part of it.
pub fn find_in_bin(id: FileId, original: &Path) -> Option<PathBuf> {
    let drive = original.ancestors().last()?;
    fs::read_dir(drive.join("$Recycle.Bin"))
        .ok()?
        .filter_map(|part| fs::read_dir(part.ok()?.path()).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .find(|path| tree::facts(path).id == Some(id))
}

/// Moves something on its drive. It never overwrites and never copies.
pub fn relocate(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let (old, new) = (long(from), long(to));
    // SAFETY: both texts end with a zero and live until the call ends.
    unsafe {
        MoveFileExW(
            PCWSTR(old.as_ptr()),
            PCWSTR(new.as_ptr()),
            MOVE_FILE_FLAGS(0),
        )
    }
    .map_err(|_| busy_or(io::Error::last_os_error()))?;
    forget_in_bin(from);
    Ok(())
}

/// The bin keeps the old place of `$R123` in a small file `$I123`. Without it Explorer would still
/// show an item that is not there any more.
fn forget_in_bin(from: &Path) {
    let name = from.file_name().and_then(OsStr::to_str);
    let is_in_bin = from
        .components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("$Recycle.Bin"));
    if let Some(rest) = name.and_then(|name| name.strip_prefix("$R"))
        && is_in_bin
    {
        let _ = fs::remove_file(from.with_file_name(format!("$I{rest}")));
    }
}

/// A path that may be longer than 260 characters.
fn long(path: &Path) -> Vec<u16> {
    let text = path.as_os_str();
    let is_plain = text.as_encoded_bytes().get(1..3) == Some(br":\");
    let start = if is_plain { r"\\?\" } else { "" };
    OsStr::new(start)
        .encode_wide()
        .chain(text.encode_wide())
        .chain([0])
        .collect()
}

fn view(key: &RegistryKey) -> u32 {
    if key.is_32_bit {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    }
}

fn hive(key: &RegistryKey) -> RegKey {
    RegKey::predef(match key.hive {
        Hive::CurrentUser => HKEY_CURRENT_USER,
        Hive::AllUsers => HKEY_LOCAL_MACHINE,
    })
}

/// Copies a key with everything in it.
pub fn read_key(key: &RegistryKey) -> io::Result<KeyCopy> {
    copy(
        &hive(key).open_subkey_with_flags(&key.path, KEY_READ | view(key))?,
        view(key),
    )
}

fn copy(key: &RegKey, view: u32) -> io::Result<KeyCopy> {
    // A name that is not valid text would come back as another name.
    let checked = |name: String| {
        if name.contains(char::REPLACEMENT_CHARACTER) {
            Err(io::Error::from(io::ErrorKind::InvalidData))
        } else {
            Ok(name)
        }
    };
    let mut result = KeyCopy::default();
    for value in key.enum_values() {
        let (name, value) = value?;
        result.values.push(ValueCopy {
            name: checked(name)?,
            kind: value.vtype as u32,
            data: BASE64_STANDARD.encode(&value.bytes),
        });
    }
    for name in key.enum_keys() {
        let name = checked(name?)?;
        let inner = copy(&key.open_subkey_with_flags(&name, KEY_READ | view)?, view)?;
        result.keys.push((name, inner));
    }
    Ok(result)
}

/// Deletes a key. First it asks for the right to delete every part, so that it does not stop in
/// the middle.
pub fn delete_key(key: &RegistryKey) -> io::Result<()> {
    fn may_delete(key: &RegKey, view: u32) -> io::Result<()> {
        for name in key.enum_keys() {
            may_delete(
                &key.open_subkey_with_flags(name?, KEY_ALL_ACCESS | view)?,
                view,
            )?;
        }
        Ok(())
    }
    let (hive, view) = (hive(key), view(key));
    let open = hive.open_subkey_with_flags(&key.path, KEY_ALL_ACCESS | view)?;
    may_delete(&open, view)?;
    open.delete_subkey_all("")?;
    drop(open);
    hive.delete_subkey_with_flags(&key.path, view)
}

/// Writes a key from its copy, and takes it away again if that fails.
pub fn write_key(key: &RegistryKey, copy: &KeyCopy) -> io::Result<()> {
    fn fill(key: &RegKey, copy: &KeyCopy, view: u32) -> io::Result<()> {
        let invalid = || io::Error::from(io::ErrorKind::InvalidData);
        for value in &copy.values {
            let bytes = BASE64_STANDARD.decode(&value.data).map_err(|_| invalid())?;
            let kind = KINDS
                .iter()
                .find(|kind| (*kind).clone() as u32 == value.kind)
                .ok_or_else(invalid)?;
            key.set_raw_value(
                &value.name,
                &RegValue {
                    bytes: bytes.into(),
                    vtype: kind.clone(),
                },
            )?;
        }
        for (name, inner) in &copy.keys {
            fill(
                &key.create_subkey_with_flags(name, KEY_ALL_ACCESS | view)?.0,
                inner,
                view,
            )?;
        }
        Ok(())
    }
    let (hive, view) = (hive(key), view(key));
    if hive
        .open_subkey_with_flags(&key.path, KEY_READ | view)
        .is_ok()
    {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let (new, _) = hive.create_subkey_with_flags(&key.path, KEY_ALL_ACCESS | view)?;
    fill(&new, copy, view).inspect_err(|_| {
        // The copy is still there, so a key that is only half there helps nobody.
        let _ = delete_key(key);
    })
}

const KINDS: [RegType; 12] = [
    RegType::REG_NONE,
    RegType::REG_SZ,
    RegType::REG_EXPAND_SZ,
    RegType::REG_BINARY,
    RegType::REG_DWORD,
    RegType::REG_DWORD_BIG_ENDIAN,
    RegType::REG_LINK,
    RegType::REG_MULTI_SZ,
    RegType::REG_RESOURCE_LIST,
    RegType::REG_FULL_RESOURCE_DESCRIPTOR,
    RegType::REG_RESOURCE_REQUIREMENTS_LIST,
    RegType::REG_QWORD,
];

/// Makes a folder that only administrators can write to. `is_secret` also hides it from others. A
/// folder that is there already must belong to the administrators, because everybody can make
/// folders in `ProgramData`.
pub fn make_admin_folder(folder: &Path, is_secret: bool) -> io::Result<()> {
    // Owner: administrators. Full access for the system and administrators, reading for users.
    const SECRET: &str = "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";
    const READABLE: &str = "O:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";
    let rights = HSTRING::from(if is_secret { SECRET } else { READABLE });
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    let name = HSTRING::from(folder.as_os_str());
    // SAFETY: the texts live until the calls end. Windows makes the descriptor, and it is given
    // back once after its last use.
    let made = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &rights,
            SDDL_REVISION_1,
            &raw mut descriptor,
            None,
        )?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        };
        let made = CreateDirectoryW(&name, Some(&raw const attributes));
        let made = made.map_err(|_| io::Error::last_os_error());
        LocalFree(Some(HLOCAL(descriptor.0)));
        made
    };
    match made {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        made => return made,
    }
    if fs::symlink_metadata(folder)?.is_dir() && belongs_to_admins(&name)? {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "somebody else made the folder of the helper",
        ))
    }
}

fn belongs_to_admins(name: &HSTRING) -> io::Result<bool> {
    let (mut owner, mut descriptor) = (PSID::default(), PSECURITY_DESCRIPTOR::default());
    // SAFETY: `owner` points into the descriptor, which is given back only after its last use.
    unsafe {
        GetNamedSecurityInfoW(
            name,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&raw mut owner),
            None,
            None,
            None,
            &raw mut descriptor,
        )
        .ok()?;
        let is_admin = IsWellKnownSid(owner, WinBuiltinAdministratorsSid).as_bool()
            || IsWellKnownSid(owner, WinLocalSystemSid).as_bool();
        LocalFree(Some(HLOCAL(descriptor.0)));
        Ok(is_admin)
    }
}
