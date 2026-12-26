//! The names an app is known by.

use crate::model::app::{App, AppSource};
use crate::safety::text::{Style, comparable, folded};

/// Names that say nothing about an app, in the form of [`plain`].
const GENERAL: &[&str] = &[
    "app",
    "application",
    "applications",
    "apps",
    "autorun",
    "backup",
    "bin",
    "cache",
    "code",
    "common",
    "commonfiles",
    "config",
    "credentials",
    "crypto",
    "data",
    "desktop",
    "documents",
    "downloads",
    "electron",
    "helper",
    "install",
    "installer",
    "java",
    "javaw",
    "launcher",
    "library",
    "local",
    "logs",
    "main",
    "maintenance",
    "microsoft",
    "msiexec",
    "node",
    "nodejs",
    "packagecache",
    "packages",
    "plugins",
    "preferences",
    "program",
    "programs",
    "protect",
    "python",
    "pythonw",
    "roaming",
    "rundll32",
    "service",
    "services",
    "settings",
    "setup",
    "shared",
    "software",
    "start",
    "startup",
    "system",
    "temp",
    "tools",
    "unins000",
    "uninst",
    "uninstall",
    "uninstaller",
    "update",
    "updater",
    "user",
    "users",
    "utilities",
    "vault",
    "windows",
];

/// What stands behind the name of a company.
const COMPANY_WORDS: &[&str] = &[
    "ab",
    "ag",
    "as",
    "bv",
    "co",
    "company",
    "corp",
    "corporation",
    "gmbh",
    "inc",
    "incorporated",
    "kg",
    "limited",
    "llc",
    "ltd",
    "oy",
    "plc",
    "pty",
    "sa",
    "sarl",
    "sas",
    "srl",
    "sro",
    "the",
];

/// Starts of identifiers that many unrelated apps have.
pub(crate) const GENERAL_PREFIXES: &[&str] = &[
    "com.apple",
    "com.electron",
    "com.github",
    "com.gitlab",
    "com.googlecode",
    "com.yourcompany",
    "io.github",
    "io.gitlab",
    "net.sourceforge",
    "org.gnome",
    "org.kde",
];

/// Everything an app is known by, prepared for comparing.
#[derive(Debug, Clone)]
pub struct Names {
    /// Bundle identifier or package family, in small letters.
    pub identifier: Option<String>,
    /// The start of the identifier that all apps of the publisher have: `com.example`.
    pub prefix: Option<String>,
    /// The name of the app, with and without its version.
    pub products: Vec<String>,
    /// The same without the publisher in front: `chrome` for Google Chrome.
    pub short_products: Vec<String>,
    /// The publisher without "Ltd" and the like.
    pub publisher: Option<String>,
    /// Its program files, without `.exe`.
    pub programs: Vec<String>,
    /// Its folder, or the bundle on macOS, in the form that is compared.
    pub folder: Option<String>,
    /// The folder of another program that it works from, in the same form.
    pub used_folder: Option<String>,
    /// False if the folder was worked out and not recorded by the system.
    pub is_folder_recorded: bool,
}

impl Names {
    /// Collects the names of an app. `programs` are the names of its program files.
    pub fn new(app: &App, programs: &[String], style: Style) -> Self {
        let publisher = app.publisher.as_deref().and_then(company);
        let mut texts = vec![app.name.clone(), without_version(&app.name)];
        // The name of an `Uninstall` key is often the name of the app. MSI uses a number instead.
        if app.source == AppSource::WindowsRegistry || app.source == AppSource::WindowsRegistry32 {
            let key = app.identifier.as_deref().unwrap_or_default();
            if !key.starts_with('{') {
                texts.push(key.strip_suffix("_is1").unwrap_or(key).to_owned());
            }
        }
        let mut products = Vec::new();
        let mut short_products = Vec::new();
        for text in &texts {
            let name = plain(text);
            if let Some(short) = publisher.as_deref().and_then(|it| name.strip_prefix(it)) {
                add(&mut short_products, short.to_owned());
            }
            add(&mut products, name);
        }
        let identifier = identifier(app);
        Self {
            prefix: identifier.as_deref().and_then(prefix),
            identifier,
            products,
            short_products,
            publisher,
            programs: programs
                .iter()
                .map(|name| folded(name))
                .filter(|name| name.chars().count() >= 3 && !is_general(&plain(name)))
                .collect(),
            folder: app
                .location
                .as_ref()
                .and_then(|it| Some(comparable(it.path.to_str()?, style))),
            used_folder: app
                .used_folder
                .as_ref()
                .and_then(|it| Some(comparable(it.to_str()?, style))),
            is_folder_recorded: app.location.as_ref().is_some_and(|it| it.is_recorded),
        }
    }
}

impl Names {
    /// The folders that must stay while the app is installed.
    pub fn needed_folders(&self) -> impl Iterator<Item = String> + use<> {
        [self.folder.clone(), self.used_folder.clone()]
            .into_iter()
            .flatten()
    }
}

/// Adds a name that says something and is not there yet.
fn add(names: &mut Vec<String>, name: String) {
    if !name.is_empty() && !is_general(&name) && !names.contains(&name) {
        names.push(name);
    }
}

/// Tells if a name, in the form of [`plain`], is too general to belong to one app.
fn is_general(name: &str) -> bool {
    GENERAL.contains(&name) || name.chars().all(|sign| sign.is_ascii_digit())
}

