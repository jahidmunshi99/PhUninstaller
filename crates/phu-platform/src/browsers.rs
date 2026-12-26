//! Reads which extensions the browsers have. Nothing here is changed: a browser protects its own
//! records, and only it can remove an extension cleanly.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use phu_core::features::extensions::{Browser, BrowserExtension, BrowserProfile, Browsers};
use serde_json::Value;

/// The records of a browser are not larger.
const MAX_BYTES: u64 = 64 * 1024 * 1024;
/// The start page of Firefox.
const FIREFOX_NEW_TAB: &str = "newtab@mozilla.org";

/// The browsers of Windows.
pub fn of_windows(local: &Path, roaming: &Path) -> Browsers {
    let mut found = Browsers::default();
    let user_data = |parts: &[&str]| {
        let folder = parts.iter().fold(local.to_owned(), |all, it| all.join(it));
        folder.join("User Data")
    };
    chromium(
        Browser::Chrome,
        &user_data(&["Google", "Chrome"]),
        &mut found,
    );
    chromium(
        Browser::Edge,
        &user_data(&["Microsoft", "Edge"]),
        &mut found,
    );
    let brave = user_data(&["BraveSoftware", "Brave-Browser"]);
    chromium(Browser::Brave, &brave, &mut found);
    firefox(
        &roaming.join("Mozilla").join("Firefox").join("Profiles"),
        &mut found,
    );
    found
}

/// The browsers of macOS.
pub fn of_mac(home: &Path) -> Browsers {
    let mut found = Browsers::default();
    let data = home.join("Library").join("Application Support");
    chromium(
        Browser::Chrome,
        &data.join("Google").join("Chrome"),
        &mut found,
    );
    chromium(Browser::Edge, &data.join("Microsoft Edge"), &mut found);
    let brave = data.join("BraveSoftware").join("Brave-Browser");
    chromium(Browser::Brave, &brave, &mut found);
    firefox(&data.join("Firefox").join("Profiles"), &mut found);
    found
}

fn json(file: &Path) -> io::Result<Value> {
    if fs::metadata(file)?.len() > MAX_BYTES {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    let bytes = fs::read(file)?;
    // Some extensions begin their files with the sign for UTF-8.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    Ok(serde_json::from_slice(bytes)?)
}

/// The names of the folders in a folder, without links. One that does not exist has none.
fn folders(folder: &Path, found: &mut Browsers) -> Vec<String> {
    let read = || -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    };
    read().unwrap_or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            tracing::warn!(%error, "A folder of a browser could not be read");
            found.unreadable.push(folder.display().to_string());
        }
        Vec::new()
    })
}

/// Chrome and the browsers that are built on it.
/// <https://chromium.googlesource.com/chromium/src/+/main/docs/user_data_dir.md>
fn chromium(browser: Browser, user_data: &Path, found: &mut Browsers) {
    let state = json(&user_data.join("Local State")).unwrap_or_default();
    for profile in folders(user_data, found) {
        let folder = user_data.join(&profile);
        if !folder.join("Preferences").is_file() {
            continue;
        }
        let own = own_extensions(&folder);
        let place = folder.join("Extensions");
        let mut extensions = Vec::new();
        for id in folders(&place, found) {
            // Chrome also keeps a folder for unpacking here.
            let is_id = id.len() == 32 && id.bytes().all(|it| (b'a'..=b'p').contains(&it));
            if !is_id || own.contains(&id) {
                continue;
            }
            let versions = folders(&place.join(&id), found);
            let newest = versions.iter().max_by_key(|it| numbers(it));
            if let Some(version) = newest {
                extensions.push(extension(&place.join(&id).join(version), id));
            }
        }
        let shown = &state["profile"]["info_cache"][&profile]["name"];
        let profile = shown.as_str().map_or(profile, str::to_owned);
        add(browser, profile, extensions, found);
    }
}

