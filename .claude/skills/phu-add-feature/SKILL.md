---
name: phu-add-feature
description: Use when adding a new feature to PhUninstaller, such as a new screen, a new kind of item to find, or an idea from docs/12-ADDING-FEATURES.md.
---

# Add a feature

Read first: `docs/12-ADDING-FEATURES.md`, `docs/03-FEATURES.md`, `docs/04-ARCHITECTURE.md`.

## Before any code

1. Check the current phase in `AGENTS.md`. If the feature belongs to a later phase, stop and ask the owner.
2. Fill in the form in `docs/12-ADDING-FEATURES.md`.
3. Decide the kind: shows, removes, switches, watches, or uses the internet.
4. Write a decision record and wait for the owner if the feature needs background work, internet use, a new permission, an exception to a protected path, or permanent deletion.
5. Add ids and acceptance checks to `docs/03-FEATURES.md`.
6. Show the owner a sketch of a new screen.

## Build

1. Create `phu-core/src/features/<name>/`. System calls go through the `Platform` trait.
2. Return candidates with evidence. Do not tick anything and do not remove anything in the feature.
3. Write the tests, including empty, partly readable and failed scans.
4. Add it to the feature list and to `phu-cli`.
5. Add the command with `phu-tauri-command` and the screen with `phu-ui-screen`.
6. If it can lead to a removal, run `phu-safety-review`.

## Done when

- The acceptance checks pass, and the status in `docs/03-FEATURES.md` says what was really tested.
- Items removed by the feature appear in History and can be put back.
- `CHANGELOG.md` is updated.
