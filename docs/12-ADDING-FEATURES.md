# 12. Adding features

The owner plans to add more features. This document says how they fit in without weakening the safety rules.

## Kinds of features

| Kind | Example | Needs |
|---|---|---|
| Shows information | Which app was not used for a year | A finder and a screen |
| Finds things to remove | Large files, duplicates | A finder, reasons, the shared review screen |
| Switches something reversibly | Startup items | A switch that reads the state back |
| Watches in the background | Record what an installer changes | Its own decision record: it changes start-up, privacy and battery use |
| Uses the internet | Reputation of a program | Its own decision record and a line in the privacy table |

## How a finder is connected

Every feature has a folder with the same name in `phu-core/src/features/` and `app/src/features/`. It provides one thing: a list of groups with candidates.

```rust
trait Finder {
    fn id(&self) -> FeatureId;
    fn scan(&self, platform: &dyn Platform, progress: &Progress) -> Result<Vec<Group>, ScanError>;
}

struct Candidate {
    target: Target,
    evidence: Vec<Evidence>,   // at least one reason
    // no "ticked" field: the plan builder decides
}
```

From there all features share the same way: plan, review, safety rules, move, journal, History. A feature cannot remove anything itself. This is why a new feature gets "Put back" without extra work.

A finder without a chosen app, such as `features/cleanup.rs`, returns groups of items. `features/finder.rs` keeps them, and `FoundScreen.jsx` shows them for Leftovers, Cleanup and Extensions alike. The engine says in `features/mod.rs` how far a feature is.

In the interface, a feature adds one entry to `app/src/features/index.js`:

```js
{ id: 'cleanup', icon: BrushCleaning, phase: 5 },
```

## Steps for a new feature

1. **Describe** it with the form below, in an issue or a pull request.
2. **Decide:** the owner approves scope and phase. Background work, internet use, new permissions, new protected-path exceptions and permanent deletion need a decision record.
3. **Give ids** in [03](03-FEATURES.md) with acceptance checks.
4. **Draw** the screen. The owner approves it.
5. **Build** the finder with tests, then the command line, then the screen.
6. **Try** it by hand on each system and set the status.

### Form

```text
Name:
Problem it solves:
Who needs it:
Systems:
Shows, removes, switches, watches or uses the internet:
What the user sees first:
What could go wrong, and how is it undone:
How we know it works:
```

## Ideas

These are suggestions, not promises. Nothing here is approved. The owner's own list goes first.

| Idea | Kind | Main question |
|---|---|---|
| Uninstall several apps in a row | Removes | How to handle an uninstaller that waits for an answer |
| Make a Windows restore point first | Switches | Needs administrator rights and System Protection |
| Record an installation, to remove it exactly later | Watches | Accuracy, background work |
| Large and old files | Removes | These are the user's own files. Needs a rule set of its own |
| Duplicate files | Removes | Same |
| Map of disk use | Shows | Speed on large drives |
| Apps not used for a long time | Shows | Windows does not record this reliably |
| Save the app list as CSV or HTML | Shows | Simple. A good first extra |
| Select a program by its window | Shows | Permissions on macOS |
| Bangla interface | Shows | Translation and review |

Ideas that touch the user's own documents, such as duplicates, conflict with the rule that documents are never touched. They need a separate mode, a decision record and the owner's approval.
