# 07. Platforms

Facts marked **check** come from reading or general knowledge and must be tried on a real computer in the phase named, before code depends on them.

## Overview

| | Windows 11 x64 | macOS 15+, Apple silicon | Linux |
|---|---|---|---|
| In 1.0 | Yes | Yes | No, engine tests only |
| App list from | Registry, Store packages | `.app` bundles | apt, dnf, pacman, Flatpak, Snap, AppImage |
| Uninstall | The app's own uninstaller | Move the bundle to the Trash | Package manager |
| Bin | Recycle Bin | Trash | freedesktop.org trash |
| Administrator rights | Windows prompt (UAC) | System password window | polkit |

## Windows

### App list

| Source | Key or API | Scope |
|---|---|---|
| Programs, all users | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall` | All users |
| 32-bit programs | the same key under `SOFTWARE\WOW6432Node` | All users |
| Programs, own user | `HKCU\SOFTWARE\…\Uninstall` | Current user |
| Store apps | `PackageManager` in the Windows API | Current user |

- Hide entries without `DisplayName`, with `SystemComponent = 1`, or with `ParentKeyName`. Count them.
- Also hide updates (by `ReleaseType`), and entries without an uninstall command that Windows Installer does not manage. Windows Settings cannot remove those either.
- Store packages: hide frameworks, resource and optional packages, packages signed by the system, and packages without an entry in the Start menu.
- `InstallDate` has no fixed format. If it is not clearly a day, the day is unknown.
- `InstallLocation` is often empty. A folder guessed from the icon or uninstaller path may be used for the size and the icon. It counts as evidence E-03 only when the main program is inside it and it is not a shared folder such as `Program Files`.
- `EstimatedSize` is in KB and can be old. It is used if the folder cannot be measured, or if the folder was only worked out and is smaller, and then shown as "about".
- The signature is checked with `WinVerifyTrust`, only when an app is selected and without asking the internet if the certificate was revoked. It needs a program file, which is known only if the entry names one as its icon. Otherwise the signature is "could not be checked".
- Many entries, mostly from Windows Installer, record no icon. The list shows the first letter instead.
- Read icons with the Windows API in the engine. Starting PowerShell is slow and can flash a window.
- Start console programs with `CREATE_NO_WINDOW`.

### Uninstalling

| Installer | Know it by | Notes |
|---|---|---|
| MSI | `WindowsInstaller = 1` | `msiexec /x {code}`. Code 3010 means "restart needed" and is success. 1602 is cancelled |
| Inno Setup | `unins000.exe` | Starts a copy of itself and ends early. Wait for the whole process group |
| NSIS | `uninst*.exe` | Also continues from the temporary folder |
| Squirrel, Electron | `Update.exe --uninstall` | Own user, no administrator rights |
| Store | package | Removed through the API |

- The exit code is a hint. After the end, look at the `Uninstall` entry again, for up to 30 seconds.
- A process that starts through the Windows prompt is not a child of PhUninstaller, so a job object does not hold it. PhUninstaller watches the family of the process by its parent ids instead and waits until all of them ended, or until the app is out of the list for ten seconds.
- Never restart the computer. Tell the user when a restart is needed.

### Places for leftovers

`AppData\Roaming`, `AppData\Local`, `AppData\LocalLow`, `AppData\Local\Programs`, `ProgramData`, `Program Files`, `Program Files (x86)`, Start menu, desktop shortcuts to the app, services, scheduled tasks, `HKCU\Software`, `HKLM\SOFTWARE`, `App Paths`.

Built in Phase 3: all of these except desktop shortcuts, services, scheduled tasks and `App Paths`. This did not change since. Desktop, services and tasks are also not offered by the Leftovers screen, but the programs of services, drivers and `Run` keys are read, so that their folders are kept.

Services and scheduled tasks are only listed in 1.0. Removing them needs its own design and the owner's approval.

### Startup

| Place | Switch in `…\Explorer\StartupApproved\` |
|---|---|
| `Run`, 64-bit | `Run` |
| `Run`, 32-bit on 64-bit Windows | `Run32` |
| Startup folder | `StartupFolder` |

The keys exist for the current user and for all users. The first byte of the value holds the state: even is on, odd is off. The value format is not documented by Microsoft. CI switches one item of each kind and reads what Task Manager says about it, and Firefox reads and writes it the same way. An item without a value is on. The keys are always in the 64-bit view, also `Run32`.

Startup tasks of Store apps keep their state in `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<family>\<task>`, value `State`. PhUninstaller only reads it, because an app may switch only its own task. The button opens the settings page of Windows.

### Updates

WinGet is asked through its COM interface (`Microsoft.Management.Deployment`) and not through the text of `winget`, which is translated and cuts long names. Windows needs the description of this interface, `Microsoft.Management.Deployment.winmd`, next to the program that asks, or it answers "Failed to find proxy registration". The build puts it there. Only the list `winget` is used, because the Store's list has terms that the user would have to accept. An app belongs to a package if the name of its registry key is one of the product codes, or its Store family is the same. Names alone are never compared. A version that WinGet calls "Unknown" does not count. WinGet offers no update if it could not install it over the old one, but the version is newer all the same, so the two versions are also compared here.

### Recycle Bin

Use the Shell's `ITransferSource::RecycleItem`. According to the `trash` library's changelog, `IFileOperation::DeleteItem` can delete permanently when an item cannot be recycled. Still to **check** by hand: a file larger than the bin allows, a USB stick, a path over 260 characters. Network drives are refused before (S-06). Its size comes from `SHQueryRecycleBinW` and counts all drives.

## macOS

### App list

- Look in `/Applications`, `~/Applications` and two levels of subfolders. Do not go inside an `.app`.
- For the Leftovers screen Spotlight (`mdfind`) is also asked for app bundles elsewhere, so that their files are not taken for leftovers. An empty answer means that Spotlight is off, and the screen says so. The app list does not show such apps.
- Read `Contents/Info.plist`. Hide apps with `com.apple.` identifiers and apps in `/System`. Apple's own apps from the Mac App Store, such as Pages, can be removed and are shown.
- An app from the Mac App Store has `Contents/_MASReceipt/receipt`.
- The bundle does not name a publisher. The name comes from the signature (`codesign -dvv`), and the day of the installation from Spotlight (`mdls`, `kMDItemDateAdded`). Without them both are unknown.
- PhUninstaller tests Full Disk Access by opening the TCC database of the user for reading. Nothing is read from it.

### Places for leftovers

In `~/Library`: `Application Support`, `Caches`, `Preferences`, `Preferences/ByHost`, `Containers`, `Group Containers`, `Application Scripts`, `Saved Application State`, `HTTPStorages`, `WebKit`, `Cookies`, `Logs`, `LaunchAgents`.

In `/Library`: `Application Support`, `Caches`, `Preferences`, `Logs`, `LaunchAgents`, `LaunchDaemons`, `PrivilegedHelperTools`. Receipts in `/private/var/db/receipts`.

### Permissions

| Permission | Needed for | How |
|---|---|---|
| Full Disk Access | Reading containers, browser data and mail folders | The user switches it on in System Settings. An app cannot ask |
| App Management | Moving another app's bundle | macOS may ask or refuse. Not part of Full Disk Access |
| Administrator password | Items owned by root | System window |

- Explain what is hidden and what is missed. The app works without Full Disk Access and marks sizes as unknown.
- A permission applies after the app restarts.
- Without an Apple Developer ID, permissions are tied to one exact build. The user may have to remove and add the entry again after every update. Say this in the app.

### Trash

`trashItemAtURL:resultingItemURL:` gives the new place. Always store it. Never search the Trash by name. An item is put back only if it still has the file id from the journal. For the size only `~/.Trash` is measured, and it is unknown without Full Disk Access.

### Administrator rights

The helper is started with `AuthorizationExecuteWithPrivileges`. Apple calls it outdated since macOS 10.7, but its successor `SMAppService` needs a Developer ID. If a later macOS drops it, PhUninstaller needs another way before it can start there.

### Startup

Use `launchctl print-disabled`, `enable` and `disable`. The output says `true` on some versions and `disabled` on others. The state of agents is kept for each user (`gui/<uid>`), also for those in `/Library/LaunchAgents`, so no administrator rights are needed. Daemons (`system`) need them. A job that is running goes on until the user signs out or the Mac restarts.

There is no supported way to read the login items of other apps, so PhUninstaller does not list them. The button opens their page in System Settings.

### Updates

Asked in this order, and the first that knows the app decides:

1. `SUFeedURL` in `Info.plist`: the feed of Sparkle, which many apps use for their own updates. `sparkle:version` is compared with `CFBundleVersion`. Versions for a newer macOS and test channels are left out.
2. App Store, for apps with a receipt: `itunes.apple.com/lookup` in the country of the system.
3. Homebrew's list of apps (`cask.json`). An app must have the same bundle name as exactly one entry, and ids that the entry names must not contradict it. Entries with versions that cannot be compared are left out. If a feed names no page, the one from here is used.

### Plug-ins

Read from `/Library` and `~/Library`: screen savers, settings panes, sound plug-ins, input methods, Quick Look, Spotlight importers and the like. The list is `PLUG_INS` in `crates/phu-platform/src/cleanup.rs`.

## Linux, after 1.0

- An app is a package with a launcher (`.desktop` file). Without this rule the list fills with system packages.
- `dpkg-query -S` ends with an error if one path is unknown but still prints the others. Read the output.
- Use `pkexec`, not `sudo`. A window has no terminal for the password.
- `apt-get` and `dnf` need `-y`, `pacman` needs `--noconfirm`, or they wait forever.
- Use `apt-get remove` by default. `--purge` also deletes system settings and has no undo, so it is a separate choice.
- `~/.local/state` is not a log folder.

## Rules for all adapters

1. An adapter reports what the system says. It does not decide.
2. Programs are started through one function with a list of arguments, a time limit and captured output.
3. Parse output in a separate function with tests on real, saved output.
4. An error is returned as an error. An empty list means there is nothing.
5. Every fact from the system has a source noted in the code.
