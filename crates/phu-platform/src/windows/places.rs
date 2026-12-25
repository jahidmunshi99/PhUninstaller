//! Where Windows apps leave files, and what is protected.

use crate::cleanup::installers_in;
use phu_core::matching::rules::PlaceKind;
use phu_core::model::target::{Hive, RegistryKey, Target};
use phu_core::platform::{LeftoverPlace, Surroundings};
use phu_core::safety::paths::Protection;
use phu_core::safety::text::Style;

/// The folders of one computer. Windows names them, because each can be on another drive.
#[derive(Debug, Clone)]
pub struct Folders {
    /// The profile of the user.
    pub profile: String,
    /// The folder with all profiles.
    pub profiles: String,
    /// `AppData\Roaming`
    pub roaming: String,
    /// `AppData\Local`
    pub local: String,
    /// `AppData\LocalLow`
    pub local_low: String,
    /// `ProgramData`
    pub program_data: String,
    /// `Program Files`, and the one for 32-bit programs.
    pub program_files: Vec<String>,
    /// The Start menu of the user and of all users.
    pub start_menus: Vec<String>,
    /// The folder of Windows.
    pub windows: String,
    /// Documents, pictures and other folders with the user's own files, also OneDrive.
    pub personal: Vec<String>,
    /// The folder for downloads, if Windows names one.
    pub downloads: Option<String>,
}

/// Folders in the data folders that hold data of Windows or of many apps.
const SYSTEM_NAMES: &[&str] = &["Microsoft", "Packages", "Programs", "Temp", "Package Cache"];

/// Folders of Windows, of drivers and of parts that many apps share. Nobody removed their owner.
const KNOWN: &[&str] = &[
    "AMD",
    "AppDataLow",
    "Application Data",
    "Classes",
    "Clients",
    "Comms",
    "Common Files",
    "ConnectedDevicesPlatform",
    "CrashDumps",
    "D3DSCache",
    "DBG",
    "DefaultUserEnvironment",
    "Diagnostics",
    "dotnet",
    "ElevatedDiagnostics",
    "GroupPolicy",
    "History",
    "Hyper-V",
    "INetCache",
    "IconCache",
    "Identities",
    "Intel",
    "Internet Explorer",
    "Khronos",
    "Microsoft",
    "Microsoft.NET",
    "MicrosoftEdge",
    "ModifiableWindowsApps",
    "MSBuild",
    "NVIDIA",
    "NVIDIA Corporation",
    "ODBC",
    "OEM",
    "OneDrive",
    "OpenSSH",
    "Package Cache",
    "PackageManagement",
    "Packages",
    "Partner",
    "PeerDistRepub",
    "PlaceholderTileLogoFolder",
    "Policies",
    "Programs",
    "Publishers",
    "Realtek",
    "Reference Assemblies",
    "RegisteredApplications",
    "regid.1991-06.com.microsoft",
    "SoftwareDistribution",
    "ssh",
    "Start Menu",
    "SyncIntegrationClients",
    "Temp",
    "Templates",
    "Temporary Internet Files",
    "Uninstall Information",
    "USOPrivate",
    "USOShared",
    "VirtualStore",
    "Windows",
    "Windows Defender",
    "Windows Defender Advanced Threat Protection",
    "Windows Mail",
    "Windows Media Player",
    "Windows NT",
    "Windows Photo Viewer",
    "Windows Portable Devices",
    "Windows Security",
    "Windows Sidebar",
    "WindowsApps",
    "WindowsHolographicDevices",
    "WindowsPowerShell",
    "WOW6432Node",
];

/// Secrets of the user, below `Microsoft` in the data folders.
const SECRETS: &[&str] = &[
    "Credentials",
    "Crypto",
    "Protect",
    "SystemCertificates",
    "Vault",
];

/// Everything the engine needs to know about this computer.
pub fn surroundings(folders: &Folders, own: Vec<String>) -> Surroundings {
    let inside = |folder: &str, name: &str| format!("{folder}\\{name}");
    let data = [
        &folders.roaming,
        &folders.local,
        &folders.local_low,
        &folders.program_data,
    ];

    let file = |path: &str, kind| LeftoverPlace {
        target: Target::File(path.into()),
        kind,
    };
    let key = |hive, is_32_bit| LeftoverPlace {
        target: Target::RegistryKey(RegistryKey {
            hive,
            is_32_bit,
            path: "SOFTWARE".into(),
        }),
        kind: PlaceKind::Registry,
    };
    let mut places: Vec<LeftoverPlace> = data
        .iter()
        .map(|path| file(path, PlaceKind::AppData))
        .collect();
    places.push(file(
        &inside(&folders.local, "Packages"),
        PlaceKind::Identifiers,
    ));
    places.push(file(
        &inside(&folders.local, "Programs"),
        PlaceKind::Programs,
    ));
    places.extend(
        folders
            .program_files
            .iter()
            .map(|path| file(path, PlaceKind::Programs)),
    );
    places.extend(
        folders
            .start_menus
            .iter()
            .map(|path| file(path, PlaceKind::Starters)),
    );
    places.extend([
        key(Hive::CurrentUser, false),
        key(Hive::AllUsers, false),
        key(Hive::AllUsers, true),
    ]);

    let mut protected = vec![folders.profile.clone()];
    let mut trees = vec![folders.windows.clone()];
    for folder in data {
        protected.extend(SYSTEM_NAMES.iter().map(|name| inside(folder, name)));
        protected.push(format!("{folder}\\Microsoft\\Windows"));
        trees.extend(
            SECRETS
                .iter()
                .map(|name| format!("{folder}\\Microsoft\\{name}")),
        );
    }
    for folder in &folders.program_files {
        protected.push(inside(folder, "Common Files"));
        trees.push(inside(folder, "WindowsApps"));
    }
    protected.extend(folders.start_menus.iter().cloned());
    if let Some(drive) = folders.windows.get(..2) {
        trees.push(inside(drive, "System Volume Information"));
        trees.push(inside(drive, "$Recycle.Bin"));
    }
    trees.extend(folders.personal.iter().cloned());
    trees.extend([".ssh", ".gnupg"].map(|name| inside(&folders.profile, name)));

    Surroundings {
        places,
        protection: Protection {
            style: Style::Windows,
            folders: protected,
            trees,
            exceptions: folders
                .downloads
                .iter()
                .map(|it| installers_in(it))
                .collect(),
            profiles: folders.profiles.clone(),
            home: folders.profile.clone(),
            own,
        },
        known: KNOWN,
    }
}

