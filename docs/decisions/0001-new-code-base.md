# 0001: New code base

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

The owner wants the same type of application as BHUninstaller, under a new name and with more features. The MIT license allows both copying and rewriting.

## Decision

Start a new code base with its own structure. Single parts may be adapted, with credit, when they are good as they are. Candidates: name handling and vendor-folder matching, version comparison, parsing of `launchctl`, `snap` and `dpkg` output, and the lists of folders.

## Consequences

- The plan store, helper, journal and bin code can be designed correctly from the start.
- It takes longer than renaming a copy.
- Fixes in the reference app do not arrive automatically.

## Alternatives

| Alternative | Why not |
|---|---|
| Fork and rename | Fastest start. The parts that need the deepest changes are the ones that remove files. The interface is TypeScript and carries the look of the original |
| Write everything without looking at the reference | Loses many lessons that were expensive to learn |
