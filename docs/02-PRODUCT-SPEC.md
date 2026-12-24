# 02. Product specification

## The problem

Removing a program usually leaves settings, caches, services and registry entries behind. People cannot tell which of these files are safe to remove, and many cleaners ask for blind trust.

## The product

PhUninstaller removes a program, shows what it left behind with a reason for each item, and can put a removal back.

## Who it is for

| User | Needs |
|---|---|
| Everyday user | Remove a program completely without breaking anything |
| Developer or power user | Exact paths, a command-line tool, build output cleanup |
| Person who looks after other people's computers | A predictable result and a record of what was removed |

## Principles

1. **Show, then act.** No removal without the review screen.
2. **Give the evidence.** Every item says why it is listed.
3. **When unsure, leave it.** A missed leftover is a small annoyance. A wrong removal can cost someone's work.
4. **Be exact about undo.** Say what can be put back, what cannot, and for how long.
5. **Stay on the computer.** No account, no telemetry, no list of apps sent to a server.
6. **Say what is not known.** Unknown size, failed check and unreadable folder are shown as such.

## Scope of 1.0

1.0 covers the features of the reference app on Windows 11 x64 and macOS 15 or later (Apple silicon), with the problems in the [review](01-REFERENCE-REVIEW.md) avoided. The full list is in [03](03-FEATURES.md).

## Not in 1.0

| Not included | Reason |
|---|---|
| Linux packages to download | Removal needs testing on several distributions first. The engine is built for Linux in CI from Phase 1 |
| Installing app updates | Running other people's installers is a much larger responsibility. The app links to the publisher |
| Registry "optimising" or speed claims | There is no reliable benefit, and there is risk |
| Emptying the Recycle Bin or the Trash | It removes the way back for everything, including files from other programs |
| Removing Windows or macOS components | Can break the system |
| Accounts, cloud, advertising | Against principle 5 |

The owner's extra features are not listed here because they are not known yet. [12](12-ADDING-FEATURES.md) describes where they go.

## Targets

These are goals to measure from Phase 2 on, not results.

| Measure | Target |
|---|---|
| Window visible after start | under 1.5 seconds |
| App list visible, 200 apps, without sizes | under 2 seconds |
| Window answers input during any scan | always |
| Wrongly ticked items in the test set | 0 |
| Items put back correctly in restore tests | 100% |
| Download size, Windows | under 15 MB |

## Words used in the app and in the documents

| Word | Meaning |
|---|---|
| Leftover | A file, folder or registry key an app left behind |
| Item | One line in a plan |
| Plan | The list the user reviews before a removal |
| Evidence | The reason an item is linked to an app |
| Quarantine | The app's own folder for items moved with administrator rights |
| Journal | The record that makes "Put back" possible |
| Helper | The small program that runs with administrator rights |
