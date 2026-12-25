//! Newer versions of Windows apps. WinGet is asked through its own interface and not through the
//! text of its command, because that is translated and cuts long names.
//! <https://github.com/microsoft/winget-cli/blob/master/src/Microsoft.Management.Deployment/PackageManager.idl>

use std::cmp::Ordering;

use phu_core::features::updates::{Checked, UpdateSource};
use phu_core::features::versions::compare;
use phu_core::model::app::{App, AppSource};

/// What WinGet says about one installed app that its list knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Package {
    /// The names of its keys in the registry.
    pub codes: Vec<String>,
    /// The names of its Store packages, without a version.
    pub families: Vec<String>,
    /// The version that it found on this computer.
    pub installed: String,
    /// The newest version.
    pub newest: String,
    /// If that is newer.
    pub is_newer: bool,
    /// The page of the publisher.
    pub page: Option<String>,
}

/// Finds the app of each package. If several have the same key, the version decides.
pub fn of_apps(apps: &[App], packages: Vec<Package>) -> Vec<Checked> {
    packages
        .into_iter()
        // WinGet calls everything newer than a version that it does not know.
        .filter(|it| !it.newest.is_empty() && !it.installed.eq_ignore_ascii_case("unknown"))
        .filter_map(|it| {
            let same: Vec<_> = apps.iter().filter(|app| is_same(app, &it)).collect();
            let app = match &same[..] {
                [app] => app,
                several => {
                    let mut same = several
                        .iter()
                        .filter(|app| app.version.as_deref() == Some(&it.installed));
                    let app = same.next()?;
                    if same.next().is_some() {
                        return None;
                    }
                    app
                }
            };
            Some(Checked {
                app: app.id.clone(),
                newest: it.newest,
                is_newer: it.is_newer,
                source: UpdateSource::WinGet,
                page: it.page,
            })
        })
        .collect()
}

/// WinGet offers no update when it could not install it over the old version, for example because
/// the newest PowerShell has no MSI any more. It is a newer version all the same.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_newer(is_offered: bool, installed: &str, newest: &str) -> bool {
    is_offered || compare(newest, installed) == Ordering::Greater
}

fn is_same(app: &App, package: &Package) -> bool {
    let Some(name) = &app.identifier else {
        return false;
    };
    if app.source == AppSource::WindowsStore {
        let family = family(name);
        return package
            .families
            .iter()
            .any(|it| Some(it.to_lowercase()) == family);
    }
    package
        .codes
        .iter()
        .any(|it| it.to_lowercase() == name.to_lowercase())
}

/// `Name_1.0.0.0_x64__publisher` belongs to the family `Name_publisher`.
fn family(full_name: &str) -> Option<String> {
    let (name, _) = full_name.split_once('_')?;
    let (_, publisher) = full_name.rsplit_once('_')?;
    Some(format!("{name}_{publisher}").to_lowercase())
}

#[cfg(windows)]
pub use asking::look;

#[cfg(windows)]
mod asking {
    use std::sync::mpsc::{RecvTimeoutError, channel};
    use std::thread;
    use std::time::{Duration, Instant};

    use phu_core::features::updates::{UpdateSource, UpdatesFound};
    use phu_core::model::app::App;
    use windows::Win32::System::Com::{
        CLSCTX_ALLOW_LOWER_TRUST_REGISTRATION, CLSCTX_LOCAL_SERVER, CoCreateInstance,
    };
    use windows::core::{GUID, Interface, Result};

    use super::super::store::join_apartment;
    use super::super::winget_bindings::{
        CatalogPackage, CompositeSearchBehavior, ConnectResultStatus,
        CreateCompositePackageCatalogOptions, FindPackagesOptions, FindPackagesResultStatus,
        IPackageVersionInfo4, PackageManager, PackageVersionInfo, PredefinedPackageCatalog,
    };
    use super::{Package, is_newer, of_apps};

    /// The names of the classes that WinGet offers to other programs, as in Microsoft's own
    /// PowerShell module.
    const PACKAGE_MANAGER: GUID = GUID::from_u128(0xC53A4F16_787E_42A4_B304_29EFFB4BF597);
    const FIND_OPTIONS: GUID = GUID::from_u128(0x572DED96_9C60_4526_8F92_EE7D91D38C1A);
    const CATALOG_OPTIONS: GUID = GUID::from_u128(0x526534B8_7E46_47C8_8416_B1685C327D37);

    /// The first time WinGet downloads its list.
    const LIMIT: Duration = Duration::from_secs(120);

