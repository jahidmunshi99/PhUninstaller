//! Checks who signed a program.
//! <https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust>
#![allow(unsafe_code)]

use std::path::Path;

use phu_core::model::app::Signature;
use windows::Win32::Foundation::{HWND, TRUST_E_NOSIGNATURE};
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
    WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvCertFromChain,
    WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
};
use windows::core::{HRESULT, HSTRING, PCWSTR};

/// Checks a program. It uses no internet, so a certificate that was withdrawn is not noticed.
pub fn of(file: &Path) -> Signature {
    if !file.is_file() {
        return Signature::Unknown;
    }
    let name = HSTRING::from(file);
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(name.as_ptr()),
        ..WINTRUST_FILE_INFO::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..WINTRUST_DATA::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: `name`, `info` and `data` live until the state is closed. The signer is read before
    // that, and every pointer to it is checked.
    unsafe {
        let data_pointer = (&raw mut data).cast();
        let result = HRESULT(WinVerifyTrust(HWND::default(), &mut action, data_pointer));
        let signature = if result.is_ok() {
            signer(&data).map_or(Signature::Unknown, |by| Signature::Signed { by })
        } else if result == TRUST_E_NOSIGNATURE {
            Signature::NotSigned
        } else {
            Signature::Invalid
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND::default(), &mut action, (&raw mut data).cast());
        signature
    }
}

/// The name in the certificate of the first signer.
///
/// # Safety
///
/// `data` must come from a check that was not closed yet.
unsafe fn signer(data: &WINTRUST_DATA) -> Option<String> {
    // SAFETY: the caller keeps the state open. Windows returns null where something is missing.
    unsafe {
        let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
        if provider.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
        if signer.is_null() {
            return None;
        }
        let certificate = WTHelperGetProvCertFromChain(signer, 0);
        if certificate.is_null() || (*certificate).pCert.is_null() {
            return None;
        }
        let mut name = [0_u16; 256];
        let length = CertGetNameStringW(
            (*certificate).pCert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            None,
            Some(&mut name),
        ) as usize;
        // The length counts the zero at the end, and 1 means that there is no name.
        (length > 1).then(|| String::from_utf16_lossy(&name[..length - 1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_without_a_signature_is_not_signed() {
        // The test program itself was just built and never signed.
        assert_eq!(of(&std::env::current_exe().unwrap()), Signature::NotSigned);
        assert_eq!(of(Path::new(r"C:\no\such.exe")), Signature::Unknown);
    }

    #[test]
    fn explorer_is_signed_by_microsoft() {
        let windows = std::env::var("SystemRoot").unwrap();
        let Signature::Signed { by } = of(&Path::new(&windows).join("explorer.exe")) else {
            panic!("explorer.exe is signed");
        };
        assert!(by.contains("Microsoft"), "{by}");
    }
}
