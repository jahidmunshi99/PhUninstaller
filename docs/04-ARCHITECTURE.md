# 04. Architecture

## Overview

```mermaid
flowchart TD
    UI["Interface: React in a WebView"] -->|"ids only"| HOST["Tauri host: phuninstaller"]
    CLI["Command line: phu"] --> CORE
    HOST --> CORE["phu-core: plans, matching, safety, journal"]
    CORE -->|"traits"| PLAT["phu-platform: Windows, macOS, Linux"]
    PLAT -->|"request file and its hash"| HELPER["phu-helper: administrator rights"]
    HELPER --> SAFE["phu-core safety rules, checked again"]
```

| Part | Does | Must not |
|---|---|---|
| `phu-core` | Data types, matching, safety rules, plan building, execution order, journal | Contain code for one operating system, or start programs |
| `phu-platform` | Everything that differs per system, behind traits | Decide what may be removed |
| `phu-helper` | A short, fixed list of operations that need administrator rights | Accept a command to run |
| `phu-cli` | The `phu` command | Contain logic of its own |
| `app/src-tauri` | Commands, background jobs, state of the open plan | Contain matching or safety logic |
| `app/src` | Screens | Hold paths or commands that it sends back |

`phu-core` gets its operating system parts through traits, so its rules can be tested on any computer with a fake platform.

## Folder structure

This is the plan for 1.0. A part is created in the phase that needs it. So far there are all four crates, `app` and `tests/ipc`.

```text
PhUninstaller/
  AGENTS.md  CLAUDE.md  README.md  LICENSE  THIRD_PARTY_NOTICES.md
  Cargo.toml                  Rust workspace
  rust-toolchain.toml
  .claude/skills/             skills for AI coding agents
  .github/workflows/          ci.yml, release.yml
  crates/
    phu-core/src/
      model/                  App, Size, Target; later Report
      measure.rs              size of a folder
      matching/               names, rules
      safety/                 paths, registry, text
      plan/                   Plan, Item, builder, store
      execute/                order of steps, results, history, putting back
      journal/                write, read
      elevated.rs             what the helper does, and its request and answer
      features/               one file or folder per feature
        apps, leftovers, startup, extensions, cleanup, updates
      platform.rs             the trait for reading, which phu-platform implements
      actions.rs              the trait for changing, kept apart from reading
    phu-platform/src/
      windows/  macos/  linux/
      fake.rs                 in-memory platform for tests
    phu-helper/src/           elevated program (Windows and macOS)
    phu-cli/src/
  app/
    package.json  vite.config.js  jsconfig.json
    designs/                  clickable designs with made-up apps, not part of the app
    src/
      main.jsx  App.jsx
      features/               one folder per feature, same names as in phu-core
      components/             shared controls
      lib/                    ipc.js, schemas.js, format.js
      locales/en.json
      styles/tokens.css
    src-tauri/
      tauri.conf.json  capabilities/
      src/                    commands/, jobs.rs, state.rs, main.rs
  tests/
    ipc/                      examples that both sides check
    corpus/                   made-up app and folder sets for matching tests
    vm/                       steps for hand tests in a virtual machine
  docs/
```

## Data types

These are design sketches. Field names may change when the code is written.

```rust
struct App {
    id: AppId,                  // stable across scans, includes source and scope
    name: String,
    source: AppSource,          // WindowsRegistry, WindowsMsi, WindowsStore, MacBundle, ...
    scope: Scope,               // CurrentUser, AllUsers
    version: Option<String>,
    publisher: Option<String>,
    location: Option<Location>, // the folder, and if the system recorded it or we worked it out
    installed: Option<String>,  // a day
    recorded_size: Option<u64>, // from the installer, used only if the folder cannot be measured
}

// Asked for separately, because they take time: Size, icon, Signature, RunState.
enum Size { Known { bytes }, Partial { bytes }, Unknown }

struct Item {
    id: ItemId,                 // random, valid only inside one plan
    target: Target,             // File(PathBuf), RegistryKey(..), RegistryValue(..), StorePackage(..)
    evidence: Vec<Evidence>,    // the reasons, strongest first
    confidence: Confidence,     // Exact, Likely, Weak
    shared_with: Vec<AppId>,
    needs_admin: bool,
    undo: Undo,                 // RecycleBin, Quarantine, RegistryExport, Reinstall, None
    size: Size,
    ticked: bool,
}

struct Plan {
    id: PlanId,
    created: Timestamp,
    app: Option<AppId>,
    uninstaller: Option<UninstallCommand>,
    items: Vec<Item>,
}

struct UninstallCommand {
    program: PathBuf,
    args: Vec<String>,          // never one shell string
    elevate: bool,              // only for entries registered for all users
}
```

