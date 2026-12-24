---
name: phu-platform-adapter
description: Use when writing or changing PhUninstaller code for Windows, macOS or Linux, such as registry, app bundles, permissions, startup items, the bin or system programs.
---

# Platform adapters

Read first: `docs/07-PLATFORMS.md`, and `docs/05-SAFETY-MODEL.md` if something is changed on the system.

## Steps

1. Look for the behaviour in the official documentation. Put the link in a comment. If there is none, write "observed on <system version>".
2. Items marked **check** in `docs/07-PLATFORMS.md` are tried on a real system before code depends on them. Update the document with the result.
3. Split it: one function that asks the system, one that turns the answer into data. Test the second with saved real output.
4. Return errors as errors. Never turn an error into an empty list.
5. Build for all systems, not only the one you are using.

## Rules

- Get folders from the system, not from fixed text such as `C:\Users`.
- Start programs with a list of arguments, a time limit, and no visible console window.
- Judge an action by its effect, not only by its exit code. Read the state again after a change.
- Paths can hold spaces, quotes, Bangla, emoji and more than 260 characters.
- Do not copy error text from memory. Real macOS messages use curly apostrophes.
- `unsafe` code stays in small functions with a comment that says why it is correct.

## Report

Say on which system and version it ran. "Compiles for Windows" is not "tested on Windows".
