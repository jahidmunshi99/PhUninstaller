# 0005: Own code for the Recycle Bin and the Trash

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

The promise "you can put it back" depends on one step: moving a file to the bin and knowing where it went. The usual Rust library is `trash`.

- Its author announced version 5.4.2 (2026-12-13) as the last one, with no further security fixes.
- Its changelog for 5.4.1 says that earlier versions on Windows could delete an item permanently when it could not be recycled.
- On macOS it does not return the new place of the file.

## Decision

Write a small module in `phu-platform` for the three systems. It has one job: move to the bin and return the new place, or leave the file untouched and return an error.

| System | Method |
|---|---|
| Windows | `ITransferSource::RecycleItem`, as in `trash` 5.4.1 |
| macOS | `trashItemAtURL:resultingItemURL:` |
| Linux | freedesktop.org trash specification |

Parts of `trash` 5.4.2 (MIT) may be adapted with credit.

## Consequences

- The project maintains this code and tests it on real systems.
- Restore can be exact.

## Addition, 2026-12-25

Built in Phase 4. An item on Windows is found again in the bin by the place that Windows returned, on macOS by the place that the call returned. Linux follows with its own phase.

## Alternatives

| Alternative | Why not |
|---|---|
| `trash` 5.4.2 | Safe behaviour today, but unmaintained and without the new place on macOS |
| Own quarantine for everything | Full control, but users expect to find files in the bin, and disk use would be hidden |
| A maintained fork | None was looked for in this review. Check again at the start of Phase 4 |