`AppId` is made from the source, the scope and the key of the system, so the same program installed twice is two apps (R-20). It is a hash, so it does not show the path.

## A removal, step by step

```mermaid
sequenceDiagram
    participant U as User
    participant I as Interface
    participant H as Host
    participant C as Core
    participant E as Helper
    U->>I: Uninstall
    I->>H: plan_create(appId)
    H->>C: build plan
    C-->>I: plan with ids, reasons, sizes
    U->>I: reviews, presses Remove
    I->>H: plan_execute(planId, itemIds)
    H->>C: load the stored plan
    C->>C: run the app's own uninstaller, look for the app again
    C->>C: rebuild the leftover list, keep only approved items
    loop each approved item
        C->>C: safety check, journal "about to move"
        C->>C: move, journal "moved to"
    end
    C->>E: items that need administrator rights, one prompt
    E->>E: check hash, safety check, move
    C-->>I: result per item
```

Rules for this flow:

- A plan is valid for 15 minutes and can be executed once. After that the user gets a fresh one.
- An item that changed between review and removal, for example a folder that became a link, is refused.
- Leftovers found only after the uninstaller ran are shown for a second review. They are not removed automatically.
- If the uninstaller fails or is cancelled, nothing else happens. "Remove the files anyway" is a separate choice with its own review.

## Commands between interface and engine

Every command has a schema on both sides. The engine rejects unknown fields. All scans are jobs, so the window stays responsive.

| Command | Input | Output | Phase |
|---|---|---|---|
| `app_info` | none | version, platform, features available | 1 |
| `settings_get`, `settings_set` | settings | settings | 1 |
| `job_start` | feature name, channel | `jobId`, or `FEATURE_UNAVAILABLE` for a feature that is not built | 1 |
| `job_cancel` | `jobId` | none | 1 |
| `apps_details` | `appId` | folder, source, name in the system, signature, running or not | 2 |
| `apps_show_folder` | `appId` | none; opens the file manager | 2 |
| `system_access` | none | state of Full Disk Access | 2 |
| `plan_create` | `appId` | plan without sizes | 3 |
| `plan_choose` | `feature`, `itemIds` | plan of items that the user chose in the newest scan of Leftovers, Cleanup or Extensions, not older than 15 minutes | 5 |
| `plan_measure` | `planId`, channel | `jobId`; the size of each item comes as a row | 3 |
| `plan_execute` | `planId`, `itemIds`, `skipUninstaller` | `jobId`; the result comes as an event | 4 |
| `history_list` | none | entries, and how many journals are not readable | 4 |
| `history_restore` | `entryId`, `itemIds` | result per item | 4 |
| `quarantine_purge` | `entryId`, `itemIds` | result per item | 4 |
| `startup_set` | item id, on or off | the state read back from the system | 6 |
| `update_open` | `appId` | none; opens the page that the engine found for this app, only `https` | 7 |
| `own_update` | none | the newest released version, or none, and if it is newer | 7 |
| `own_update_install` | channel | `jobId`; `progress` counts percent, and after `done` the app starts again | 7 |
| `own_update_open` | none | none; opens the page with the releases | 7 |
| `system_open` | one of a fixed list of settings pages | none | 2 |

`job_start` also takes a channel. The job sends its messages there, in this order: any number of `progress` (how many entries were checked) and `partial` (rows as they are found), then exactly one `done` or `failed`. `done` says `finished` or `cancelled`. Each job has its own channel, so no message can arrive before the interface knows the job.

The rows of the `apps` job come in two steps, so that the list shows at once:

1. `app` for every app, and for every place either `place` (how many entries are hidden or not readable) or `placeFailed`.
2. `update` with the icon, and then `update` with the size. Up to four apps are measured at the same time. `progress` counts the measured ones.

After `plan_create` the app list is read again, so an app that was installed a moment ago is not overlooked. The engine keeps only the newest plan.

