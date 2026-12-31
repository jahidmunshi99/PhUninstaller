# 05. Safety model

This is the most important document of the project. A mistake here costs somebody their files.

## Layers

Each layer works on its own. A mistake in one must be caught by the next.

1. **Matching** gives every item a reason and a confidence.
2. **Review** shows everything to the user. Only exact evidence is ticked.
3. **Plan store:** the engine executes its own stored plan, by id.
4. **Safety rules** run immediately before each move, in the process that moves.
5. **A move that can be undone**, with a journal written first.

## Rules for paths

A path is refused when any of these is true:

| Id | Refuse when |
|---|---|
| S-01 | It is empty, relative, or contains `..`, `*`, `?` or a null character |
| S-02 | It has fewer than two parts below the drive or root |
| S-03 | It is a protected folder itself (list A), or contains one |
| S-04 | It is inside a protected tree (list B), unless an exception applies |
| S-05 | A parent folder is a link or junction, and the real place fails any of these rules |
| S-06 | It is on a network drive |
| S-07 | It is a Windows device path or alternate stream, such as `\\.\` or `file.txt:stream`, has a name ending in a dot or a space, or is a short name such as `PROGRA~1` |
| S-08 | It is a drive root, a mount point or another user's profile |
| S-09 | It belongs to PhUninstaller itself: program, journal or quarantine |
| S-10 | It contains the location of another installed app |
| S-11 | It is not the same file or folder as at review time (file id and type) |

Comparison ignores upper and lower case on every system, treats `/` and `\` as equal on Windows, and compares Unicode in one normal form. Windows short names are refused, not expanded, because one of them can mean different folders.

Rules S-01 to S-10 decide what a plan may show. All rules, with S-11, run again right before each move, and once more in the helper for the items it moves. The app list is read again for that, so an app that was installed after the review keeps its files. If the real place of a path cannot be found out, it is refused.

**A link is moved as a link.** Its target is never followed, measured or removed.

### List A: never remove the folder itself

The home folder, `Documents`, `Desktop`, `Downloads`, `Pictures`, `Music`, `Videos`, `Movies`, cloud folders such as OneDrive, and every folder in which the app looks for leftovers, such as `AppData\Local`, `AppData\Local\Microsoft`, `ProgramData`, `~/Library/Caches`, `/Applications` and `~/.config`.

### List B: never remove anything inside

| Windows | macOS | Linux |
|---|---|---|
| The Windows folder | `/System`, `/bin`, `/sbin`, `/usr` except `/usr/local` | `/usr`, `/bin`, `/sbin`, `/lib`, `/boot`, `/etc`, `/var`, `/dev`, `/proc`, `/sys` |
| `Program Files\WindowsApps` | `/Library/Apple`, `/private/etc`, `/private/var` | |
| `System Volume Information`, `$Recycle.Bin` | `~/.Trash` | the user's trash folder |

On Windows also `Credentials`, `Crypto`, `Protect`, `SystemCertificates` and `Vault` below `Microsoft` in the data folders.

On all systems: the content of the user's documents, desktop, downloads, pictures, music and videos, and `.ssh`, `.gnupg`, password stores and keychains.

Windows folders are asked from the system (known folders), never written as `C:\…` (R-21). This also finds Documents folders that were moved to another drive or into OneDrive.

### Exceptions to list B

| Exception | Condition |
|---|---|
| Old installers in Downloads | A normal file, directly in Downloads, with one of the extensions `exe`, `msi`, `msix`, `dmg`, `pkg`, `iso`, `deb`, `rpm`, `appimage`, chosen by the user on the Extensions screen |
| macOS installer receipts | Inside `/private/var/db/receipts`, for the app being removed |

Adding an exception needs the owner's approval and its own tests.

Because of list B, shortcuts on the desktop are not offered. They would need such an exception, limited to links that start a program of the app. This is an open question for the owner. Until then they stay.

## Rules for the registry

- Allowed: `HKCU\Software\<name>…` and `HKLM\SOFTWARE\<name>…`, including the `WOW6432Node` copy.
- Not built: removing the app's own entry in the `Uninstall` list when its uninstaller is missing or left out. The entry stays and the app is still listed.
- Refused, with everything in them: `Microsoft`, `Classes`, `Policies`, `Windows`, `Clients`, `RegisteredApplications`, `WOW6432Node`, `Intel`, `ODBC`, `Khronos`, and names of drivers and hardware makers that are found during testing.
- A publisher's key with several products is never removed as a whole.
- A key is copied to a file first, with every value and its type. The file is read back and compared before the key is deleted. If anything differs, the key stays.
- Keys are read and written in the 64-bit view, so a 32-bit key keeps its place below `WOW6432Node`.
- First every part of a key is opened with the right to delete it. If one part is locked, the whole key stays as it was. Chrome's key is an example: Windows keeps a part of its own in it, which administrators cannot delete either.
- Permissions of a key are not part of the copy. A key that is put back gets those of its parent.

## How things are removed

| Item | Method | Way back |
|---|---|---|
| File the user may write | Recycle Bin or Trash through the system | Put back from History, or from the system's own bin |
| File that needs administrator rights, Windows | Moved by the helper to the quarantine | Put back from History, with one prompt |
| File that needs administrator rights, macOS | Moved by the helper to the quarantine | Put back from History, with one prompt |
| Registry key | Copy, then delete | Put back from History |
| Store app | Removed by Windows | Reinstall from the Store |
| Files removed by the app's own uninstaller | Outside our control | None |

**If the Recycle Bin refuses an item**, for example because it is too large, the item stays where it is. There is no permanent deletion as a fallback (R-02).

A move to the quarantine is a rename on the same drive. An item on another drive stays where it is, because a copy can fail in the middle and can lose permissions.

The quarantine is a folder that only administrators can open, on both systems. The Trash of the user would not do on macOS: files of the system would then be in a place where every program of the user can change them, and putting them back would carry the change into the system.

## Journal

One append-only file per removal, one JSON object per line.

```text
begin        app, time, version of PhUninstaller
uninstalled  the app's own uninstaller ran and the app is gone
intent       item, original place, file id, method   on the disk before the move
done         item, new place                         after the move
failed       item, code
returned     item                                    put back
purged       item                                    deleted permanently
end          if it was completed later
```

When the app starts and finds a journal without `end`, it checks each `intent` on disk, completes the record and tells the user what happened. Putting back never overwrites: if something is at the original place, the item is skipped and named.

## Administrator rights

The main app always runs as the normal user. One removal asks at most once for all items.

### The helper

`phu-helper` knows only these operations: move files and registry keys to the quarantine, put back from it, delete from it, and switch a startup item. Uninstallers are not started by the helper, Windows itself asks for them.

1. The app writes a request file and calculates its SHA-256.
2. It starts the helper through the system's own prompt, with the file's path **and hash** as arguments.
3. The helper reads the file once and compares the hash of what it read.
4. It reads the app list itself and runs the safety rules again on every item, in its own process. For putting back and deleting, the places come from its own record in the quarantine and not from the request. A startup item is looked up in its own list of startup items.
5. It writes results to a file in the administrator-only folder and ends.

This works only if other programs cannot replace the helper, so the app is installed in Program Files on Windows ([decision 0006](decisions/0006-elevated-helper.md)).

On macOS the helper is inside the app bundle, and an administrator can write to `/Applications` without a prompt. The request hash does not protect against a replaced helper there. A check of the helper by the app would not help, because whoever can replace the helper can replace the app too. This remains a known limit without an Apple Developer ID.

### Uninstall commands

- An entry registered for all users may run with administrator rights.
- An entry from the current user's registry is started without asking for them, because any program can write there (R-09). If that program asks for them itself, Windows shows its own prompt.
- The command is split into program and arguments with the Windows rules, shown to the user, and started directly. No `cmd /c`, no PowerShell, no shell.
- MSI products always use `msiexec /x {product code}`, because the registered command sometimes opens the repair window instead.
- Quiet mode is never used without telling the user.

## Network and privacy

The app connects only for these reasons. Except for the check for its own new version, which can be switched off, it does so only when the user asks:

| Purpose | Contacts | Sends |
|---|---|---|
| Updates screen, macOS | The address that an app itself uses for updates | That somebody asks for updates of this app |
| | `itunes.apple.com` | The ids of the apps from the App Store, and the country of the system |
| | `formulae.brew.sh` | Nothing about the apps. The whole public list is loaded and compared here |
| Updates screen, Windows | The list of WinGet, through WinGet, a part of Windows | What WinGet sends to load its list. The comparison runs on the computer |
| New version of PhUninstaller, at the start unless switched off | `api.github.com` | Nothing beyond a normal web request |
| Update of PhUninstaller, after a click | `github.com` and its servers for downloads | Nothing beyond a normal web request |

A lookup tells the service that somebody at this internet address asked about that app. The screen says so before the first check. Every request goes through `https`, with a limit for time and size, and names only "PhUninstaller" as the program that asks. The only thing that is downloaded to be run is a new PhUninstaller with the right signature. There is no telemetry. Logs stay on the computer and are never uploaded.

## Protected code

Changes to these need the owner's review and the `phu-safety-review` skill:

```text
crates/phu-core/src/safety/
crates/phu-core/src/matching/
crates/phu-core/src/plan/
crates/phu-core/src/execute/
crates/phu-core/src/journal/
crates/phu-core/src/elevated.rs
crates/phu-core/src/actions.rs
crates/phu-helper/
crates/phu-platform/src/changes.rs
crates/phu-platform/src/*/changes.rs
crates/phu-platform/src/windows/uninstaller.rs
app/src-tauri/capabilities/
docs/05-SAFETY-MODEL.md
```

## Known limits

- An app's own uninstaller can do anything. PhUninstaller cannot check or undo it.
- A malicious program that already runs as the user can remove the user's files without PhUninstaller. The design only makes sure that PhUninstaller does not give it administrator rights.
- When the user empties the Recycle Bin or the Trash, those items cannot be put back.
- Between the last check and the move there is a very short time in which another program could replace a parent folder. The helper looks at the file id again after its move and moves a wrong item back.
- Scheduled tasks and `App Paths` are not looked at. A folder that only a scheduled task uses can appear as "Unknown owner" in Expert mode.

## Safety review of Phase 4

The questions of the `phu-safety-review` skill, answered on 2026-12-25.

| Question | Answer |
|---|---|
| Which rules are touched? | All of S-01 to S-11 are asked. None got an exception |
| Where is the check? | In `execute` right before each move, and again in `elevated.rs` in the process with administrator rights |
| What if the target became a link or another folder? | Its file id differs, so it stays and is reported as changed. A link that is new in a parent folder is caught by S-05 |
| Can anything send a path, key or command? | The interface sends ids only. The request to the helper holds paths, but its hash is an argument of the start, and the helper runs all rules itself |
| What if the system cannot recycle the item? | It stays, with the reason `tooLarge` or `noBin` |
| Is the journal on the disk before the action? | Yes, `intent` is flushed first. If it cannot be written, nothing is moved |
| What if the power fails? | Before `intent`: nothing happened. After it: at the next start every `intent` without an end is compared with the disk, and History shows what was moved |
| Can it be put back? | Files, folders and registry keys yes. What the app's own uninstaller deletes and Store apps no, and the review says so before the click |
| Administrator rights? | Three fixed operations, with the hash checked first |

## Safety review of Phase 5

Leftovers and Cleanup use the same plan, journal, rules and moves as Phase 4. What is new, answered on 2026-12-25:

| Question | Answer |
|---|---|
| Which rules are touched? | None. For S-10 the folders of all installed apps count, because no app is being removed |
| Is anything ticked by the engine? | No. The user ticks items in the scan, and the plan holds only those. It is then shown for review |
| Can anything send a path? | `plan_choose` takes ids of the newest scan. An id of an older scan is refused |
| What if an owner appears after the review? | The whole scan runs again right before the move. An item that is not found again stays and is reported as changed, and a cache of an app that was opened stays as in use |
| What if the app list or the running programs are unknown? | Leftovers shows an error and no items. A wrong "nobody owns this" would be worse |
| Unknown owner? | Only in Expert mode, and the engine refuses a plan with such an item and any other |
| What if a drive is not connected? | A missing program there is no sign that its app is gone |
| Can it be put back? | Yes, from History like everything else. The space comes back only when the bin is emptied, and the screens say so |

## Safety review of Phase 6

Extensions uses the same plan, journal, rules and moves as Phase 5. Startup switches are new. Answered on 2026-12-25:

| Question | Answer |
|---|---|
| Which rules are touched? | The exception for installers in Downloads is built as written above. It is a normal file with one of the endings, directly in Downloads. Anything else there stays refused, and tests cover both |
| Does a switch delete anything? | No. The entry, the shortcut or the plist stays as it is. Only the state that the system keeps for it changes |
| Why does a switch have no plan and no history? | It is one step that the same switch takes back. The screen shows the state that was read back, not the one that was wanted |
| Can anything send a command or a path? | `startup_set` takes an id of the newest list. The helper gets the entry and looks for the same place with the same command in its own list, and refuses if there is none |
| Can a needed part of the system be switched off? | Items whose name starts with `com.apple.` are not listed. Services, drivers and scheduled tasks are not listed either |
| What if the state cannot be read? | The item says "Unknown" and has no switch |
| Can a debug build switch something? | No, like removals, unless `PHU_ALLOW_REAL_REMOVAL=1` is set |
| Are browser extensions touched? | No. They are read from the files of the profile and only shown |
| Can a plug-in of the system be moved? | Only `/Library` and `~/Library` are read, where apps add them, never `/System`. Nothing is ticked at the start |

## Safety review of Phase 7

Updates removes and changes nothing. It is the first part that uses the internet. Answered on 2026-12-25:

| Question | Answer |
|---|---|
| Can an answer from the internet start something? | No. It is read as text, and only a version and an address are taken from it. The address is opened in the browser after a click, and only if it begins with `https://` |
| Can the interface open any address? | No. It sends the id of an app, and the engine looks up the address from its newest check |
| Can a feed that was tampered with do harm? | It could name a wrong page. The browser shows where it leads, and PhUninstaller downloads nothing |
| Does anything run without being asked? | Only the check for a new PhUninstaller, which can be switched off |
| What if a service does not answer? | The apps count as "not checked" and the service is named. They are never shown as up to date |
| What happens to the quarantine when PhUninstaller is uninstalled? | It stays, with the history. The uninstaller on Windows warns and stops unless the user says yes |

## Safety review of updates with one click

The updater replaces PhUninstaller and touches no other app. Answered on 2026-12-26:

| Question | Answer |
|---|---|
| Can somebody else send a program? | Not without the owner's private key. The signature is checked before the file is opened |
| Can an old version with a known mistake be offered as new? | No. The version is part of the signature and has to be the announced one, and it has to be newer |
| Can the interface choose what is installed? | No. The address and the key are part of the app. The commands of the updater itself are closed to the interface |
| What if a removal is going on? | The update is refused, and the installed version stays. While it is installed, no removal can start |
| What if the download breaks, or the user says no to Windows? | The installed version stays and says so. The page with the releases can still be opened |
| Do history and quarantine stay? | Yes. They are not in the folder of the app |
| What is left open? | On Windows the checked installer lies in the user's temporary folder until Windows has asked for administrator rights. A malicious program that already runs as the user could swap it in that moment, as it could with every installer that is downloaded by hand |
