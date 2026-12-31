# 03. Features

**Status:** `planned`, `building`, `built` (code and automated tests), `tested` (also tried by hand on that system). What removes files so far was run on throwaway machines only and not yet by hand.

**Phase** refers to the [roadmap](11-ROADMAP.md). W = Windows, M = macOS.

## Applications

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| APP-01 | List installed apps with name, publisher, version, date, icon | W M | 2 | built |
| APP-02 | Sizes filled in after the list is shown | W M | 2 | built |
| APP-03 | Search, and sort by name, size and date | W M | 2 | built |
| APP-04 | Details: location, id, installed for whom, signature, running or not | W M | 2 | built |
| APP-05 | Microsoft Store apps in the list | W | 2 | built |
| APP-06 | Uninstall with the app's own uninstaller, then remove leftovers | W | 4 | built |
| APP-07 | Uninstall by moving the app bundle to the Trash, with leftovers | M | 4 | built |
| APP-08 | Remove leftovers when the app's own uninstaller is missing or broken | W | 4 | built |
| APP-09 | Uninstall a Microsoft Store app | W | 4 | built |

**Acceptance checks**

- An app installed for one user and for all users shows as two rows that say which is which.
- Windows updates and system components are hidden, and the number of hidden entries is shown.
- An app in a subfolder of `/Applications` is found.
- A running app cannot be uninstalled until it is closed. PhUninstaller asks the user to close it and never kills it silently.
- After the app's own uninstaller ends, the result is checked by looking for the app again, not by the exit code.
- If the user cancels the app's own uninstaller, no file is touched.

## Review and removal

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| REM-01 | Review screen with path, size, reason and confidence for each item | W M | 3 | built |
| REM-02 | Dry run that shows the plan and changes nothing | W M | 3 | built |
| REM-03 | Move to the Recycle Bin or the Trash | W M | 4 | built |
| REM-04 | One administrator prompt for all items that need it | W M | 4 | built |
| REM-05 | Registry keys, exported before removal | W | 4 | built |
| REM-06 | Result screen that names what was moved, already gone and refused | W M | 4 | built |

**Acceptance checks**

- Items with weak evidence are never ticked. They are counted, and one click shows them.
- An item used by another installed app names that app and is not ticked.
- A file that cannot be recycled stays where it is and is reported.
- Cancelling the administrator prompt leaves those items in place and reports "cancelled", not an error.
- A result of zero moved files after a successful uninstall reads as success.

## Startup

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| STA-01 | List programs that start at sign-in | W M | 6 | built |
| STA-02 | Switch an item off and on for the current user | W M | 6 | built |
| STA-03 | Switch an item for all users, with administrator rights | W M | 6 | built |
| STA-04 | Startup-folder shortcuts with a switch | W | 6 | built |

**Acceptance checks**

- The state agrees with Task Manager on Windows and with `launchctl` on macOS, before and after a switch.
- Switching never deletes the entry.
- An item that cannot be switched says why.
- Not listed: services, scheduled tasks, `RunOnce`, programs that a group policy starts, and the login items of macOS.

## Extensions

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| EXT-01 | Extensions of Chrome, Edge, Brave and Firefox, per profile, without those that the browser brought itself | W M | 6 | built |
| EXT-02 | Installer files directly in Downloads | W M | 6 | built |
| EXT-03 | Screen savers, settings panes, plug-ins | M | 6 | built |

**Acceptance checks**

- Nothing is ticked at the start.
- Browser extensions are only listed, with the address of the browser's own extension page to copy. Removing their folder was not tested, so it is not offered.
- In Downloads only installer files are listed. Documents and folders there are never touched.

## Leftovers of removed apps

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| LEF-01 | Find leftovers of apps that are gone, grouped by the app | W M | 5 | built |
| LEF-02 | Show folders with an unknown owner in Expert mode only | W M | 5 | built |

**Acceptance checks**

- With Chrome, Edge, Brave, Firefox and VS Code installed, none of their folders appears.
- Each group says why the app is considered removed.
- Unknown folders cannot be selected all at once.

## Cleanup

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| CLN-01 | App caches, logs, crash reports | W M | 5 | built |
| CLN-02 | Temporary files older than 7 days and not in use | W | 5 | built |
| CLN-03 | Developer output: Xcode, npm, Cargo, Gradle, NuGet, pip | W M | 5 | built |
| CLN-04 | Show the size of the Recycle Bin or the Trash, without emptying it | W M | 5 | built |

**Acceptance checks**

- Each category says what happens after it is cleared.
- The screen says that space comes back when the Recycle Bin or the Trash is emptied.
- Folders that can hold work that cannot be downloaded again, such as `~/.m2/repository`, are not in the list.

## Updates

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| UPD-01 | Newer versions from the app's own feed, the Mac App Store and Homebrew | M | 7 | built |
| UPD-02 | Newer versions through WinGet, if it is installed | W | 7 | built |

**Acceptance checks**

- The check runs only when the user presses the button.
- Apps without a known source are counted as "not checked", never as "up to date".
- The app opens the publisher's page and installs nothing.
- The screen names the services that are asked.

## History

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| HIS-01 | List of removals with date, items and size | W M | 4 | built |
| HIS-02 | Put back a whole removal or single items | W M | 4 | built |
| HIS-03 | Quarantine: size, contents, and permanent deletion on request | W M | 4 | built |

**Acceptance checks**

- Putting back never overwrites an existing file.
- Items that are no longer in the bin are shown as such.
- After a crash in the middle of a removal, History lists what was moved.
- Permanent deletion from quarantine asks separately and says it cannot be undone.

## Settings and command line

| Id | Feature | Platform | Phase | Status |
|---|---|---|---|---|
| SET-01 | Theme: system, light, dark | W M | 1 | built |
| SET-02 | PhUninstaller looks for a new version of itself at the start, which can be switched off, and installs it after a click | W M | 7 | built |
| SET-03 | Full Disk Access: what is hidden and how to allow it | M | 2 | built |
| SET-04 | Expert mode: show folders with an unknown owner, see LEF-02 | W M | 5 | built |
| CLI-01 | `phu list`, `phu info`, `phu plan`, all read-only, with `--json` | W M | 2 and 3 | built |
| CLI-02 | `phu remove`, a dry run unless `--yes` is given | W M | 4 | built |
| CLI-03 | `phu history`, `phu restore` | W M | 4 | built |
| CLI-04 | `phu startup`, `phu leftovers`, `phu cleanup` | W M | 5 and 6 | built, with `phu extensions` |
| CLI-05 | `phu updates`, with `--json` | W M | 7 | built |

A misspelled or ambiguous app name in the command line is refused with a list of matches. It never picks one.
