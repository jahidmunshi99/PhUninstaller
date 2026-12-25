//! The rules for files and folders.

use super::Refusal;
use super::text::{Style, comparable, is_inside, is_within};
use crate::model::target::{FileId, Form};

/// The folders of one computer that need protection. `phu-platform` asks the system for them.
#[derive(Debug, Clone)]
pub struct Protection {
    /// How this system writes paths.
    pub style: Style,
    /// List A: these folders themselves, and everything around them.
    pub folders: Vec<String>,
    /// List B: these folders and everything inside.
    pub trees: Vec<String>,
    /// Exceptions to list B.
    pub exceptions: Vec<Exception>,
    /// The folder with the profiles of all users.
    pub profiles: String,
    /// The profile of this user.
    pub home: String,
    /// Folders of PhUninstaller itself.
    pub own: Vec<String>,
}

/// A folder of list B in which something is allowed: what is directly in it.
#[derive(Debug, Clone)]
pub struct Exception {
    /// The folder.
    pub folder: String,
    /// Only plain files with one of these endings, in small letters. Empty for everything.
    pub endings: &'static [&'static str],
}

/// What only the system can tell about a path.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// The path after every link in the folders above it was followed. The last part is not
    /// followed. `None` if that is unknown, and then the path is refused.
    pub real: Option<String>,
    /// Another drive starts here.
    pub is_mount: bool,
    /// It is on another computer.
    pub is_remote: bool,
    /// Which file or folder it is. `None` if that is unknown.
    pub id: Option<FileId>,
}

/// Checks a path in both forms: as it is written, and where it really is.
///
/// # Errors
///
/// The first rule that refuses it.
pub fn check(
    path: &str,
    protection: &Protection,
    facts: &Facts,
    other_apps: &[String],
) -> Result<(), Refusal> {
    // Something that is put back does not exist yet, and has no form.
    let is_file = facts.id.is_none_or(|id| id.form == Form::File);
    check_text(path, protection, is_file, other_apps)?;
    let real = facts.real.as_deref().ok_or(Refusal::PlaceUnknown)?;
    check_text(real, protection, is_file, other_apps)?;
    if facts.is_remote {
        return Err(Refusal::Network);
    }
    if facts.is_mount {
        return Err(Refusal::OtherOwner);
    }
    Ok(())
}

fn check_text(
    path: &str,
    protection: &Protection,
    is_file: bool,
    other_apps: &[String],
) -> Result<(), Refusal> {
    let style = protection.style;
    let parts = parts(path, style)?;
    if parts.len() < 2 {
        return Err(Refusal::TooShort);
    }
    let path = comparable(path, style);
    let holds = |folder: &String| is_within(&comparable(folder, style), &path, style);
    let is_in = |folder: &String| is_within(&path, &comparable(folder, style), style);

    if protection.own.iter().any(|own| holds(own) || is_in(own)) {
        return Err(Refusal::OwnFiles);
    }
    if protection.folders.iter().any(holds) || protection.trees.iter().any(holds) {
        return Err(Refusal::ProtectedFolder);
    }
    let is_exception = protection.exceptions.iter().any(|it| {
        let folder = comparable(&it.folder, style);
        if !is_inside(&path, &folder, style) {
            return false;
        }
        let name = &path[folder.len() + 1..];
        let is_allowed = it.endings.is_empty() || (is_file && has_ending(name, it.endings));
        is_allowed && !name.contains(style.separator())
    });
    if !is_exception && protection.trees.iter().any(is_in) {
        return Err(Refusal::ProtectedTree);
    }
    if is_in(&protection.profiles) && !is_in(&protection.home) {
        return Err(Refusal::OtherOwner);
    }
    if other_apps.iter().any(holds) {
        return Err(Refusal::ContainsApp);
    }
    Ok(())
}

/// Tells if a name ends with a dot and one of the endings, and has something before it.
pub fn has_ending(name: &str, endings: &[&str]) -> bool {
    name.rsplit_once('.').is_some_and(|(start, end)| {
        !start.is_empty() && endings.iter().any(|it| end.eq_ignore_ascii_case(it))
    })
}

