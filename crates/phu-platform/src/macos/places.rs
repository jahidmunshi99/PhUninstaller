//! Where macOS apps leave files, and what is protected.

use phu_core::matching::rules::PlaceKind;
use phu_core::model::target::Target;
use phu_core::platform::{LeftoverPlace, Surroundings};
use phu_core::safety::paths::{Exception, Protection};
use phu_core::safety::text::Style;

use crate::cleanup::{PLUG_INS, installers_in};

/// The receipts of installer packages. The one exception, see the safety model.
const RECEIPTS: &str = "/private/var/db/receipts";

/// Folders of macOS whose names do not say so. Nobody removed their owner.
const KNOWN: &[&str] = &[
    "Accounts",
    "AddressBook",
    "Animoji",
    "App Store",
    "Apple",
    "AppleMediaServices",
    "askpermissiond",
    "Audio",
    "BackgroundTaskManagementAgent",
    "Baseband",
    "BTServer",
    "CallHistoryDB",
    "CallHistoryTransactions",
    "Caches",
    "ClipServices",
    "CloudDocs",
    "CloudKit",
    "ConfigurationProfiles",
    "ControlCenter",
    "CoreParsec",
    "CoreSimulator",
    "CrashReporter",
    "DiagnosticReports",
    "DifferentialPrivacy",
    "DiscRecording",
    "DiskImages",
    "Dock",
    "FaceTime",
    "FamilyCircle",
    "familycircled",
    "FileProvider",
    "GameKit",
    "GeoServices",
    "GPUBundles",
    "hidfw-crashlogs",
    "homeenergyd",
    "iCloud",
    "icdd",
    "identityservicesd",
    "iLifeAssetManagement",
    "iLifeMediaBrowser",
    "Knowledge",
    "locationaccessstored",
    "Metadata",
    "MobileSync",
    "networkserviceproxy",
    "NotificationCenter",
    "PassKit",
    "PrivacyPreservingMeasurement",
    "ProApps",
    "Quick Look",
    "Script Editor",
    "SiriTTS",
    "SubmitDiagInfo",
    "SyncServices",
    "TelephonyUtilities",
    "transparencyd",
    "Ubiquity",
    "videosubscriptionsd",
    "WindowServer",
    "Xsan",
];

/// Everything the engine needs to know about the Mac of this user.
pub fn surroundings(home: &str, own: Vec<String>) -> Surroundings {
    let library = format!("{home}/Library");
    let mut places = Vec::new();
    let mut add = |folder: &str, names: &[&str], kind| {
        places.extend(names.iter().map(|name| LeftoverPlace {
            target: Target::File(format!("{folder}/{name}").into()),
            kind,
        }));
    };
    use PlaceKind::{AppData, Identifiers, Starters};
    add(
        &library,
        &["Application Support", "Caches", "Logs"],
        AppData,
    );
    add(
        &library,
        &[
            "Preferences",
            "Preferences/ByHost",
            "Containers",
            "Group Containers",
            "Application Scripts",
            "Saved Application State",
            "HTTPStorages",
            "WebKit",
            "Cookies",
        ],
        Identifiers,
    );
    add(&library, &["LaunchAgents"], Starters);
    add(
        "/Library",
        &["Application Support", "Caches", "Logs"],
        AppData,
    );
    add(
        "/Library",
        &["Preferences", "PrivilegedHelperTools"],
        Identifiers,
    );
    add("/Library", &["LaunchAgents", "LaunchDaemons"], Starters);
    add("/private/var/db", &["receipts"], Identifiers);

    let mut folders: Vec<String> = places
        .iter()
        .map(|place| place.target.to_string())
        .filter(|path| path != RECEIPTS)
        .collect();
    folders.extend(["/Applications".into(), "/Applications/Utilities".into()]);
    // The places for plug-ins stay, like all other places.
    for (_, path, _) in PLUG_INS {
        folders.extend([format!("/Library/{path}"), format!("{library}/{path}")]);
    }
    folders.extend([home.into(), format!("{home}/Applications")]);

    let mut trees: Vec<String> = [
        "/System",
        "/bin",
        "/sbin",
        "/usr",
        "/Library/Apple",
        "/private/etc",
        "/private/var",
    ]
    .map(Into::into)
    .into();
    trees.extend(
        [
            ".Trash",
            ".ssh",
            ".gnupg",
            "Desktop",
            "Documents",
            "Downloads",
            "Movies",
            "Music",
            "Pictures",
            "Library/CloudStorage",
            "Library/Keychains",
            "Library/Mobile Documents",
        ]
        .map(|name| format!("{home}/{name}")),
    );
    Surroundings {
        places,
        protection: Protection {
            style: Style::Unix,
            folders,
            trees,
            exceptions: vec![
                Exception {
                    folder: RECEIPTS.into(),
                    endings: &[],
                },
                installers_in(&format!("{home}/Downloads")),
            ],
            profiles: "/Users".into(),
            home: home.into(),
            own,
        },
        known: KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use phu_core::safety::paths::{Facts, check};

    use super::*;

    #[test]
    fn no_place_itself_can_be_removed() {
        let around = surroundings("/Users/sam", Vec::new());
        for place in &around.places {
            let text = place.target.to_string();
            let verdict = |text: &str| {
                let facts = Facts {
                    real: Some(text.into()),
                    ..Facts::default()
                };
                check(text, &around.protection, &facts, &[])
            };
            assert!(verdict(&text).is_err(), "{text}");
            assert_eq!(verdict(&format!("{text}/com.example")), Ok(()), "{text}");
        }
    }
}
