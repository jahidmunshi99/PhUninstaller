# 09. Testing

## Rule number one

**No test may read or change the real files of the person running it.** Tests work in a temporary folder, with a fake home folder and a fake registry branch. The engine takes these places as input, so a test never needs the real ones.

A debug build refuses to execute a plan outside a test folder unless `PHU_ALLOW_REAL_REMOVAL=1` is set.

## Levels

| Level | Tool | Checks | Runs |
|---|---|---|---|
| Unit | `cargo test` | Rules, parsing, matching | Every pull request, on Windows, macOS and Linux |
| Property | `proptest` | Random paths and names against the safety rules | Every pull request |
| Test set | `cargo test` with `tests/corpus` | Matching on made-up computers | Every pull request |
| Services | `cargo test -p phu-platform -- --ignored` | The App Store, a feed and Homebrew still answer in the form that is read here | CI on Linux, does not stop it |
| System | `PHU_SYSTEM_TESTS=1 cargo test` | Real bin, restore, registry branch made for the test, helper with administrator rights | CI machines for Windows and macOS |
| Interface | Vitest, Testing Library | Components, states, text | Every pull request |
| Flow | Playwright with a fake engine | Review, result, history, keyboard, axe checks | Every pull request |
| By hand | Virtual machine | Real apps, administrator prompts, look and feel | Before each phase ends and before each release |

CI also runs `phu list`, `phu info` and `phu plan` on its Windows and macOS machines. They only read, so this shows that the real registry, Store and Applications folder can be read. A person still has to compare the list with the system.

At the end CI removes real apps on these machines, which are thrown away afterwards (`.github/scripts/real-removal.sh`):

| System | App | Checks |
|---|---|---|
| Windows | Google Chrome, without its uninstaller | Goes to the quarantine through the helper, comes back, every file has the same content |
| Windows | Firefox (NSIS) and R (Inno Setup) | Their own uninstallers run silently, PhUninstaller waits for their copies, the apps are gone from the list |
| macOS | Firefox | Goes to the Trash, comes back, every file has the same content and the signature is still valid. A folder of the system goes through the helper |
| macOS | Google Chrome | Goes to the Trash and is gone from the list |

The same script switches startup items off and on, and takes and returns an installer in Downloads and, on macOS, a screen saver. On macOS `launchctl bootstrap` must refuse to start an agent and a daemon that are switched off, and start them when they are on. On Windows `.github/scripts/task-manager.ps1` fails if the Startup page of Task Manager does not say the same as PhUninstaller, for the two `Run` keys of all users, the one of the user, and the startup folder.

The machines have nobody to answer a prompt. On Windows everything already runs as administrator, and on macOS the script switches the password window off. So the prompts themselves need a test by hand.

## Must always be covered

| Area | Test |
|---|---|
| Safety | Every rule S-01 to S-11 has a case that is refused and a similar one that is allowed |
| Safety | Random upper and lower case, slashes, Unicode forms and links never reach a protected folder |
| Matching | No wrong tick in the test set |
| Execution | Folder replaced by a link between review and removal is refused |
| Execution | Stop after each journal line, start again, History is right |
| Bin | An item that cannot be recycled stays in place |
| Restore | Files come back with the same content, time and permissions |
| Restore | An existing file is not overwritten |
| Helper | Changed request file, unknown operation and protected path are refused |
| Commands | An item id that is not in the plan is refused |
| Commands | An expired or used plan is refused |
| Startup | The helper refuses an entry that is not in its own list |
| Interface | Unknown size is never shown as zero |

## Bugs

A bug fix starts with a test that fails for the same reason as the bug. Error messages in tests are copied from the real output, never typed.

## Hand tests in a virtual machine

Take a snapshot first. Never use a computer that holds real work for the first run of a new kind of removal.

### Windows 11

| Case | Example |
|---|---|
| Inno Setup | Git for Windows |
| NSIS | 7-Zip or Notepad++ |
| MSI | PuTTY |
| Electron, own user | VS Code, user installation |
| Store app | Any small app |
| Shared publisher | Chrome and Google Drive, remove one |
| Broken entry | Delete the program folder first, then uninstall |
| Cancel | Press No in the app's own uninstaller, and in the Windows prompt |
| Leftovers | Remove an app without its data, then look for leftovers. No folder of an installed app may be listed, also not in Expert mode |
| Cleanup | Clear the cache of a browser while it is closed, and look while it is open |
| Startup | Switch an item for you and one for all users, compare with Task Manager, sign out and in |
| Extensions | Compare the list with the extension page of each browser |
| Updates | Compare with `winget upgrade`, and with the internet switched off |
| Uninstall PhUninstaller | With and without files in the quarantine. It must warn, and No must keep everything |
| Too large for the bin | Set the bin to 100 MB, remove a 500 MB folder |

The installer type of each example is checked before the test, because publishers change it.

### macOS

| Case | Example |
|---|---|
| Drag and drop app | Firefox |
| Mac App Store app | Any small app |
| App installed by a package | One owned by root |
| App in a subfolder | A test bundle |
| Without and with Full Disk Access | Leftovers screen |
| Startup | Switch an agent and a daemon, compare with `launchctl print-disabled`, restart |
| Updates | An app with its own update check, one from the App Store, one that only Homebrew knows. Compare with the app itself |
| Extensions | A sound plug-in in `/Library`, and the question of macOS about Downloads |
| Spotlight switched off | Leftovers screen says that it is less certain |
| App on an external drive, connected and not | Its files are not listed while it is connected |

Record every hand test in [`docs/test-reports/<version>.md`](test-reports/README.md): system version, what was done, result, what was not tried.

## Claims

| Word in documents and release notes | Means |
|---|---|
| Compiles | CI builds it |
| Automated tests pass | CI ran them on that system |
| Tested | A person did it on that system and wrote it down |
