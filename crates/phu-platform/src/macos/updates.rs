//! Newer versions of Mac apps. An app from the App Store is looked up there. The others are asked
//! about at their own address, and what is left is compared with the list of Homebrew.

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{cmp, thread};

use phu_core::features::updates::{Checked, UpdateSource, UpdatesFound};
use phu_core::features::versions::{compare, is_plain};
use phu_core::model::app::{App, AppSource};
use serde::Deserialize;
use serde_json::Value;

use super::appcast;

/// <https://formulae.brew.sh/docs/api/>. The whole list, so that Homebrew does not learn which apps
/// are installed.
const CASKS: &str = "https://formulae.brew.sh/api/cask.json";
/// <https://performance-partners.apple.com/search-api>
const STORE: &str = "https://itunes.apple.com/lookup?entity=macSoftware";
const THREADS: usize = 4;
/// So that the address does not get too long.
const APPS_IN_ONE_QUESTION: usize = 50;

/// What the check needs to know, and how it asks.
pub struct World<'a> {
    /// Reads a text from the internet.
    pub fetch: &'a (dyn Fn(&str) -> io::Result<String> + Sync),
    /// The version of macOS.
    pub system: &'a str,
    /// The country of the user, as two letters.
    pub country: &'a str,
    /// If the user wants to stop.
    pub is_cancelled: &'a (dyn Fn() -> bool + Sync),
}

/// Asks about all apps.
pub fn look(apps: &[App], world: &World) -> UpdatesFound {
    let mut found = UpdatesFound::default();
    let (from_store, others): (Vec<_>, Vec<_>) = apps
        .iter()
        .partition(|app| app.source == AppSource::MacAppStore);
    for apps in from_store.chunks(APPS_IN_ONE_QUESTION) {
        match in_store(apps, world) {
            Ok(checked) => found.checked.extend(checked),
            Err(error) => {
                tracing::warn!(%error, "The App Store did not answer");
                found.failed = vec![UpdateSource::AppStore];
            }
        }
    }
    let mut known = ask_feeds(&others, world);
    // Most feeds name no page, but Homebrew may know it.
    let rest: Vec<_> = others
        .into_iter()
        .filter(|app| {
            let own = known.iter().find(|it| it.app == app.id);
            own.is_none_or(|it| it.is_newer && it.page.is_none())
        })
        .collect();
    if !rest.is_empty() && !(world.is_cancelled)() {
        match (world.fetch)(CASKS).and_then(|list| in_casks(&rest, &list)) {
            Ok(checked) => {
                for it in checked {
                    match known.iter_mut().find(|own| own.app == it.app) {
                        Some(own) => own.page = it.page,
                        None => known.push(it),
                    }
                }
            }
            Err(error) => {
                tracing::warn!(%error, "Homebrew did not answer");
                found.failed.push(UpdateSource::Homebrew);
            }
        }
    }
    found.checked.extend(known);
    found
}

/// Asks the app's own address, a few apps at the same time.
fn ask_feeds(apps: &[&App], world: &World) -> Vec<Checked> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                while !(world.is_cancelled)()
                    && let Some(app) = apps.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    if let Some(checked) = in_feed(app, world)
                        && let Ok(mut found) = found.lock()
                    {
                        found.push(checked);
                    }
                }
            });
        }
    });
    found.into_inner().unwrap_or_default()
}

fn in_feed(app: &App, world: &World) -> Option<Checked> {
    let info = app.location.as_ref()?.path.join("Contents/Info.plist");
    let info = plist::Value::from_file(info).ok()?;
    let text = |name| info.as_dictionary()?.get(name)?.as_string();
    let (feed, build) = (text("SUFeedURL")?, text("CFBundleVersion")?);
    let answer = (world.fetch)(feed.trim())
        .inspect_err(|error| tracing::debug!(%error, "An app's own address did not answer"))
        .ok()?;
    let newest = appcast::newest(&answer, build, world.system)?;
    Some(Checked {
        app: app.id.clone(),
        is_newer: compare(&newest.build, build) == cmp::Ordering::Greater,
        newest: newest.shown.unwrap_or(newest.build),
        source: UpdateSource::OwnFeed,
        page: newest.page,
    })
}

