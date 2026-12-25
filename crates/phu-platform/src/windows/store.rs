//! Microsoft Store apps and other packages.
//! <https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager>

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Once;

use phu_core::error::{EngineError, ErrorCode};
use phu_core::model::app::{App, AppId, AppSource, Location, Scope};
use phu_core::platform::AppsFound;
use time::OffsetDateTime;
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Foundation::Size;
use windows::Management::Deployment::PackageManager;
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::CoIncrementMTAUsage;
use windows::core::{HSTRING, Result};

const LOGO: f32 = 64.0;
/// A logo larger than this is not a small picture.
const MAX_LOGO_BYTES: u64 = 1024 * 1024;
/// Seconds from 1601, where Windows starts to count, to 1970.
const SECONDS_TO_1970: i64 = 11_644_473_600;

/// Lets every thread of this program use the package list.
#[allow(unsafe_code)]
pub fn join_apartment() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: it has no conditions. It is called once and holds until the program ends.
        if let Err(error) = unsafe { CoIncrementMTAUsage() } {
            tracing::warn!(%error, "The package list may not work");
        }
    });
}

/// The packages of the current user that have a place in the Start menu.
pub fn packages() -> std::result::Result<AppsFound, EngineError> {
    join_apartment();
    let unreadable = |error: windows::core::Error| {
        EngineError::new(ErrorCode::AppsUnreadable, error.to_string())
    };
    // An empty name means the current user, and needs no administrator rights.
    let packages = PackageManager::new()
        .and_then(|manager| manager.FindPackagesByUserSecurityId(&HSTRING::new()))
        .map_err(unreadable)?;
    let mut found = AppsFound::default();
    for package in packages {
        match read(&package) {
            Ok((app, false)) => found.apps.push(app),
            Ok((app, true)) => {
                found.hidden += 1;
                found.hidden_apps.push(app);
            }
            Err(error) => {
                tracing::warn!(%error, "A package could not be read");
                found.unreadable += 1;
            }
        }
    }
    Ok(found)
}

/// The names of all packages of the user, by their family names. Those of Windows are in it too.
///
/// # Errors
///
/// `AppsUnreadable` if Windows does not list them.
pub fn shown_names() -> std::result::Result<HashMap<String, String>, EngineError> {
    join_apartment();
    let packages = PackageManager::new()
        .and_then(|manager| manager.FindPackagesByUserSecurityId(&HSTRING::new()))
        .map_err(|error| EngineError::new(ErrorCode::AppsUnreadable, error.to_string()))?;
    let name = |package: Package| -> Result<(String, String)> {
        let family = package.Id()?.FamilyName()?.to_string_lossy();
        let shown = package
            .DisplayName()
            .map(|name| name.to_string_lossy())
            .ok()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| family.clone());
        Ok((family, shown))
    };
    Ok(packages
        .into_iter()
        .filter_map(|it| name(it).ok())
        .collect())
}

/// Reads one package, and if it is hidden: parts of Windows and parts of other packages.
fn read(package: &Package) -> Result<(App, bool)> {
    let is_part = package.IsFramework()? || package.IsResourcePackage()? || package.IsOptional()?;
    let is_hidden = is_part
        || package.SignatureKind()? == PackageSignatureKind::System
        || package.GetAppListEntries()?.Size()? == 0;
    let id = package.Id()?;
    let version = id.Version()?;
    let family = id.FamilyName()?.to_string_lossy();
    let text = |text: Result<HSTRING>| {
        text.ok()
            .map(|text| text.to_string_lossy())
            .filter(|text| !text.is_empty())
    };
    let installed = package.InstalledDate().ok().and_then(|date| {
        let seconds = date.universal_time / 10_000_000 - SECONDS_TO_1970;
        let day = OffsetDateTime::from_unix_timestamp(seconds).ok()?.date();
        (day.year() >= 1990).then(|| day.to_string())
    });
    let app = App {
        id: AppId::new(AppSource::WindowsStore, Scope::CurrentUser, &family),
        // The shown name of a hidden package has to be looked up in it, which is slow.
        name: (!is_hidden)
            .then(|| text(package.DisplayName()))
            .flatten()
            .unwrap_or_else(|| family.clone()),
        source: AppSource::WindowsStore,
        scope: Scope::CurrentUser,
        version: Some(format!(
            "{}.{}.{}.{}",
            version.Major, version.Minor, version.Build, version.Revision
        )),
        publisher: text(package.PublisherDisplayName()),
        installed,
        // A package can use the folder of a program that is not from the Store.
        location: text(package.EffectiveExternalPath())
            .or_else(|| text(package.InstalledPath()))
            .map(|path| Location {
                path: PathBuf::from(path),
                is_recorded: true,
            }),
        identifier: Some(id.FullName()?.to_string_lossy()),
        recorded_size: None,
        icon: None,
        uninstall: None,
    };
    Ok((app, is_hidden))
}

/// The logo of a package, if Windows has it as a PNG picture.
pub fn logo(full_name: &str) -> Option<Vec<u8>> {
    join_apartment();
    let read = || -> Result<Vec<u8>> {
        let package = PackageManager::new()?
            .FindPackageByUserSecurityIdPackageFullName(&HSTRING::new(), &full_name.into())?;
        let size = Size {
            Width: LOGO,
            Height: LOGO,
        };
        let stream = package
            .GetLogoAsRandomAccessStreamReference(size)?
            .OpenReadAsync()?
            .join()?;
        let length = u32::try_from(stream.Size()?.min(MAX_LOGO_BYTES)).unwrap_or_default();
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        let loaded = reader.LoadAsync(length)?.join()?;
        let mut bytes = vec![0; loaded as usize];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    };
    read()
        .ok()
        .filter(|bytes| bytes.starts_with(b"\x89PNG\r\n\x1a\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_has_a_readable_list() {
        // Only reads. Every Windows has packages, even if all of them are its own.
        let found = packages().unwrap();
        assert!(!found.apps.is_empty() || found.hidden > 0);
        for app in &found.apps {
            assert!(app.location.is_some(), "{} has a folder", app.name);
        }
    }
}