/// Small letters, without spaces and punctuation: `freedownloadmanager`. Signs of other scripts
/// stay, because in Bangla a vowel sign is part of the word.
pub fn plain(text: &str) -> String {
    folded(text)
        .chars()
        .filter(|sign| {
            let is_filler = sign.is_whitespace()
                || sign.is_ascii_punctuation()
                || matches!(sign, '\u{2000}'..='\u{206f}' | '™' | '®' | '©');
            !is_filler
        })
        .collect()
}

/// `Example Editor (x64) - 1.2.3` without what is not its name.
fn without_version(name: &str) -> String {
    let mut text = String::new();
    let mut depth = 0_usize;
    for sign in name.chars() {
        match sign {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            sign if depth == 0 => text.push(sign),
            _ => {}
        }
    }
    let mut words: Vec<&str> = text.split_whitespace().collect();
    while words.len() > 1 && words.last().is_some_and(|word| is_version(word)) {
        words.pop();
    }
    words.join(" ")
}

/// `1.2`, `v3.0-beta`, `x64`, `-`, `version`. A single number such as the 2026 in "Studio 2026" is
/// part of the name.
fn is_version(word: &str) -> bool {
    let word = word.to_lowercase();
    let number = word.strip_prefix('v').unwrap_or(&word);
    let has_number = number.starts_with(|sign: char| sign.is_ascii_digit()) && number.contains('.');
    has_number
        || matches!(
            &*word,
            "-" | "version" | "x64" | "x86" | "arm64" | "64-bit" | "32-bit" | "64bit" | "32bit"
        )
}

/// `Example Software Ltd.` as `examplesoftware`.
fn company(publisher: &str) -> Option<String> {
    let mut words: Vec<&str> = publisher
        .split(|sign: char| sign.is_whitespace() || sign == ',')
        .filter(|word| !word.is_empty())
        .collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|word| COMPANY_WORDS.contains(&&*plain(word)))
    {
        words.pop();
    }
    let name = plain(&words.concat());
    (name.chars().count() >= 2 && (name == "microsoft" || !is_general(&name))).then_some(name)
}

fn identifier(app: &App) -> Option<String> {
    let text = app.identifier.as_deref()?;
    match app.source {
        AppSource::MacBundle | AppSource::MacAppStore => {
            let text = folded(text);
            // Without a dot it is only a word.
            text.contains('.').then_some(text)
        }
        AppSource::WindowsStore => family(text),
        _ => None,
    }
}

/// The family of a package: `Name_1.0.0.0_x64__hash` as `name_hash`.
fn family(full_name: &str) -> Option<String> {
    let name = full_name.split('_').next()?;
    let publisher = full_name.rsplit('_').next()?;
    (name != publisher && !publisher.is_empty()).then(|| folded(&format!("{name}_{publisher}")))
}

fn prefix(identifier: &str) -> Option<String> {
    let parts: Vec<&str> = identifier.split('.').collect();
    let [first, second, _, ..] = parts[..] else {
        return None;
    };
    let prefix = format!("{first}.{second}");
    (!first.contains('_') && !second.is_empty() && !GENERAL_PREFIXES.contains(&&*prefix))
        .then_some(prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_systems_are_not_part_of_the_name() {
        for (name, short) in [
            ("7-Zip 26.06 (x64)", "7-Zip"),
            ("Inno Setup version 6.7.1", "Inno Setup"),
            ("Mozilla Firefox (x64 en-US)", "Mozilla Firefox"),
            (
                "Microsoft Visual Studio Code (User)",
                "Microsoft Visual Studio Code",
            ),
            (
                "Visual Studio Enterprise 2026",
                "Visual Studio Enterprise 2026",
            ),
            ("Example - 1.2.3", "Example"),
            ("1.2.3", "1.2.3"),
            ("উদাহরণ ২", "উদাহরণ ২"),
        ] {
            assert_eq!(without_version(name), short, "{name}");
        }
    }

    #[test]
    fn a_company_is_its_name_without_its_legal_form() {
        for (publisher, name) in [
            ("Google LLC", Some("google")),
            ("Example Software, Inc.", Some("examplesoftware")),
            ("JetBrains s.r.o.", Some("jetbrains")),
            ("Microsoft Corporation", Some("microsoft")),
            (
                "The Git Development Community",
                Some("thegitdevelopmentcommunity"),
            ),
            ("Update", None),
            ("", None),
        ] {
            assert_eq!(company(publisher).as_deref(), name, "{publisher}");
        }
    }

    #[test]
    fn bangla_names_stay_whole() {
        assert_eq!(plain("আমার  নোট!"), "আমারনোট");
        assert_ne!(plain("কলা"), plain("কালা"));
    }

    #[test]
    fn package_families_come_from_the_full_name() {
        assert_eq!(
            family("Example.Notes_1.2.0.0_x64__8wekyb3d8bbwe").as_deref(),
            Some("example.notes_8wekyb3d8bbwe")
        );
        assert_eq!(family("Example"), None);
    }

    #[test]
    fn a_prefix_that_many_publishers_share_is_not_used() {
        assert_eq!(prefix("com.example.app"), Some("com.example".into()));
        assert_eq!(prefix("com.github.example"), None);
        assert_eq!(prefix("com.example"), None);
    }
}