/// The extensions that the browser brought itself and does not show, such as the one for payments
/// in the Chrome Web Store. If the records cannot be read, nothing is left out.
/// <https://chromium.googlesource.com/chromium/src/+/main/extensions/common/mojom/manifest.mojom>
fn own_extensions(profile: &Path) -> HashSet<String> {
    let (component, external_component) = (5, 10);
    let mut own = HashSet::new();
    for file in ["Preferences", "Secure Preferences"] {
        let records = json(&profile.join(file)).unwrap_or_default();
        let settings = records["extensions"]["settings"].as_object();
        let ids = settings.into_iter().flatten().filter(|(_, it)| {
            let location = it["location"].as_i64();
            location == Some(component) || location == Some(external_component)
        });
        own.extend(ids.map(|(id, _)| id.clone()));
    }
    own
}

/// `10.2.0_1` is newer than `9.9.9_0`.
fn numbers(version: &str) -> Vec<u64> {
    version
        .split(['.', '_'])
        .map(|it| it.parse().unwrap_or_default())
        .collect()
}

/// <https://developer.chrome.com/docs/extensions/reference/manifest>
fn extension(folder: &Path, id: String) -> BrowserExtension {
    let manifest = json(&folder.join("manifest.json")).unwrap_or_default();
    let text = |value: &Value| {
        let text = value.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    let name = text(&manifest["name"]).and_then(|name| {
        let key = name
            .strip_prefix("__MSG_")
            .and_then(|it| it.strip_suffix("__"));
        match key {
            None => Some(name),
            Some(key) => message(folder, manifest["default_locale"].as_str()?, key),
        }
    });
    BrowserExtension {
        name: name.unwrap_or(id),
        version: text(&manifest["version"]),
        is_on: None,
    }
}

/// A translated name. Capital and small letters do not matter in its key.
/// <https://developer.chrome.com/docs/extensions/reference/api/i18n>
fn message(folder: &Path, locale: &str, key: &str) -> Option<String> {
    // It comes from the extension, so it must not lead out of the folder.
    if locale.contains(['/', '\\', '.']) {
        return None;
    }
    let messages = json(&folder.join("_locales").join(locale).join("messages.json")).ok()?;
    let (_, entry) = messages
        .as_object()?
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))?;
    Some(entry["message"].as_str()?.trim().to_owned()).filter(|it| !it.is_empty())
}

/// Firefox keeps one list for each profile.
fn firefox(profiles: &Path, found: &mut Browsers) {
    for profile in folders(profiles, found) {
        let file = profiles.join(&profile).join("extensions.json");
        let list = match json(&file) {
            Ok(list) => list,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                tracing::warn!(%error, "A list of Firefox could not be read");
                found.unreadable.push(file.display().to_string());
                continue;
            }
        };
        let extensions = list["addons"]
            .as_array()
            .into_iter()
            .flatten()
            // Everything else came with Firefox, or is a theme or a dictionary.
            .filter(|it| it["type"] == "extension" && it["location"] == "app-profile")
            .filter_map(|it| {
                // Firefox updates its own start page like an extension of the user.
                let id = it["id"].as_str().filter(|id| *id != FIREFOX_NEW_TAB)?;
                Some(BrowserExtension {
                    name: it["defaultLocale"]["name"]
                        .as_str()
                        .unwrap_or(id)
                        .to_owned(),
                    version: it["version"].as_str().map(str::to_owned),
                    is_on: it["active"].as_bool(),
                })
            })
            .collect();
        // `x1y2z3.default-release` is shown as `default-release`.
        let shown = profile.split_once('.').map_or(&*profile, |(_, name)| name);
        add(Browser::Firefox, shown.to_owned(), extensions, found);
    }
}

