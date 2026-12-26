# 0008: The layout follows the reference app

- **Date:** 2026-12-26
- **Status:** Accepted 2026-12-26, asked for by the owner

## Context

The first design had its own look on purpose. The owner tried it, sent nine screenshots of BHUninstaller and asked for an interface like them.

## Decision

PhUninstaller uses the same arrangement: the blue side bar, cards on the left, details on the right, the main button at the bottom right, settings in a dialog, and the same order and names of the screens. The code is written new. The name, the logo and the drawing on empty screens are our own, and the signs come from Lucide.

The safety rules win where the two differ: nothing is ticked at the start, "Remove" opens the review, folders with an unknown owner are chosen one at a time, and nothing is looked for before the user asks.

## Consequences

- People who know the reference app find their way at once.
- The two apps look related. The name, the logo and the README keep them apart. BHUninstaller is MIT, so the arrangement may be used, see [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES.md).
- Less fits on the screen than in the table before: publisher, version and date are on the right side.

## Alternatives

| Alternative | Why not |
|---|---|
| Keep the own look | The owner asked for the other one |
