//! The evidence, from strongest to weakest. The ids are in `docs/06-MATCHING-ENGINE.md`.

use std::path::Path;

use serde::Serialize;

use super::names::{Names, plain};
use crate::features::found::Category;
use crate::safety::text::{Style, comparable, folded, is_within};

/// From this length on, a name alone is good evidence (E-06).
const LONG_NAME: usize = 5;
/// From this length on, a name counts when it is only a part (E-09).
const LONG_PART: usize = 6;
/// Endings that macOS adds to an identifier.
const MAC_ENDINGS: &[&str] = &[".plist", ".savedstate", ".binarycookies", ".bom"];

/// What kind of things a place holds. It decides which evidence counts there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceKind {
    /// Folders that apps name after themselves or their publisher.
    AppData,
    /// Keys of the same kind in the registry.
    Registry,
    /// Folders with programs. A name is not enough there.
    Programs,
    /// Files named after identifiers, such as `~/Library/Preferences`.
    Identifiers,
    /// Files that start a program: shortcuts and launch agents.
    Starters,
}

/// A file, folder or key that was found.
#[derive(Debug, Clone)]
pub struct Candidate<'a> {
    /// The kind of its place.
    pub kind: PlaceKind,
    /// Its own name.
    pub name: &'a str,
    /// The whole path as text.
    pub path: String,
    /// If it is a folder or a key.
    pub is_folder: bool,
    /// The name of the publisher's folder it is in, in the form of [`plain`].
    pub publisher: Option<&'a str>,
    /// The program it starts.
    pub starts: Option<&'a Path>,
}

/// How sure it is that an item belongs to an app. The order is the strength.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Confidence {
    /// It may be a coincidence.
    Weak,
    /// It belongs to the publisher, or the name fits in a place where that is not enough.
    Likely,
    /// It belongs to the app.
    Exact,
}

/// Why an item belongs to an app. The interface turns the code into a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", content = "value", rename_all = "camelCase")]
pub enum Evidence {
    /// E-01: named like the identifier.
    Identifier(String),
    /// E-02: the identifier with something behind it.
    PartOfIdentifier(String),
    /// E-03: the app bundle of macOS.
    Bundle,
    /// E-03: the folder of the app, as the system recorded it.
    InstallFolder,
    /// E-03b: the folder that the icon or the uninstaller is in.
    WorkedOutFolder,
    /// E-04: it starts a program of the app.
    StartsApp,
    /// E-05: in the publisher's folder and named like the app.
    InPublisherFolder(String),
    /// E-06: named exactly like the app.
    SameName,
    /// E-06b: the same, in a place where a name is not enough.
    SameProgramName,
    /// E-07: named like the publisher.
    Publisher(String),
    /// E-07: starts like all identifiers of the publisher.
    PublisherPrefix(String),
    /// E-08: named like the program file.
    ProgramName(String),
    /// E-09: contains the name of the app.
    ContainsName,
    /// E-10: named like the app, but the name is short.
    ShortName,
    /// G-03: it starts a program that does not exist.
    MissingProgram(String),
    /// G-04: no app has this identifier.
    UnusedIdentifier(String),
    /// Nothing says whose it is.
    NoOwner,
    /// It is made again when it is needed.
    Cleanup(Category),
    /// It is an installer or a plug-in, and only the user knows if it is still needed.
    AddOn(Category),
}

impl Evidence {
    /// How sure this evidence makes us. Nothing ever raises it.
    pub fn confidence(&self) -> Confidence {
        match self {
            Self::Identifier(_)
            | Self::PartOfIdentifier(_)
            | Self::Bundle
            | Self::InstallFolder
            | Self::StartsApp
            | Self::InPublisherFolder(_)
            | Self::SameName => Confidence::Exact,
            Self::WorkedOutFolder
            | Self::SameProgramName
            | Self::Publisher(_)
            | Self::PublisherPrefix(_)
            | Self::MissingProgram(_)
            | Self::UnusedIdentifier(_) => Confidence::Likely,
            // These say nothing about an owner.
            Self::NoOwner | Self::Cleanup(_) | Self::AddOn(_) => Confidence::Weak,
            Self::ProgramName(_) | Self::ContainsName | Self::ShortName => Confidence::Weak,
        }
    }

