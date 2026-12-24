---
name: phu-debugging
description: Use when something in PhUninstaller is wrong, such as a failed test, a crash, an app missing from the list, a wrong size or a failed removal.
---

# Debugging

## Steps

1. **Stop the damage.** If the bug can lose files, tell the owner first and switch the feature off in the feature list.
2. **Make it happen again** with the smallest case. Use `phu-cli` to see whether the engine or the interface is wrong.
3. **Collect facts:** version, system version, the log, the journal, the exact error text. Remove user names from paths before sharing.
4. **Write down one guess** and what would prove it wrong. Test that. Change one thing at a time.
5. **Find the first wrong value**, not the place where it shows.
6. **Write a failing test**, then fix the cause.
7. **Look for the same mistake** elsewhere.

## Where to look

| Sign | Look at |
|---|---|
| App is missing | Hidden-entry rules, 32-bit registry, own-user and all-user scope |
| Wrong item ticked | Evidence in the plan, then `phu-matching-rules` |
| Size is 0 | An error was turned into a number |
| Window freezes | Work on the main thread |
| "Not found" after an uninstall | The uninstaller continued in another process |
| Works in the terminal, not in the app | Different permissions or `PATH` |
| Put back fails | The recorded place in the bin |

## Report

Cause, fix, test, what was run, what was not. If the cause was not found, say so. A change that only hides the sign is not a fix.