The rows of `job_start` for Leftovers, Cleanup and Extensions are `group` (why, and the items), `summary` (open apps, places that could not be read, if Spotlight answered), `size`, `bin` and `browser` (a profile and its extensions, only to show). The engine reads Expert mode from the settings itself.

The rows for Startup are `item` and `summary` (places that could not be read). `startup_set` works only with an id of the newest list. The engine reads the list again first, and refuses if the item is gone or starts something else now. The answer has the state that the system gives afterwards, and a reason if nothing was switched.

The rows for Updates are `update` (an app with a newer version, and who says so) and at the end one `summary`: the apps that are up to date, the names of those that nobody could check, and the services that did not answer. A cancelled check has no `summary`, and the interface then shows nothing.

The rows of `plan_execute` are `step` (`uninstaller`, `files`, `admin`), `item` with the code of the reason if it was left, and at the end perhaps `next`: a new plan with what was left and what was found after the uninstaller. It has new ids and needs its own review.

After a cancel the apps stay and the sizes that are missing are unknown.

### Keeping the window quick

- Small rows go together: the engine sends them at most ten times a second, and the interface shows them four times a second. Drawing them can be interrupted by a press or a key.
- An item without news stays the same object, so that its row does not have to be drawn again. Lists that can be long are drawn with `GrowingList`, a hundred rows at a time. Counts, sums and "choose all" use the whole list.
- Commands that wait for the disk or another program run on threads for waiting (`wait_for` in `commands/mod.rs`), and never on the few threads that answer all commands.
- Measuring uses at most half of the processor. On Windows its threads also let other programs go first, for the processor and for the disk.

The files in `tests/ipc/` hold one example of each form. The tests of both sides read them.

Errors always have this form, and the interface chooses the text by `code`:

```json
{ "code": "RECYCLE_UNAVAILABLE", "itemId": "…", "detail": "for the log, never shown alone" }
```

## State

- The engine owns apps, plans and jobs. The interface keeps what it needs to draw.
- A list is `NotScanned`, `Scanning`, `Ready` or `Failed`. Empty is a kind of `Ready`.
- After a removal or a restore, affected lists become `NotScanned`.

## Files the app writes

| What | Windows | macOS |
|---|---|---|
| Settings and journal (`journal`) | `%LOCALAPPDATA%\PhUninstaller\` | `~/Library/Application Support/PhUninstaller/` |
| Copies of registry keys, own user | `%LOCALAPPDATA%\PhUninstaller\registry\` | none |
| Quarantine, with the keys for all users, only for administrators | `%ProgramData%\PhUninstaller\Quarantine\` | `/Library/Application Support/PhUninstaller/Quarantine/` |
| Answers of the helper, readable by all, writable for administrators | `%ProgramData%\PhUninstaller\Answers\` | `/Library/Application Support/PhUninstaller/Answers/` |
| Logs, 7 days | `%LOCALAPPDATA%\PhUninstaller\logs\` | `~/Library/Logs/PhUninstaller/` |

The safety rules protect these folders, so the app cannot offer its own journal for removal. They all stay when PhUninstaller is uninstalled, so that a new installation can still put things back. On Windows its uninstaller warns if the quarantine is not empty. macOS has no uninstaller that could.

## Main dependencies

Current versions on 2026-12-24, read from crates.io and the npm registry. Exact versions are fixed in the lock files.

| Dependency | Version | Used for |
|---|---|---|
| tauri | 2.13.1 | Window and commands |
| windows | 0.101.0 | Windows APIs: Recycle Bin, Store packages, processes |
| winreg | 0.56.0 | Registry |
| plist | 1.11.0 | macOS property lists |
| walkdir | 3.1.1 | Sizes |
| sysinfo | 0.40 | Running programs |
| clap | 4.6 | Arguments of `phu` |
| png | see `Cargo.lock` | Icons on Windows |
| quick-xml | see `Cargo.lock` | Update feeds of Mac apps |
| react | 19.3.1 | Interface |
| vite | 8.4.6 | Build |
| vitest | 5.1.2 | Interface tests |

Version lookups run through `curl`, which is part of Windows and macOS, so the app brings no code for encrypted connections of its own.

`trash` is left out on purpose, see [decision 0005](decisions/0005-own-recycle-layer.md).
