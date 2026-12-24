---
name: phu-tauri-command
description: Use when adding or changing a Tauri command, event, schema or permission between the PhUninstaller interface and its Rust engine.
---

# Tauri commands

Read first: the command section in `docs/04-ARCHITECTURE.md` and decision 0007.

## Steps

1. Check whether an existing command already does it.
2. Write the request and answer types in Rust. Unknown fields are refused.
3. Write the matching Valibot schema and JSDoc type in `app/src/`.
4. Keep the command function thin: check input, call `phu-core`, map the error.
5. Work that can take longer than a moment is a job: async, with progress events and Cancel. Never block the main thread.
6. Give the window only the permission it needs in `app/src-tauri/capabilities/`.
7. Update the command table in `docs/04-ARCHITECTURE.md`.

## Never

- Accept a path, registry key, web address or command line from the interface for an action.
- Return an error as plain text only. Use the error form with a code, so the interface can explain it.
- Give the interface general file, shell or network access.

## Tests

- Valid request, unknown id, id from another plan, expired plan, used plan, cancelled job.
- A shared example file in `tests/ipc/` that both the Rust test and the Valibot test read.