fn add(
    browser: Browser,
    profile: String,
    mut extensions: Vec<BrowserExtension>,
    found: &mut Browsers,
) {
    if extensions.is_empty() {
        return;
    }
    extensions.sort_by_key(|it| it.name.to_lowercase());
    found.profiles.push(BrowserProfile {
        browser,
        profile,
        extensions,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, file: &str, text: &str) {
        let file = root.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    #[test]
    fn extensions_of_chrome_are_named_like_in_chrome() {
        let home = tempfile::tempdir().unwrap();
        let root = home
            .path()
            .join("Library/Application Support/Google/Chrome");
        let (first, second, third) = ("a".repeat(32), "b".repeat(32), "c".repeat(32));
        write(
            &root,
            "Local State",
            r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"}}}}"#,
        );
        write(&root, "Profile 1/Preferences", "{}");
        let own = "d".repeat(32);
        write(
            &root,
            "Profile 1/Secure Preferences",
            &format!(
                r#"{{"extensions":{{"settings":{{"{own}":{{"location":10}},"{first}":{{"location":1}}}}}}}}"#
            ),
        );
        write(
            &root,
            &format!("Profile 1/Extensions/{own}/1_0/manifest.json"),
            r#"{"name":"Store Payments","version":"1"}"#,
        );
        for (version, name) in [("9.9.0_0", "Old name"), ("10.0.0_0", "__MSG_AppName__")] {
            write(
                &root,
                &format!("Profile 1/Extensions/{first}/{version}/manifest.json"),
                &format!(
                    "\u{feff}{{\"name\":\"{name}\",\"version\":\"{version}\",\"default_locale\":\"en\"}}"
                ),
            );
        }
        write(
            &root,
            &format!("Profile 1/Extensions/{first}/10.0.0_0/_locales/en/messages.json"),
            r#"{"appname":{"message":"Zebra Notes"}}"#,
        );
        write(
            &root,
            &format!("Profile 1/Extensions/{second}/1_0/manifest.json"),
            r#"{"name":"__MSG_x__","version":"1","default_locale":"../../secret"}"#,
        );
        write(
            &root,
            &format!("Profile 1/Extensions/{third}/1_0/manifest.json"),
            "?",
        );
        write(&root, "Profile 1/Extensions/Temp/1_0/manifest.json", "{}");
        write(&root, "Default/Preferences", "{}");

        let found = of_mac(home.path());
        let named = |name: &str, version: Option<&str>| BrowserExtension {
            name: name.into(),
            version: version.map(Into::into),
            is_on: None,
        };
        let extensions = vec![
            named(&second, Some("1")),
            named(&third, None),
            named("Zebra Notes", Some("10.0.0_0")),
        ];
        assert_eq!(
            found.profiles,
            [BrowserProfile {
                browser: Browser::Chrome,
                profile: "Work".into(),
                extensions
            }]
        );
        assert_eq!(found.unreadable, Vec::<String>::new());
    }

    #[test]
    fn only_what_the_user_added_to_firefox_is_listed() {
        let root = tempfile::tempdir().unwrap();
        write(
            root.path(),
            "Mozilla/Firefox/Profiles/x1.default-release/extensions.json",
            r#"{"addons":[
                {"id":"a@example","type":"extension","location":"app-profile","version":"2","active":false,"defaultLocale":{"name":"Maple"}},
                {"id":"newtab@mozilla.org","type":"extension","location":"app-profile"},
                {"id":"b@example","type":"theme","location":"app-profile"},
                {"id":"c@example","type":"extension","location":"app-builtin"}
            ]}"#,
        );
        write(
            root.path(),
            "Mozilla/Firefox/Profiles/x2.broken/extensions.json",
            "?",
        );
        let found = of_windows(root.path(), root.path());
        assert_eq!(found.profiles.len(), 1);
        assert_eq!(found.profiles[0].profile, "default-release");
        assert_eq!(
            found.profiles[0].extensions,
            [BrowserExtension {
                name: "Maple".into(),
                version: Some("2".into()),
                is_on: Some(false),
            }]
        );
        assert_eq!(found.unreadable.len(), 1);
    }
}
