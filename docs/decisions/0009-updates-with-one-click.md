# 0009: PhUninstaller updates itself with one click

- **Date:** 2026-12-26
- **Status:** Accepted 2026-12-26, asked for by the owner

## Context

The owner asked that users hear of a new version and can update from inside the app. Until now PhUninstaller only opened the page with the releases, and only if somebody looked.

## Decision

- The check at the start is on. It can be switched off in the settings.
- A line above every screen names the new version. "Update now" loads it, checks it, installs it and starts it again. Nothing is loaded or installed before that click.
- Tauri's updater does the work, called from the engine. The interface may start and cancel it, and sends no address and no version.
- Every file is signed with a key that only the owner has. The public part is in `app/src-tauri/tauri.conf.json`. The version is part of the signature, so an old file cannot be offered as a new one.
- Only `release.yml` uses the private key, in jobs that run no code of the app's libraries.
- No update is installed while a removal is going on.

## Consequences

- If the private key is lost, installed copies cannot update any more, and everybody has to install once by hand. If it is stolen, somebody who can also change the releases could send people a program.
- Windows asks for administrator rights at every update, because the app is in Program Files.
- The app is signed ad hoc on macOS, so after an update Full Disk Access may have to be given again.
- GitHub sees the internet address of everybody who has the check switched on.

## Alternatives

| Alternative | Why not |
|---|---|
| Open the page only | The owner asked for more, and few people install updates by hand |
| Install without asking | The app removes files. It should not change by itself, and Windows asks anyway |
| Check off until switched on | Most people would never hear of a version that fixes a mistake |
