# 0006: Separate helper for administrator rights

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

Some leftovers belong to the system and need administrator rights. The common ways are to run the whole app as administrator, to start a script, or to use a separate small program.

## Decision

A separate program, `phu-helper`, with a fixed list of operations. It gets a request file and the file's hash, checks the safety rules itself and ends. On Windows the app is installed for all users in Program Files, so that other programs cannot replace the helper.

## Consequences

- The interface and the web view never have administrator rights.
- Installing on Windows needs administrator rights once. People without them cannot install the app.
- There is no portable version.
- On macOS, an administrator's programs can write to `/Applications`, so the protection is weaker there. This is written down in the safety model.

## Addition, 2026-12-25

Built in Phase 4. The quarantine is a folder for administrators only on both systems, and not a folder in the Trash on macOS as first planned. The reason is in the [safety model](../05-SAFETY-MODEL.md). The helper does not start uninstallers.

## Alternatives

| Alternative | Why not |
|---|---|
| Run the app as administrator | Every mistake would have full rights |
| Start a PowerShell or shell script | A script in the temporary folder can be changed before it runs |
| A service that always runs | A permanent target, and more to maintain |
| `SMAppService` on macOS | Better, but built for apps signed with a Developer ID. Look again if the owner gets one |
