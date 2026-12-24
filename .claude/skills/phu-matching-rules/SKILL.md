---
name: phu-matching-rules
description: Use when changing how PhUninstaller links files, folders or registry keys to an app, or when an item is matched wrongly or missed.
---

# Change matching rules

Read first: `docs/06-MATCHING-ENGINE.md`.

A missed leftover is a small problem. A wrong tick can cost someone their data. When in doubt, choose the lower confidence.

## Steps

1. Add the real case to `tests/corpus/` first: the installed apps, the item and the expected result. Use made-up user names.
2. Run the test and see it fail for the expected reason.
3. Change the smallest rule. Give it an evidence id in `docs/06-MATCHING-ENGINE.md` if it is new.
4. Write the opposite case: a similar item that must not match.
5. Run the whole test set and read every result that changed, not only the failures.

## Checks

- [ ] Only strong evidence gives `Exact`.
- [ ] Nothing raises confidence: not a second weak reason, not the size, not the age.
- [ ] An item that another installed app also matches is not ticked.
- [ ] Publisher folders are never offered as a whole while another app of that publisher is installed.
- [ ] An uninstalled app needs positive evidence. "No owner found" is not evidence.
- [ ] Short names and general words, such as `data`, `update` or `code`, do not match on their own.
- [ ] The reason shown to the user is true and understandable.