    /// To compare the claims of two apps on one item. What the system itself recorded is stronger
    /// than a name.
    pub fn strength(&self) -> u8 {
        match self {
            Self::Identifier(_) | Self::Bundle | Self::InstallFolder => 4,
            _ => match self.confidence() {
                Confidence::Exact => 3,
                Confidence::Likely => 2,
                Confidence::Weak => 1,
            },
        }
    }
}

/// Finds the strongest evidence that an item belongs to an app, or `None`.
pub fn claim(names: &Names, item: &Candidate<'_>, style: Style) -> Option<Evidence> {
    folder(names, item, style)
        .or_else(|| identifier(names, item))
        .or_else(|| starter(names, item, style))
        .or_else(|| name(names, item))
        .or_else(|| prefix(names, item))
        .or_else(|| weak(names, item))
}

fn folder(names: &Names, item: &Candidate<'_>, style: Style) -> Option<Evidence> {
    let folder = names.folder.as_deref()?;
    (item.kind != PlaceKind::Registry && comparable(&item.path, style) == folder).then(|| {
        if !names.is_folder_recorded {
            Evidence::WorkedOutFolder
        } else if style == Style::Unix && folder.ends_with(".app") {
            Evidence::Bundle
        } else {
            Evidence::InstallFolder
        }
    })
}