/// The folders of a path, after the drive or the root.
fn parts(path: &str, style: Style) -> Result<Vec<&str>, Refusal> {
    if path.contains(['*', '?', '\0']) {
        // `\\?\` is caught here too.
        return Err(Refusal::NotPlain);
    }
    let rest = match style {
        Style::Unix => path.strip_prefix('/').ok_or(Refusal::NotPlain)?,
        Style::Windows => {
            if path.starts_with(r"\\") || path.starts_with("//") {
                let is_device = path[2..].starts_with('.');
                return Err(if is_device {
                    Refusal::StrangeName
                } else {
                    Refusal::Network
                });
            }
            let mut signs = path.chars();
            let has_drive = signs.next().is_some_and(|sign| sign.is_ascii_alphabetic())
                && signs.next() == Some(':')
                && matches!(signs.next(), Some('\\' | '/'));
            if !has_drive {
                return Err(Refusal::NotPlain);
            }
            signs.as_str()
        }
    };
    let is_separator = |sign| sign == '/' || (style == Style::Windows && sign == '\\');
    let rest = rest.strip_suffix(is_separator).unwrap_or(rest);
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    let parts: Vec<&str> = rest.split(is_separator).collect();
    for part in &parts {
        if matches!(*part, "" | "." | "..") {
            return Err(Refusal::NotPlain);
        }
        if style == Style::Windows && is_strange(part) {
            return Err(Refusal::StrangeName);
        }
    }
    Ok(parts)
}

