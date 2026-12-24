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

Rules S-01 to S-10 are built in Phase 3 and already decide what a plan may show. S-11 comes with the removal itself in Phase 4, together with the second check right before each move. If the real place of a path cannot be found out, it is refused.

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

Because of list B, shortcuts on the desktop are not offered. They would need such an exception, limited to links that start a program of the app. This is a question for the owner before Phase 4.

## Rules for the registry

- Allowed: `HKCU\Software\<name>…` and `HKLM\SOFTWARE\<name>…`, including the `WOW6432Node` copy.
- Allowed: the app's own entry in the `Uninstall` list, only after the app is confirmed gone, and one exact key at a time.
- Refused, with everything in them: `Microsoft`, `Classes`, `Policies`, `Windows`, `Clients`, `RegisteredApplications`, `WOW6432Node`, `Intel`, `ODBC`, `Khronos`, and names of drivers and hardware makers that are found during testing.
- A publisher's key with several products is never removed as a whole.
- A key is exported first. The export is read back and compared. If that fails, the key stays.
- Exports of 32-bit keys must be restored to the 32-bit view.

## How things are removed

| Item | Method | Way back |
|---|---|---|
| File the user may write | Recycle Bin or Trash through the system | Put back from History, or from the system's own bin |
| File that needs administrator rights, Windows | Moved by the helper to the quarantine | Put back from History, with one prompt |
| File that needs administrator rights, macOS | Moved by the helper to a dated folder in the Trash | Put back from History, with one prompt |
| Registry key | Export, then delete | Import from History |
| Store app | Removed by Windows | Reinstall from the Store |
| Files removed by the app's own uninstaller | Outside our control | None |

**If the Recycle Bin refuses an item**, for example because it is too large, the item stays where it is. The result offers "Move to quarantine" where that is possible. There is no permanent deletion as a fallback (R-02).

Quarantine moves stay on the same drive when possible. Across drives the helper copies, compares, and only then removes the original.

## Journal

One append-only file per removal, one JSON object per line.

```text
begin     plan id, app, time, app version
intent    item, original place, method            written and flushed before the move
done      item, new place, file id                written after the move
failed    item, code
end       totals
```

When the app starts and finds a journal without `end`, it checks each `intent` on disk, completes the record and tells the user what happened. Putting back never overwrites: if something is at the original place, the item is skipped and named.

## Administrator rights

The main app always runs as the normal user. One removal asks at most once for all items.

### The helper

`phu-helper` knows only these operations: move to quarantine, restore from quarantine, purge quarantine, export and delete a registry key, import a registry key, switch a startup item, run one registered uninstaller.

1. The app writes a request file and calculates its SHA-256.
2. It starts the helper through the system's own prompt, with the file's path **and hash** as arguments.
3. The helper opens the file so that others cannot write to it, reads it once, and compares the hash.
4. It runs the safety rules again on every item, in its own process.
5. It writes results to a file in the administrator-only folder and ends.

This works only if other programs cannot replace the helper, so the app is installed in Program Files on Windows ([decision 0006](decisions/0006-elevated-helper.md)).

On macOS the helper is inside the app bundle, and an administrator can write to `/Applications` without a prompt. The request hash does not protect against a replaced helper there. The app checks the helper's own hash before starting it, which lowers the risk but does not remove it. This remains a known limit without an Apple Developer ID.

### Uninstall commands

- An entry registered for all users may run with administrator rights.
- An entry from the current user's registry runs without them, because any program can write there (R-09).
- The command is split into program and arguments with the Windows rules, shown to the user, and started directly. No `cmd /c`, no PowerShell, no shell.
- MSI products always use `msiexec /x {product code}`, because the registered command sometimes opens the repair window instead.
- Quiet mode is never used without telling the user.

## Network and privacy

The app connects only for these reasons, and only when the user asks or has agreed:

| Purpose | Contacts | Sends |
|---|---|---|
| Updates screen, macOS | The app's own feed, `itunes.apple.com`, `formulae.brew.sh` | The name or id of the app being looked up |
| Updates screen, Windows | WinGet's sources, through `winget` | What WinGet sends |
| Update of PhUninstaller | GitHub | Nothing beyond a normal web request |

A lookup tells the service that somebody at this internet address asked about that app. The screen says so before the first check. There is no telemetry. Logs stay on the computer and are never uploaded.

## Protected code

Changes to these need the owner's review and the `phu-safety-review` skill:

```text
crates/phu-core/src/safety/
crates/phu-core/src/matching/
crates/phu-core/src/plan/
crates/phu-core/src/execute/
crates/phu-core/src/journal/
crates/phu-helper/
crates/phu-platform/src/*/recycle.rs
app/src-tauri/capabilities/
docs/05-SAFETY-MODEL.md
```

## Known limits

- An app's own uninstaller can do anything. PhUninstaller cannot check or undo it.
- A malicious program that already runs as the user can remove the user's files without PhUninstaller. The design only makes sure that PhUninstaller does not give it administrator rights.
- When the user empties the Recycle Bin or the Trash, those items cannot be put back.