    /// Asks WinGet about all apps. It cannot be stopped, so after a cancel nobody waits for it.
    pub fn look(apps: &[App], is_cancelled: &(dyn Fn() -> bool + Sync)) -> UpdatesFound {
        let (sender, receiver) = channel();
        thread::spawn(move || {
            // Fails only if nobody waits any more.
            let _ = sender.send(packages());
        });
        let end = Instant::now() + LIMIT;
        loop {
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(packages)) => {
                    return UpdatesFound {
                        checked: of_apps(apps, packages),
                        failed: Vec::new(),
                    };
                }
                Ok(Err(error)) => tracing::warn!(%error, "WinGet did not answer"),
                Err(RecvTimeoutError::Timeout) if Instant::now() < end && !is_cancelled() => {
                    continue;
                }
                Err(error) => tracing::warn!(%error, "WinGet took too long"),
            }
            return UpdatesFound {
                checked: Vec::new(),
                failed: vec![UpdateSource::WinGet],
            };
        }
    }

    #[allow(unsafe_code)]
    fn create<T: Interface>(class: &GUID) -> Result<T> {
        // SAFETY: the threads of this program are in an apartment, see `join_apartment`.
        // The last flag is needed when PhUninstaller runs as administrator.
        unsafe {
            CoCreateInstance(
                class,
                None,
                CLSCTX_LOCAL_SERVER | CLSCTX_ALLOW_LOWER_TRUST_REGISTRATION,
            )
        }
    }

    /// The installed apps that WinGet's own list knows.
    fn packages() -> Result<Vec<Package>> {
        join_apartment();
        let failed =
            |text: &str| windows::core::Error::new(windows::Win32::Foundation::E_FAIL, text);
        let manager: PackageManager = create(&PACKAGE_MANAGER)?;
        // Only the list of WinGet. The Store has terms that the user would have to accept.
        let list =
            manager.GetPredefinedPackageCatalog(PredefinedPackageCatalog::OpenWindowsCatalog)?;
        let options: CreateCompositePackageCatalogOptions = create(&CATALOG_OPTIONS)?;
        options.Catalogs()?.Append(&list)?;
        options.SetCompositeSearchBehavior(CompositeSearchBehavior::LocalCatalogs)?;
        let answer = manager.CreateCompositePackageCatalog(&options)?.Connect()?;
        if answer.Status()? != ConnectResultStatus::Ok {
            return Err(failed("its list did not open"));
        }
        let everything: FindPackagesOptions = create(&FIND_OPTIONS)?;
        let found = answer.PackageCatalog()?.FindPackages(&everything)?;
        if found.Status()? != FindPackagesResultStatus::Ok || found.WasLimitExceeded()? {
            return Err(failed("it did not list the installed apps"));
        }
        let matches = found.Matches()?;
        let mut packages = Vec::new();
        for index in 0..matches.Size()? {
            let package = matches.GetAt(index)?.CatalogPackage()?;
            // Without a newest version WinGet found the app here, but does not know it.
            if let Ok(newest) = package.DefaultInstallVersion() {
                packages.push(read(&package, &newest)?);
            }
        }
        Ok(packages)
    }

    fn read(package: &CatalogPackage, newest: &PackageVersionInfo) -> Result<Package> {
        let installed = package.InstalledVersion()?;
        let texts = |list: windows_collections::IVectorView<windows::core::HSTRING>| {
            (0..list.Size()?)
                .map(|index| Ok(list.GetAt(index)?.to_string_lossy()))
                .collect::<Result<Vec<_>>>()
        };
        let (here, there) = (installed.Version()?, newest.Version()?);
        let is_newer = is_newer(package.IsUpdateAvailable()?, &here, &there);
        Ok(Package {
            codes: texts(installed.ProductCodes()?)?,
            families: texts(installed.PackageFamilyNames()?)?,
            installed: here,
            newest: there,
            is_newer,
            page: is_newer.then(|| page(newest)).flatten(),
        })
    }

    fn page(version: &PackageVersionInfo) -> Option<String> {
        let about = version
            .cast::<IPackageVersionInfo4>()
            .and_then(|it| it.GetCatalogPackageMetadata())
            .ok()?;
        let is_page = |it: &String| it.starts_with("https://");
        let package = about.PackageUrl().ok().filter(is_page);
        package.or_else(|| about.PublisherUrl().ok().filter(is_page))
    }
}

#[cfg(test)]
mod tests {
    use phu_core::model::app::Scope;

    use super::*;
    use crate::fake;

    #[test]
    fn a_newer_version_counts_even_if_winget_cannot_install_it() {
        assert!(is_newer(false, "7.6.11.0", "7.7.1.0"));
        assert!(is_newer(true, "py314_26", "py315_27"));
        assert!(!is_newer(false, "24.0.1", "24.0.1"));
        assert!(!is_newer(false, "1.0", "1.0.0"));
        assert!(!is_newer(false, "2.0", "1.9"));
    }

    #[test]
    fn packages_belong_to_the_app_with_the_same_key() {
        let app = |name: &str, scope, version: &str| App {
            version: Some(version.into()),
            ..fake::app(name, scope, None)
        };
        let store = App {
            source: AppSource::WindowsStore,
            identifier: Some("Harbor.Phone_1.2.0.0_x64__abc123".into()),
            ..app("Phone", Scope::CurrentUser, "1.2.0.0")
        };
        let apps = [
            app("{ABC-1}", Scope::AllUsers, "1.0"),
            store,
            app("Twice", Scope::AllUsers, "1.0"),
            app("Twice", Scope::CurrentUser, "2.0"),
            app("Same", Scope::AllUsers, "1.0"),
            app("Same", Scope::CurrentUser, "1.0"),
            app("Secret", Scope::AllUsers, "1.0"),
            app("Other", Scope::AllUsers, "1.0"),
        ];
        let package = |code: &str, installed: &str| Package {
            codes: vec![code.into()],
            installed: installed.into(),
            newest: "3.0".into(),
            is_newer: true,
            ..Package::default()
        };
        let found = of_apps(
            &apps,
            vec![
                package("{abc-1}", "1.0"),
                Package {
                    families: vec!["harbor.phone_abc123".into()],
                    ..package("x", "1.2.0.0")
                },
                package("Twice", "2.0"),
                package("Same", "1.0"),
                package("Secret", "Unknown"),
                package("Not in our list", "1.0"),
            ],
        );
        let ids: Vec<_> = found.iter().map(|it| &it.app).collect();
        assert_eq!(ids, [&apps[0].id, &apps[1].id, &apps[3].id]);
    }
}