fn identifier(names: &Names, item: &Candidate<'_>) -> Option<Evidence> {
    let wanted = names.identifier.as_deref()?;
    let name = identifier_in(item.name);
    if name == wanted {
        return Some(Evidence::Identifier(wanted.into()));
    }
    // "group.com.example.app" and "ABCDE12345.com.example.app" are shared folders of macOS.
    let inner = name.strip_prefix("group.").or_else(|| {
        let (team, rest) = name.split_once('.')?;
        let is_team = team.len() == 10 && team.bytes().all(|byte| byte.is_ascii_alphanumeric());
        is_team.then_some(rest)
    });
    [Some(&*name), inner]
        .into_iter()
        .flatten()
        .any(|name| {
            name.strip_prefix(wanted)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
        .then(|| Evidence::PartOfIdentifier(wanted.into()))
}

/// The name without the endings that macOS adds.
pub(crate) fn identifier_in(name: &str) -> String {
    let name = folded(name);
    MAC_ENDINGS
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(&name)
        .to_owned()
}

fn starter(names: &Names, item: &Candidate<'_>, style: Style) -> Option<Evidence> {
    let program = comparable(item.starts?.to_str()?, style);
    let folder = names.folder.as_deref()?;
    // A folder that was only worked out is not good enough to be sure.
    (names.is_folder_recorded && is_within(&program, folder, style)).then_some(Evidence::StartsApp)
}

fn name(names: &Names, item: &Candidate<'_>) -> Option<Evidence> {
    if matches!(item.kind, PlaceKind::Identifiers | PlaceKind::Starters) {
        return None;
    }
    let name = plain(item.name);
    let is_product = names.products.contains(&name);
    if let Some(publisher) = &names.publisher
        && item.publisher == Some(publisher)
        && (is_product || names.short_products.contains(&name))
    {
        return Some(Evidence::InPublisherFolder(publisher.clone()));
    }
    if is_product {
        return Some(if item.kind == PlaceKind::Programs {
            Evidence::SameProgramName
        } else if name.chars().count() < LONG_NAME {
            Evidence::ShortName
        } else {
            Evidence::SameName
        });
    }
    let is_publisher =
        item.is_folder && item.publisher.is_none() && names.publisher.as_ref() == Some(&name);
    is_publisher.then_some(Evidence::Publisher(name))
}

fn prefix(names: &Names, item: &Candidate<'_>) -> Option<Evidence> {
    let prefix = names.prefix.as_deref()?;
    let name = identifier_in(item.name);
    name.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        .then(|| Evidence::PublisherPrefix(prefix.into()))
}

fn weak(names: &Names, item: &Candidate<'_>) -> Option<Evidence> {
    // Something that starts another program is not a leftover, whatever its name is.
    if item.kind == PlaceKind::Starters {
        return None;
    }
    let first_word = folded(item.name)
        .split(|sign: char| !sign.is_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned();
    if let Some(program) = names.programs.iter().find(|it| **it == first_word) {
        return Some(Evidence::ProgramName(program.clone()));
    }
    // Without the publisher a name can be a general word, such as "editor".
    let name = plain(item.name);
    names
        .products
        .iter()
        .any(|product| product.chars().count() >= LONG_PART && name.contains(product.as_str()))
        .then_some(Evidence::ContainsName)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::model::app::{App, AppId, AppSource, Location, Scope};

    fn names(name: &str, publisher: &str, identifier: &str, folder: &str) -> Names {
        let source = AppSource::MacBundle;
        let app = App {
            id: AppId::new(source, Scope::AllUsers, name),
            name: name.into(),
            source,
            scope: Scope::AllUsers,
            version: None,
            publisher: Some(publisher.into()),
            installed: None,
            location: Some(Location {
                path: folder.into(),
                is_recorded: true,
            }),
            identifier: Some(identifier.into()),
            used_folder: None,
            recorded_size: None,
            icon: None,
            uninstall: None,
        };
        Names::new(&app, &["fdm".into(), "Update".into()], Style::Unix)
    }

    fn item(kind: PlaceKind, name: &str) -> Candidate<'_> {
        Candidate {
            kind,
            name,
            path: name.into(),
            is_folder: true,
            publisher: None,
            starts: None,
        }
    }

    #[test]
    fn names_give_the_evidence_of_the_table() {
        use Evidence::*;
        use PlaceKind::*;
        let editor = names(
            "Example Editor",
            "Example Ltd",
            "com.example.editor",
            "/Applications/Example Editor.app",
        );
        let id = || "com.example.editor".to_owned();
        for (kind, name, expected) in [
            (
                Identifiers,
                "com.example.editor.plist",
                Some(Identifier(id())),
            ),
            (
                Identifiers,
                "COM.Example.Editor.savedState",
                Some(Identifier(id())),
            ),
            (
                Identifiers,
                "com.example.editor.helper",
                Some(PartOfIdentifier(id())),
            ),
            (
                Identifiers,
                "ABCDE12345.com.example.editor",
                Some(PartOfIdentifier(id())),
            ),
            (
                Identifiers,
                "group.com.example.editor",
                Some(PartOfIdentifier(id())),
            ),
            (
                Identifiers,
                "com.example.editorial",
                Some(PublisherPrefix("com.example".into())),
            ),
            (Identifiers, "com.examples.editor", None),
            (AppData, "example-editor", Some(SameName)),
            (Registry, "Example Editor", Some(SameName)),
            (Programs, "Example Editor", Some(SameProgramName)),
            (Identifiers, "Example Editor", Some(ContainsName)),
            (AppData, "Example", Some(Publisher("example".into()))),
            (AppData, "Editor", None),
            (AppData, "Example Editor Cache", Some(ContainsName)),
            (AppData, "fdm_log", Some(ProgramName("fdm".into()))),
            (AppData, "fdmlog", None),
            (AppData, "Update", None),
            (Starters, "Example Editor", None),
        ] {
            let found = claim(&editor, &item(kind, name), Style::Unix);
            assert_eq!(found, expected, "{kind:?} {name}");
        }
    }

    #[test]
    fn inside_the_publishers_folder_the_short_name_counts() {
        let editor = names("Example Editor", "Example Ltd", "x", "/a/b.app");
        let mut inside = item(PlaceKind::AppData, "Editor");
        inside.publisher = Some("example");
        let expected = Evidence::InPublisherFolder("example".into());
        assert_eq!(claim(&editor, &inside, Style::Unix), Some(expected));
        inside.publisher = Some("other");
        assert_eq!(claim(&editor, &inside, Style::Unix), None);
    }

    #[test]
    fn a_shortcut_counts_only_by_what_it_starts() {
        let editor = names("Example Editor", "Example", "x", "/apps/Editor.app");
        for (program, expected) in [
            ("/apps/Editor.app/Contents/run", Some(Evidence::StartsApp)),
            ("/apps/Editor.app two/run", None),
        ] {
            let program = PathBuf::from(program);
            let mut shortcut = item(PlaceKind::Starters, "Anything");
            shortcut.starts = Some(&program);
            assert_eq!(claim(&editor, &shortcut, Style::Unix), expected);
        }
    }

    #[test]
    fn short_names_are_never_more_than_weak() {
        let go = names("Go", "Someone", "x", "/a/b.app");
        assert_eq!(
            claim(&go, &item(PlaceKind::AppData, "go"), Style::Unix),
            Some(Evidence::ShortName)
        );
        assert_eq!(
            claim(&go, &item(PlaceKind::AppData, "Golf"), Style::Unix),
            None
        );
    }
}
