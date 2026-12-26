# Decisions

A decision record says what was chosen, why, and what it costs. Accepted records are not rewritten. A new record replaces an old one.

**Status:** `Proposed` means the documents use it, and the owner has not confirmed it yet. The owner can change any proposal before Phase 1 at no cost.

| No. | Decision | Status |
|---|---|---|
| [0001](0001-new-code-base.md) | New code base, adapting single parts of the reference app | Proposed |
| [0002](0002-technology.md) | Tauri 2, Rust, React with JavaScript, Tailwind | Proposed |
| [0003](0003-platforms.md) | Windows 11 and macOS 15 first, Linux later | Accepted 2026-12-24 |
| [0004](0004-license-and-name.md) | MIT license, name PhUninstaller | Proposed |
| [0005](0005-own-recycle-layer.md) | Own code for the Recycle Bin and the Trash | Proposed |
| [0006](0006-elevated-helper.md) | Separate helper for administrator rights, installed for all users | Proposed |
| [0007](0007-plan-stays-in-engine.md) | The interface sends ids, the engine keeps the plan | Proposed |
| [0008](0008-layout-of-the-reference.md) | The layout follows the reference app | Accepted 2026-12-26 |

## Questions for the owner

| No. | Question | Proposal used in the documents |
|---|---|---|
| Q2 | Which extra features do you want? | None assumed. See [12](../12-ADDING-FEATURES.md) |
| Q3 | JavaScript or TypeScript for the interface? | JavaScript, as in Ph Reader and PhCapture |
| Q4 | Which name goes in the license? | Jahid Munshi, as in Ph Reader |
| Q5 | Pay for or apply for code signing? | No. Decide before the beta in Phase 7 |
| Q6 | Updates of PhUninstaller with one click? | No. It looks for a new version and opens the page. One click needs a key that only you may keep, see [10](../10-BUILD-AND-RELEASE.md#updates-of-phuninstaller-itself) |

## Form

```text
# NNNN: Title

- Date:
- Status: Proposed | Accepted | Replaced by NNNN

## Context
## Decision
## Consequences
## Alternatives
```