fn in_store(apps: &[&App], world: &World) -> io::Result<Vec<Checked>> {
    #[derive(Deserialize)]
    struct Answer {
        results: Vec<Entry>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Entry {
        kind: Option<String>,
        bundle_id: Option<String>,
        version: Option<String>,
        track_view_url: Option<String>,
        minimum_os_version: Option<String>,
    }
    let ids: Vec<_> = apps
        .iter()
        .filter_map(|app| app.identifier.as_deref())
        // Everything that Apple allows in an identifier.
        .filter(|id| {
            id.bytes()
                .all(|it| it.is_ascii_alphanumeric() || it == b'.' || it == b'-')
        })
        .collect();
    let address = format!(
        "{STORE}&country={}&bundleId={}",
        world.country,
        ids.join(",")
    );
    let answer: Answer = serde_json::from_str(&(world.fetch)(&address)?)?;
    Ok(answer
        .results
        .into_iter()
        // The same app for the iPhone has other versions.
        .filter(|it| it.kind.as_deref() == Some("mac-software"))
        .filter_map(|it| {
            let id = it.bundle_id?;
            let app = apps
                .iter()
                .find(|app| app.identifier.as_deref() == Some(&id))?;
            let (installed, newest) = (app.version.as_deref()?, it.version?);
            let fits = it
                .minimum_os_version
                .is_none_or(|least| compare(&least, world.system) != cmp::Ordering::Greater);
            Some(Checked {
                app: app.id.clone(),
                is_newer: fits && compare(&newest, installed) == cmp::Ordering::Greater,
                newest,
                source: UpdateSource::AppStore,
                page: it.track_view_url,
            })
        })
        .collect())
}

#[derive(Deserialize)]
struct Cask {
    token: String,
    version: String,
    homepage: Option<String>,
    #[serde(default)]
    disabled: bool,
    #[serde(default)]
    artifacts: Vec<Value>,
}

/// Compares with Homebrew's list. An app counts only if exactly one entry has a bundle of its name,
/// and if that entry does not speak of other identifiers.
fn in_casks(apps: &[&App], list: &str) -> io::Result<Vec<Checked>> {
    // One entry in a new form must not hide all the others.
    let list: Vec<Value> = serde_json::from_str(list)?;
    let mut by_bundle: HashMap<String, Vec<Cask>> = HashMap::new();
    for cask in list
        .into_iter()
        .filter_map(|it| serde_json::from_value::<Cask>(it).ok())
        // `firefox@beta` has the same bundle as `firefox`.
        .filter(|it| !it.disabled && !it.token.contains('@'))
    {
        if let [bundle] = &bundles(&cask)[..] {
            by_bundle.entry(bundle.clone()).or_default().push(cask);
        }
    }
    Ok(apps
        .iter()
        .filter_map(|app| {
            let bundle = app.location.as_ref()?.path.file_name()?.to_str()?;
            let [cask] = &by_bundle.get(bundle)?[..] else {
                return None;
            };
            let ids = identifiers(cask);
            let is_same = |id: &String| Some(&**id) == app.identifier.as_deref();
            if !ids.is_empty() && !ids.iter().any(is_same) {
                return None;
            }
            let installed = app.version.as_deref()?;
            // After the comma is something that only Homebrew needs.
            let newest = cask.version.split(',').next()?;
            if !is_plain(installed) || !is_plain(newest) {
                return None;
            }
            Some(Checked {
                app: app.id.clone(),
                is_newer: compare(newest, installed) == cmp::Ordering::Greater,
                newest: newest.into(),
                source: UpdateSource::Homebrew,
                page: cask.homepage.clone(),
            })
        })
        .collect())
}

/// The bundles that an entry installs, by the names that they get.
fn bundles(cask: &Cask) -> Vec<String> {
    let name = |path: &str| Some(Path::new(path).file_name()?.to_str()?.to_owned());
    cask.artifacts
        .iter()
        .filter_map(|artifact| {
            let app = artifact.get("app")?.as_array()?;
            let target = app
                .iter()
                .find_map(|it| it.get("target"))
                .or_else(|| artifact.get("target"))
                .and_then(Value::as_str);
            name(target.or_else(|| app.first()?.as_str())?)
        })
        .collect()
}

/// The identifiers of the apps that Homebrew closes before it removes an entry.
fn identifiers(cask: &Cask) -> Vec<String> {
    cask.artifacts
        .iter()
        .filter_map(|artifact| artifact.get("uninstall")?.as_array())
        .flatten()
        .filter_map(|step| step.get("quit"))
        .flat_map(|quit| match quit {
            Value::Array(all) => all.clone(),
            one => vec![one.clone()],
        })
        .filter_map(|it| it.as_str().map(Into::into))
        .collect()
}

/// The country in a name such as `en_BD` or `bn_BD@calendar=gregorian`.
pub fn country(locale: &str) -> Option<String> {
    let name = locale.trim().split('@').next()?;
    let country = name.rsplit(['_', '-']).next()?;
    (country.len() == 2 && name.len() > 2 && country.bytes().all(|it| it.is_ascii_uppercase()))
        .then(|| country.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use phu_core::model::app::Scope;

    use super::*;
    use crate::fake;

    fn app(folder: &Path, name: &str, id: &str, version: &str) -> App {
        App {
            identifier: Some(id.into()),
            version: Some(version.into()),
            source: AppSource::MacBundle,
            ..fake::app(
                name,
                Scope::AllUsers,
                Some(&folder.join(format!("{name}.app"))),
            )
        }
    }

    fn check(apps: &[App], answers: &[(&str, &str)]) -> UpdatesFound {
        let fetch = |address: &str| {
            answers
                .iter()
                .find(|(start, _)| address.starts_with(start))
                .map(|(_, text)| (*text).to_owned())
                .ok_or_else(|| io::Error::other("no answer"))
        };
        let world = World {
            fetch: &fetch,
            system: "15.2",
            country: "bd",
            is_cancelled: &|| false,
        };
        look(apps, &world)
    }

    fn text(found: &UpdatesFound, apps: &[App]) -> Vec<String> {
        apps.iter()
            .map(|app| {
                found.checked.iter().find(|it| it.app == app.id).map_or(
                    format!("{} -", app.name),
                    |it| {
                        let sign = if it.is_newer { '>' } else { '=' };
                        format!("{} {sign} {} {:?}", app.name, it.newest, it.source)
                    },
                )
            })
            .collect()
    }

    const LIST: &str = r#"[
        {"token":"harbor","version":"4.2,88","homepage":"https://example.com/harbor",
         "artifacts":[{"uninstall":[{"quit":["com.example.harbor","com.example.helper"]}]},{"app":["Harbor.app"]}]},
        {"token":"harbor@beta","version":"5.0","artifacts":[{"app":["Harbor.app"]}]},
        {"token":"stranger","version":"9","artifacts":[{"app":["Same Name.app"]},{"uninstall":[{"quit":"com.example.other"}]}]},
        {"token":"two-a","version":"9","artifacts":[{"app":["Two.app"]}]},
        {"token":"two-b","version":"8","artifacts":[{"app":["Two.app"]}]},
        {"token":"moving","version":"latest","artifacts":[{"app":["Moving.app"]}]},
        {"token":"gone","version":"9","disabled":true,"artifacts":[{"app":["Gone.app"]}]},
        {"token":"renamed","version":"3.0","artifacts":[{"app":["Old.app",{"target":"New.app"}]}]},
        {"token":"suite","version":"3.0","artifacts":[{"app":["Part.app"]},{"app":["Other.app"]}]},
        {"token":7}
    ]"#;

    #[test]
    fn homebrew_counts_only_if_it_surely_means_this_app() {
        let folder = Path::new("/Applications");
        let apps = [
            app(folder, "Harbor", "com.example.harbor", "4.1"),
            app(folder, "Same Name", "com.example.mine", "1.0"),
            app(folder, "Two", "com.example.two", "1.0"),
            app(folder, "Moving", "com.example.moving", "1.0"),
            app(folder, "Gone", "com.example.gone", "1.0"),
            app(folder, "New", "com.example.new", "3"),
            app(folder, "Part", "com.example.part", "1.0"),
            app(folder, "Unknown", "com.example.unknown", "1.0"),
        ];
        let found = check(&apps, &[(CASKS, LIST)]);
        assert_eq!(
            text(&found, &apps),
            [
                "Harbor > 4.2 Homebrew",
                "Same Name -",
                "Two -",
                "Moving -",
                "Gone -",
                "New = 3.0 Homebrew",
                "Part -",
                "Unknown -",
            ]
        );
        assert_eq!(found.failed, []);
        let odd = [app(folder, "Harbor", "com.example.harbor", "4.1 (12)")];
        assert_eq!(text(&check(&odd, &[(CASKS, LIST)]), &odd), ["Harbor -"]);
    }

    #[test]
    fn the_apps_own_address_comes_first() {
        let folder = tempfile::tempdir().unwrap();
        let apps =
            ["A", "B"].map(|name| app(folder.path(), name, &format!("com.example.{name}"), "1.0"));
        for app in &apps {
            let contents = app.location.as_ref().unwrap().path.join("Contents");
            fs::create_dir_all(&contents).unwrap();
            let info = format!(
                r#"<?xml version="1.0"?><plist version="1.0"><dict>
                <key>SUFeedURL</key><string>https://example.com/{}</string>
                <key>CFBundleVersion</key><string>100</string></dict></plist>"#,
                app.name
            );
            fs::write(contents.join("Info.plist"), info).unwrap();
        }
        let feed = r#"<rss><channel><item><sparkle:version>120</sparkle:version>
            <sparkle:shortVersionString>1.2</sparkle:shortVersionString></item></channel></rss>"#;
        let list = r#"[{"token":"b","version":"1.0","artifacts":[{"app":["B.app"]}]},
            {"token":"a","version":"9","homepage":"https://example.com","artifacts":[{"app":["A.app"]}]}]"#;
        let found = check(&apps, &[("https://example.com/A", feed), (CASKS, list)]);
        assert_eq!(text(&found, &apps), ["A > 1.2 OwnFeed", "B = 1.0 Homebrew"]);
        let own = found.checked.iter().find(|it| it.app == apps[0].id);
        assert_eq!(own.unwrap().page.as_deref(), Some("https://example.com"));
    }

    #[test]
    fn the_store_answers_only_for_its_own_apps() {
        let folder = Path::new("/Applications");
        let store = |name: &str| App {
            source: AppSource::MacAppStore,
            ..app(folder, name, &format!("com.example.{name}"), "2.0")
        };
        let apps = [store("newer"), store("phone"), store("future"), store("x")];
        let answer = r#"{"resultCount":3,"results":[
            {"kind":"mac-software","bundleId":"com.example.newer","version":"2.1","trackViewUrl":"https://apps.apple.com/x"},
            {"kind":"software","bundleId":"com.example.phone","version":"9"},
            {"kind":"mac-software","bundleId":"com.example.future","version":"3","minimumOsVersion":"26.0"}]}"#;
        let asked = "https://itunes.apple.com/lookup?entity=macSoftware&country=bd&bundleId=com.example.newer,com.example.phone,com.example.future,com.example.x";
        let found = check(&apps, &[(asked, answer)]);
        assert_eq!(
            text(&found, &apps),
            [
                "newer > 2.1 AppStore",
                "phone -",
                "future = 3 AppStore",
                "x -"
            ]
        );
        assert_eq!(found.failed, []);
    }

    #[test]
    fn no_answer_is_not_up_to_date() {
        let folder = Path::new("/Applications");
        let apps = [app(folder, "Harbor", "com.example.harbor", "4.1")];
        for answers in [&[][..], &[(CASKS, "<html>")]] {
            let found = check(&apps, answers);
            assert_eq!(found.checked, []);
            assert_eq!(found.failed, [UpdateSource::Homebrew]);
        }
    }

    #[test]
    fn the_country_is_read_from_the_language() {
        assert_eq!(country("en_BD\n").as_deref(), Some("bd"));
        assert_eq!(country("zh-Hans_CN@calendar=x").as_deref(), Some("cn"));
        for other in ["", "en", "BD", "en_419", "&x"] {
            assert_eq!(country(other), None);
        }
    }

    /// Shows if the real services still answer in the form that is read here. The apps are made up
    /// with old versions. The answers can fail for other reasons, so only a person starts it.
    #[test]
    #[ignore = "uses the internet"]
    fn the_real_services_answer() {
        let folder = tempfile::tempdir().unwrap();
        let bundle = folder.path().join("Feed.app/Contents");
        fs::create_dir_all(&bundle).unwrap();
        let info = r#"<?xml version="1.0"?><plist version="1.0"><dict>
            <key>SUFeedURL</key><string>https://rectangleapp.com/downloads/updates.xml</string>
            <key>CFBundleVersion</key><string>1</string></dict></plist>"#;
        fs::write(bundle.join("Info.plist"), info).unwrap();
        let from_store = |name, id| App {
            source: AppSource::MacAppStore,
            ..app(folder.path(), name, id, "1.0")
        };
        let apps = [
            app(folder.path(), "Feed", "com.example.feed", "0.1"),
            app(folder.path(), "Firefox", "org.mozilla.firefox", "1.0"),
            app(
                folder.path(),
                "Visual Studio Code",
                "com.microsoft.VSCode",
                "1.0",
            ),
            app(folder.path(), "Docker", "com.docker.docker", "1.0"),
            from_store("Telegram", "ru.keepcoder.Telegram"),
            from_store("Xcode", "com.apple.dt.Xcode"),
        ];
        let world = World {
            fetch: &crate::web::fetch,
            system: "99",
            country: "us",
            is_cancelled: &|| false,
        };
        let found = look(&apps, &world);
        for it in &found.checked {
            println!("{} {:?} {:?}", it.newest, it.source, it.page);
        }
        let known = text(&found, &apps);
        println!("{known:#?}");
        assert!(found.failed.is_empty(), "{:?}", found.failed);
        assert!(known.iter().all(|it| it.contains(" > ")), "{known:#?}");
    }
}