impl Folders {
    /// Asks Windows. `None` if it does not name one of them.
    #[cfg(windows)]
    pub fn of_this_computer() -> Option<Self> {
        use windows::Win32::UI::Shell::{
            FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads,
            FOLDERID_LocalAppData, FOLDERID_LocalAppDataLow, FOLDERID_Music, FOLDERID_Pictures,
            FOLDERID_Profile, FOLDERID_ProgramData, FOLDERID_ProgramFiles,
            FOLDERID_ProgramFilesX86, FOLDERID_Programs, FOLDERID_PublicDesktop,
            FOLDERID_RoamingAppData, FOLDERID_SkyDrive, FOLDERID_UserProfiles, FOLDERID_Videos,
            FOLDERID_Windows,
        };

        use super::shared::known_folder;

        let profile = known_folder(&FOLDERID_Profile)?;
        // Where a folder was moved to another place, the old one is protected too.
        let mut personal: Vec<String> = [
            "Desktop",
            "Documents",
            "Downloads",
            "Music",
            "Pictures",
            "Videos",
            "OneDrive",
        ]
        .map(|name| format!("{profile}\\{name}"))
        .into();
        personal.extend(
            [
                &FOLDERID_Desktop,
                &FOLDERID_PublicDesktop,
                &FOLDERID_Documents,
                &FOLDERID_Downloads,
                &FOLDERID_Music,
                &FOLDERID_Pictures,
                &FOLDERID_Videos,
                &FOLDERID_SkyDrive,
            ]
            .into_iter()
            .filter_map(known_folder),
        );
        let mut program_files = vec![
            known_folder(&FOLDERID_ProgramFiles)?,
            known_folder(&FOLDERID_ProgramFilesX86)?,
        ];
        program_files.dedup();
        Some(Self {
            profiles: known_folder(&FOLDERID_UserProfiles)?,
            roaming: known_folder(&FOLDERID_RoamingAppData)?,
            local: known_folder(&FOLDERID_LocalAppData)?,
            local_low: known_folder(&FOLDERID_LocalAppDataLow)?,
            program_data: known_folder(&FOLDERID_ProgramData)?,
            program_files,
            start_menus: vec![
                known_folder(&FOLDERID_Programs)?,
                known_folder(&FOLDERID_CommonPrograms)?,
            ],
            windows: known_folder(&FOLDERID_Windows)?,
            personal,
            downloads: known_folder(&FOLDERID_Downloads),
            profile,
        })
    }

    /// The folders of a made-up user, for tests on every system.
    pub fn made_up() -> Self {
        let profile = r"C:\Users\Sam";
        let menu = r"Microsoft\Windows\Start Menu\Programs";
        Self {
            profile: profile.into(),
            profiles: r"C:\Users".into(),
            roaming: format!(r"{profile}\AppData\Roaming"),
            local: format!(r"{profile}\AppData\Local"),
            local_low: format!(r"{profile}\AppData\LocalLow"),
            program_data: r"C:\ProgramData".into(),
            program_files: vec![r"C:\Program Files".into(), r"C:\Program Files (x86)".into()],
            start_menus: vec![
                format!(r"{profile}\AppData\Roaming\{menu}"),
                format!(r"C:\ProgramData\{menu}"),
            ],
            windows: r"C:\Windows".into(),
            personal: ["Desktop", "Documents", "Downloads", "OneDrive"]
                .map(|name| format!(r"{profile}\{name}"))
                .into(),
            downloads: Some(format!(r"{profile}\Downloads")),
        }
    }
}

#[cfg(test)]
mod tests {
    use phu_core::safety::Refusal;
    use phu_core::safety::paths::{Facts, check};

    use super::*;

    #[test]
    fn no_place_itself_can_be_removed() {
        let around = surroundings(&Folders::made_up(), Vec::new());
        for place in &around.places {
            let Target::File(path) = &place.target else {
                continue;
            };
            let text = path.to_str().unwrap();
            let verdict = |text: &str| {
                let facts = Facts {
                    real: Some(text.into()),
                    ..Facts::default()
                };
                check(text, &around.protection, &facts, &[])
            };
            assert!(verdict(text).is_err(), "{text}");
            assert_eq!(verdict(&format!("{text}\\Example")), Ok(()), "{text}");
        }
        let secret = r"C:\Users\Sam\AppData\Roaming\Microsoft\Protect\x";
        let facts = Facts {
            real: Some(secret.into()),
            ..Facts::default()
        };
        assert_eq!(
            check(secret, &around.protection, &facts, &[]),
            Err(Refusal::ProtectedTree)
        );
    }

    #[cfg(windows)]
    #[test]
    fn this_computer_names_all_its_folders() {
        // Only asks for the names.
        assert!(Folders::of_this_computer().is_some());
    }
}
