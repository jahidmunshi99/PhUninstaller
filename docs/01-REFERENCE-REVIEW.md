# 01. Reference review: BHUninstaller

Reviewed on 2026-12-24: https://github.com/wpexpertinbd/BHUninstaller, version 0.2.12, commit `0d2dba4`.

## Summary

BHUninstaller is a good base to learn from. Its separation of engine and interface, its review screen and its habit of giving a reason for every file are worth keeping. Some parts do not work yet, and an app that removes files has risks that need clear rules. Both are listed below.

## How it was reviewed

- The Rust source, the interface, the CI files, the build scripts and the documents were read, and the eight screenshots were opened.
- The engine was built and its 56 tests were run on Linux. 55 passed. The other one, `admin_is_decided_by_real_write_permission`, failed only because the test ran as root; it passed as a normal user.
- The interface type check passed.
- Small test programs were run against the engine, in a temporary home folder, to confirm the findings marked **confirmed**.
- The Windows and macOS code was **read, not run**. Findings about them are marked **read**.

## What it is

| | |
|---|---|
| Engine | Rust, about 10,300 lines including the command-line tool and the Tauri host |
| Interface | React 19 and TypeScript, about 3,700 lines with styles |
| Shell | Tauri 2 |
| Platforms | macOS, Windows, Linux. Its README says macOS is used daily, Windows is partly tested and Linux is narrowly tested |
| Command line | `bhu`, with the same engine |

Screens: Applications, Startup Programs, Extensions, Remaining Files, Cleanup, Updates, History, Settings.

## License

The license is MIT. In plain words:

| You may | You must | You may not assume |
|---|---|---|
| Use, copy and change the code | Keep the copyright line and the license text with any copied or substantial part | Any warranty: the author is not liable |
| Publish and sell your own version | | A right to the name "BHUninstaller", "BiswasHost" or the logo. MIT does not mention trademarks |
| Use a different license for your own code | | |

A similar app written from scratch needs no permission. PhUninstaller credits the project either way, in [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md). This is a reading of the license, not legal advice.

## What to keep

| Idea | Why |
|---|---|
| Scan, plan, review, execute | The user always sees the list first |
| A reason on every item | The user can judge it |
| Last-moment safety check | The disk can change after a scan |
| "Shared with" warning | Removing Google Drive must not take Chrome's data |
| The vendor's uninstaller runs first | It knows what its installer did |
| Export a registry key before deleting it | The export is the only way back |
| Startup items are switched, not deleted | Always reversible |
| "Size unknown" instead of zero | Honest when a folder cannot be read |
| The same engine behind a command-line tool | Easy to test without a window |

## Risks our design must cover

The review also looked for ways in which an app of this kind can lose files or misuse administrator rights. The list below gives the rule PhUninstaller follows for each. The evidence for the reference app is with the owner and not published here, because that project's security policy asks for private reports.

| Id | Risk | Rule in PhUninstaller |
|---|---|---|
| R-01 | A folder of an installed app is taken for a leftover | Positive evidence of a removed owner is needed. See [06](06-MATCHING-ENGINE.md#leftovers-of-removed-apps) |
| R-02 | The system deletes a file permanently because it cannot be recycled | Recycle or leave in place. See [decision 0005](decisions/0005-own-recycle-layer.md) |
| R-03 | Weak matches get ticked | Confidence is never raised. See [06](06-MATCHING-ENGINE.md#confidence) |
| R-04 | "Put back" fails because the place in the bin is not known | The place is recorded at the moment of the move, and restore is tested on each system |
| R-05 | "Put back" picks another file with the same name | The system's own answer is used, not a search by name |
| R-06 | A crash leaves moved files without a record | The journal is written before each move |
| R-07 | The app promises undo for something it cannot undo | The review screen says which part cannot be undone |
| R-08 | A script or list is changed between approval and use | A fixed helper program, and a hash in the approved command line |
| R-09 | An uninstall command from a place any program can write runs as administrator | Such commands run without administrator rights |
| R-10 | The elevated program is in a folder the user can write to | Installed in Program Files |
| R-11 | A changed app update is accepted | Signed updates |
| R-12 | Build tools with known weaknesses | Current versions and an audit in CI |
| R-13 | A library for a critical step is no longer maintained: `trash` 5.4.2 of 2026-12-13 is announced as the last version | [Decision 0005](decisions/0005-own-recycle-layer.md) |

## Problems found in the reference

### Features that do not work or are missing

| Id | Problem | Evidence |
|---|---|---|
| R-14 | Startup items for all users cannot be switched on Windows: no administrator rights are requested. 32-bit entries use the wrong key (`Run` instead of `Run32`). | **Read** (`startup/windows.rs`) |
| R-15 | Startup-folder shortcuts are shown as "no switch", although Windows has the key `StartupApproved\StartupFolder` for them. | **Read** |
| R-16 | Microsoft Store apps are never listed on Windows. The type exists but nothing fills it. | **Read** |
| R-17 | The Updates screen can only find something on macOS. All three sources need a macOS app bundle or a Mac App Store receipt. | **Read** |
| R-18 | Pacman packages are never listed on Linux, only an uninstall command exists. Moving a file that needs administrator rights is not built there. | **Read** (`discovery/linux.rs:38`, `elevate.rs:231`) |
| R-19 | AppImages in Downloads are listed but the safety rules refuse to remove them. | **Confirmed** |
| R-20 | The same program installed for you and for all users can be shown once instead of twice, because a repeated key name is skipped. | **Read** (`discovery/windows.rs:52`) |
| R-21 | Protected Windows folders are fixed to drive `C:`. | **Read** (`safety.rs:69`, `safety.rs:174`) |
| R-22 | Files moved with administrator rights on Windows go to a hidden folder in the user's app data. The text says "in your Trash", and nothing shows its size or empties it. | **Read** (`elevate.rs:138`, `ReviewSheet.tsx:111`) |
| R-23 | Scans run as plain Tauri commands, which Tauri runs on the main thread, so the window can freeze during a scan. | **Read** (`lib.rs:146`) |
| R-24 | Cleanup on Linux offers `~/.local/state` as logs and the Maven repository as re-downloadable. Both can hold things that cannot be rebuilt. | **Read** (`cleaner/linux.rs`) |
| R-25 | Each release deletes all older releases, so nobody can go back to a version that worked. | **Read** (`release.yml:129`) |
| R-26 | There are no interface tests. | **Read** |
| R-27 | On windows lower than 800 pixels, a later style rule undoes the space that keeps the review screen below the macOS window buttons. The default window is 700 pixels high. | **Read** (`styles.css`) |

## Lessons from its history

The commit messages describe mistakes that cost its author time. They are turned into rules in [07](07-PLATFORMS.md) and [09](09-TESTING.md):

- An installer's exit code does not say whether the uninstall worked. Look at the result.
- A file that is already gone is a success.
- Copy real error messages into tests. A retyped apostrophe hid a bug.
- An empty cache means "not scanned", not "nothing installed".
- An app the scan does not see makes its files look like leftovers.
- `apt` and `dnf` wait forever for an answer unless told not to ask.
