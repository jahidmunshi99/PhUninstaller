//! The rules for the registry.

use super::Refusal;
use super::text::folded;
use crate::model::target::RegistryKey;

/// Keys directly in `SOFTWARE` that belong to Windows, to drivers or to many apps at once.
const PROTECTED: &[&str] = &[
    "amd",
    "ati technologies",
    "classes",
    "clients",
    "dell",
    "hewlett-packard",
    "hp",
    "intel",
    "khronos",
    "lenovo",
    "microsoft",
    "nvidia corporation",
    "odbc",
    "openssh",
    "policies",
    "realtek",
    "registeredapplications",
    "windows",
    "wow6432node",
];

/// Allows only keys below `SOFTWARE`, and there only below keys that are not protected.
///
/// # Errors
///
/// If the key is refused.
pub fn check(key: &RegistryKey) -> Result<(), Refusal> {
    let path = folded(&key.path);
    let parts: Vec<&str> = path.split('\\').collect();
    let is_plain = parts
        .iter()
        .all(|part| !part.trim().is_empty() && !part.contains(['*', '?', '\0', '/']));
    if !is_plain {
        return Err(Refusal::NotPlain);
    }
    match parts[..] {
        ["software", name, ..] if !PROTECTED.contains(&name.trim()) => Ok(()),
        ["software"] => Err(Refusal::TooShort),
        _ => Err(Refusal::ProtectedKey),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::target::Hive;

    #[test]
    fn only_keys_made_for_one_app_or_publisher_are_allowed() {
        let check = |path: &str| {
            check(&RegistryKey {
                hive: Hive::CurrentUser,
                is_32_bit: false,
                path: path.into(),
            })
        };
        for path in [r"Software\Example", r"SOFTWARE\Example\Microsoft"] {
            assert_eq!(check(path), Ok(()), "{path}");
        }
        for (path, why) in [
            ("Software", Refusal::TooShort),
            ("", Refusal::NotPlain),
            (r"Software\", Refusal::NotPlain),
            (r"Software\\Example", Refusal::NotPlain),
            (r"Software\Microsoft\Example", Refusal::ProtectedKey),
            (r"software\MICROSOFT", Refusal::ProtectedKey),
            (r"Software\Classes\.txt", Refusal::ProtectedKey),
            (r"Software\Wow6432Node\Example", Refusal::ProtectedKey),
            (r"System\CurrentControlSet", Refusal::ProtectedKey),
        ] {
            assert_eq!(check(path), Err(why), "{path}");
        }
    }
}
