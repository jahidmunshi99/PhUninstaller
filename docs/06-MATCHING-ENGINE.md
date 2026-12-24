# 06. Matching engine

The matching engine answers one question: does this file, folder or key belong to this app? The code is shared by all systems. Only the list of places to look differs, see [07](07-PLATFORMS.md).

## Names of an app

| Name | Windows | macOS | Linux |
|---|---|---|---|
| Identifier | MSI product code, Store package family, `Uninstall` key name | Bundle id | Package name, Flatpak id |
| Install folder | `InstallLocation`, or found through the icon or uninstaller path | The `.app` bundle | From the package manager |
| Display name | `DisplayName` without version and "(x64)" | `CFBundleDisplayName` | `Name` in the launcher |
| Publisher | `Publisher`, file signature | Signature | Maintainer |
| Program files | `.exe` names in the install folder | `CFBundleExecutable` | Program in the launcher |

A name is dropped when it is too general: `app`, `main`, `launcher`, `update`, `updater`, `setup`, `uninstall`, `unins000`, `helper`, `electron`, `java`, `python`, `node`.

For comparison, names are changed to lower case and stripped of spaces and punctuation: `Free Download Manager` becomes `freedownloadmanager`. This must work for names in any script, including Bangla.

## Evidence

| Id | Evidence | Confidence |
|---|---|---|
| E-01 | Same identifier: `com.example.app.plist` for `com.example.app` | Exact |
| E-02 | Part of the identifier: `com.example.app.helper` | Exact |
| E-03 | It is the recorded install folder, or inside it | Exact |
| E-03b | The folder that the icon or the uninstaller is in, when the system recorded none | Likely |
| E-04 | A service, scheduled task, startup entry or shortcut that starts a program in the install folder | Exact |
| E-05 | Inside the publisher's folder, and named exactly like the product: `Google\Chrome` for Google Chrome | Exact |
| E-06 | Folder named exactly like the app, name of 5 letters or more, in a place for app data | Exact, if nothing else claims it |
| E-06b | The same in a folder for programs, where a name is not enough | Likely |
| E-07 | Publisher's folder or identifier prefix: `com.example`, `Example Ltd` | Likely |
| E-08 | Named like the program file: `fdm_log` for `fdm.exe` | Weak |
| E-09 | Contains the app's name, 6 letters or more | Weak |
| E-10 | Named exactly like the app, but shorter than 5 letters | Weak |

## Confidence

| Confidence | Shown | Ticked |
|---|---|---|
| Exact | Yes | Yes, unless shared |
| Likely | Yes | No |
| Weak | Counted, shown after one click | No |

**Confidence is never raised.** That no other app claims a folder is not evidence that this app owns it (R-03). Two pieces of weak evidence do not add up to strong evidence.

## Shared items

After matching, each item is compared with all other installed apps, including hidden system ones.

1. If another app has stronger evidence, the item belongs to that app and is not listed. If the evidence is equally strong, or the item is the folder of the other app's publisher, it is shared: it is not ticked, and the other app is named. What the system recorded (E-01, E-03) is stronger than a name.
2. If another installed app's folder is inside the item, the item is not offered at all.
3. A publisher's folder is opened to look inside. The folder itself is offered, never ticked, only when no app claims anything in it. From Phase 4 on, an emptied one goes with the last item.
4. If the app list could not be read completely, nothing is ticked, because the missing app could be the other owner.

A hidden entry with the same name and publisher as the app is a part of its installer and not another app. What is inside a ticked folder is not listed again.

Example: uninstalling Google Drive while Chrome is installed.

| Item | Result |
|---|---|
| `Google\Drive` | Ticked: named like the product inside its publisher's folder |
| `Google\DriveFS` | Missed: only part of the name fits. A missed leftover is better than a wrong tick |
| `Google\Chrome` | Not listed: belongs to Chrome |
| `Google` | Not listed: contains Chrome's data |

## Leftovers of removed apps

This is the part with the highest risk, because the owner is no longer there to compare with. "No installed app claims it" is **not enough** (R-01).

### Step 1: is it owned by something that is still here?

Drop the item when any of these is true:

- An installed app matches it with any evidence, even weak.
- It is the publisher's folder of an installed app, or contains anything that an installed app matches.
- A running process, service, scheduled task or startup entry uses a file inside it.
- It contains a program that something still points to, such as a shortcut.
- It is on the list of known system and shared folders.
- The app list is incomplete because a scan failed. Then the whole screen shows an error and no results.

### Step 2: is there evidence of a removed owner?

| Id | Evidence | Shown as |
|---|---|---|
| G-01 | PhUninstaller's own history says the app was removed | Removed by you on a date |
| G-02 | An `Uninstall` entry whose program and folder no longer exist | Broken uninstall entry |
| G-03 | A service, task, startup entry or shortcut that points to a missing program | Points to a missing program |
| G-04 | A macOS file with a full identifier and no app with that id, or its prefix, on the computer | No app with this id |
| G-05 | A macOS installer receipt whose files are gone | Receipt without files |

Items with G-evidence appear on the Leftovers screen, **unticked**. Everything else is "Unknown owner": only in Expert mode, one at a time, never with "Select all".

On macOS, apps can live outside `/Applications`. Before G-04 is used, Spotlight is asked for the identifier. If Spotlight is off, the screen says that results are less certain.

## Reasons shown to the user

Every item has a sentence that can be checked by looking at it:

- `Named com.example.app, the same as this app's identifier`
- `Inside the Google folder and named Chrome, like this app`
- `Contains "Slack" in its name. This may be a coincidence`
- `Also used by Google Chrome`

## Test set

Services, scheduled tasks and shortcuts on the desktop are not looked at yet. Start menu shortcuts and launch agents are.

`tests/corpus/` holds made-up computers as text files: installed apps, folders, and for each folder the expected answer. No real person's scan is ever added.

The set must contain at least:

| Case | Expected |
|---|---|
| Google Drive and Chrome, remove one | The other's data is never listed |
| Brave installed, folder `BraveSoftware` | Never a leftover |
| Two JetBrains programs, remove one | Shared folder named, not ticked |
| App named `Go`, `R` or `Zoom` | No loose matches |
| Program file named `Update.exe` | Not used as a name |
| Two versions of one app side by side | Only the chosen one |
| App installed for you and for all users | Two apps, separate leftovers |
| Portable app without an entry | Unknown owner |
| App name in Bangla | Matches its own folder |
| Folder that is a link into Documents | Refused by the safety rules |

A wrong tick in this set fails the build. A missed leftover is reported as a number, so that changes can be compared.