/// Windows drops dots and spaces at the end, reads `:` as a stream, and `PROGRA~1` is a second name
/// of another folder.
fn is_strange(part: &str) -> bool {
    let is_short_name = part
        .split('~')
        .skip(1)
        .any(|rest| rest.starts_with(|sign: char| sign.is_ascii_digit()));
    part.ends_with(['.', ' ']) || part.contains(':') || is_short_name
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn windows() -> Protection {
        Protection {
            style: Style::Windows,
            folders: [
                r"C:\Users\Sam",
                r"C:\Users\Sam\AppData\Local",
                r"C:\Program Files",
            ]
            .map(Into::into)
            .into(),
            trees: [r"C:\Windows", r"C:\Users\Sam\Documents"]
                .map(Into::into)
                .into(),
            exceptions: Vec::new(),
            profiles: r"C:\Users".into(),
            home: r"C:\Users\Sam".into(),
            own: vec![r"C:\Program Files\PhUninstaller".into()],
        }
    }

    fn mac() -> Protection {
        Protection {
            style: Style::Unix,
            folders: ["/Applications", "/Users/sam", "/Users/sam/Library/Caches"]
                .map(Into::into)
                .into(),
            trees: ["/System", "/private/var", "/Users/sam/Documents"]
                .map(Into::into)
                .into(),
            exceptions: vec![
                Exception {
                    folder: "/private/var/db/receipts".into(),
                    endings: &[],
                },
                Exception {
                    folder: "/Users/sam/Documents".into(),
                    endings: &["dmg"],
                },
            ],
            profiles: "/Users".into(),
            home: "/Users/sam".into(),
            own: Vec::new(),
        }
    }

    /// Checks a path that has no links above it.
    fn verdict(path: &str, protection: &Protection) -> Result<(), Refusal> {
        let facts = Facts {
            real: Some(path.into()),
            ..Facts::default()
        };
        check(path, protection, &facts, &[r"D:\Games\Other".into()])
    }

    #[test]
    fn every_windows_rule_refuses_one_path_and_allows_a_similar_one() {
        use Refusal::*;
        for (refused, why, allowed) in [
            ("", NotPlain, r"D:\Apps\Example"),
            (r"Apps\Example", NotPlain, r"D:\Apps\Example"),
            (r"D:Apps\Example", NotPlain, r"D:\Apps\Example"),
            (r"D:\Apps\..\Example\x", NotPlain, r"D:\Apps\..Example\x"),
            (r"D:\Apps\Exa*", NotPlain, r"D:\Apps\Exa"),
            (r"D:\Example", TooShort, r"D:\Example\x"),
            (r"D:\", TooShort, r"D:\Example\x"),
            (r"C:\Program Files", TooShort, r"C:\Program Files\Example"),
            (
                r"c:/users/sam/APPDATA",
                ProtectedFolder,
                r"C:\Users\Sam\AppData\Local\Example",
            ),
            (
                r"C:\Users\Sam\Documents\Example",
                ProtectedTree,
                r"C:\Users\Sam\Documents Two\Example",
            ),
            (
                r"C:\WINDOWS\Example",
                ProtectedTree,
                r"C:\Windows Tools\Example",
            ),
            (r"\\nas\share\Example\x", Network, r"D:\share\Example\x"),
            (r"\\.\C:\Example\x", StrangeName, r"C:\Example\x"),
            (r"D:\Apps\a.txt:stream", StrangeName, r"D:\Apps\a.txt"),
            (r"D:\Apps\Example.", StrangeName, r"D:\Apps\Example.old"),
            (r"D:\Apps\Example \x", StrangeName, r"D:\Apps\Example\x"),
            (r"C:\PROGRA~1\Example", StrangeName, r"C:\Progra~\Example"),
            (
                r"C:\Users\Kim\Example\x",
                OtherOwner,
                r"C:\Users\Sam\Example\x",
            ),
            (
                r"C:\Program Files\phuninstaller\a",
                OwnFiles,
                r"C:\Program Files\PhUninstaller Two\a",
            ),
            (r"D:\Games\Other", ContainsApp, r"D:\Games\Other Two"),
        ] {
            assert_eq!(verdict(refused, &windows()), Err(why), "{refused}");
            assert_eq!(verdict(allowed, &windows()), Ok(()), "{allowed}");
        }
    }

    #[test]
    fn every_mac_rule_refuses_one_path_and_allows_a_similar_one() {
        use Refusal::*;
        for (refused, why, allowed) in [
            ("/Applications", TooShort, "/Applications/Example.app"),
            (
                "/Users/sam/library/caches",
                ProtectedFolder,
                "/Users/sam/Library/Caches/com.example",
            ),
            (
                "/Users/sam/Library",
                ProtectedFolder,
                "/Users/sam/Library/x",
            ),
            ("/System/Library/x", ProtectedTree, "/Library/System/x"),
            (
                "/private/var/db/receipts/a/b",
                ProtectedTree,
                "/private/var/db/receipts/com.example.bom",
            ),
            ("/private/var/db/receipts", ProtectedTree, "/Library/x"),
            ("/Users/kim/Library/x", OtherOwner, "/Users/sam/Library/x"),
        ] {
            assert_eq!(verdict(refused, &mac()), Err(why), "{refused}");
            assert_eq!(verdict(allowed, &mac()), Ok(()), "{allowed}");
        }
    }

    #[test]
    fn an_exception_for_installers_allows_nothing_else() {
        let of_form = |path: &str, form| {
            let facts = Facts {
                real: Some(path.into()),
                id: Some(FileId {
                    drive: 1,
                    number: 1,
                    form,
                }),
                ..Facts::default()
            };
            check(path, &mac(), &facts, &[])
        };
        let refused = Err(Refusal::ProtectedTree);
        let file = |name: &str| of_form(&format!("/Users/sam/Documents/{name}"), Form::File);
        assert_eq!(file("Maple 2.dmg"), Ok(()));
        assert_eq!(file("Maple.DMG"), Ok(()));
        for name in [
            "letter.pdf",
            "dmg",
            ".dmg",
            "a.dmg.pdf",
            "a.dmg/x",
            "in/a.dmg",
        ] {
            assert_eq!(file(name), refused, "{name}");
        }
        for form in [Form::Folder, Form::Other] {
            assert_eq!(of_form("/Users/sam/Documents/Maple.dmg", form), refused);
        }
        // The link above it leads to another folder of the user.
        let facts = Facts {
            real: Some("/Users/sam/Documents/in/Maple.dmg".into()),
            ..Facts::default()
        };
        let path = "/Users/sam/Documents/Maple.dmg";
        assert_eq!(check(path, &mac(), &facts, &[]), refused);
    }

    #[test]
    fn the_real_place_counts_and_not_only_the_written_one() {
        let path = r"C:\Users\Sam\AppData\Local\Link\Example";
        let check = |facts: Facts| check(path, &windows(), &facts, &[]);
        let real = |real: &str| Facts {
            real: Some(real.into()),
            ..Facts::default()
        };
        assert_eq!(check(real(r"D:\Data\Example")), Ok(()));
        assert_eq!(
            check(real(r"C:\Users\Sam\Documents\Example")),
            Err(Refusal::ProtectedTree)
        );
        assert_eq!(check(Facts::default()), Err(Refusal::PlaceUnknown));
        let mount = Facts {
            is_mount: true,
            ..real(path)
        };
        assert_eq!(check(mount), Err(Refusal::OtherOwner));
        let remote = Facts {
            is_remote: true,
            ..real(path)
        };
        assert_eq!(check(remote), Err(Refusal::Network));
    }

    proptest! {
        #[test]
        fn no_way_of_writing_reaches_a_protected_folder(
            which in 0..5_usize,
            capitals in proptest::collection::vec(any::<bool>(), 40),
            slashes in proptest::collection::vec(any::<bool>(), 40),
            rest in r"(\\[a-z ~.0-9]{1,8}){0,3}\\?",
        ) {
            let protection = windows();
            let base = [
                r"C:\Windows",
                r"C:\Users\Sam\Documents",
                r"C:\Program Files\PhUninstaller",
                r"C:\Users\Kim",
                r"\\?\C:\Windows",
            ][which];
            let path: String = format!("{base}{rest}")
                .chars()
                .zip(capitals.iter().cycle().zip(slashes.iter().cycle()))
                .map(|(sign, (&is_capital, &is_slash))| match sign {
                    '\\' if is_slash => '/',
                    sign if is_capital => sign.to_ascii_uppercase(),
                    sign => sign.to_ascii_lowercase(),
                })
                .collect();
            prop_assert!(verdict(&path, &protection).is_err(), "{path}");
        }

        #[test]
        fn no_text_makes_the_rules_panic(path in ".*") {
            let _ = verdict(&path, &windows());
            let _ = verdict(&path, &mac());
        }
    }
}
