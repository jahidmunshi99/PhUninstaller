# AGENTS.md: rules for AI coding agents

These rules apply to every AI agent that works in this repository. Claude Code reads them through `CLAUDE.md`.

## The project

- **Name:** PhUninstaller
- **Type:** desktop uninstaller and leftover cleaner
- **Platforms:** Windows 11 x64 and macOS 15+ in 1.0, Linux later
- **License:** MIT
- **Current phase:** 7, updates and 1.0 (started on 2026-12-25, on the owner's words to go on with the next work, not on an approval of Phase 7 by name). No release, tag or merge to `main` without the owner. See [docs/11-ROADMAP.md](docs/11-ROADMAP.md)

## Phase gate

Do not start a phase without the owner's approval. Never try a removal on a computer with real data. A debug build refuses it, see [docs/09-TESTING.md](docs/09-TESTING.md). When a phase starts or ends, update the line above and the roadmap.

## Technology

| Part | Choice |
|---|---|
| Desktop shell | Tauri 2 |
| Engine | Rust |
| Interface | React with JavaScript. No `.ts` or `.tsx` files. Types are JSDoc, checked with `checkJs` |
| Styling | Tailwind CSS 4 with the tokens in [docs/08-UI-UX.md](docs/08-UI-UX.md) |
| Package manager | pnpm |

The reasons are in [docs/decisions](docs/decisions/README.md). Do not replace a core technology without an approved decision record.

## Rules that are never broken

1. **No removal without a plan.** Every removal goes scan, plan, review by the user, execute. There is no shortcut.
2. **The interface sends ids, never paths or commands.** The engine keeps the plan and looks the ids up.
3. **Check safety again at the last moment**, inside the process that does the removal, including the elevated helper.
4. **Never delete permanently as a fallback.** If a file cannot be recycled, leave it and report it.
5. **Write the journal before the move**, not after.
6. **Only exact evidence is ticked.** Never raise the confidence of an item to get it ticked.
7. **Never build a shell command from text.** Run programs with a list of arguments.
8. **"I could not read it" is not "it is empty".** Unknown sizes, failed checks and unscanned lists have their own state.
9. **No test may touch real user data.** Tests work in a temporary folder. See [docs/09-TESTING.md](docs/09-TESTING.md).
10. **Do not claim what was not run.** Say "compiled" or "tested on Windows 11", whichever is true.

## How to work on a task

1. Read this file and the documents for the area.
2. Use the matching skill from the table below.
3. Write a short plan: files, risks, tests.
4. Make the change in small steps, with tests.
5. Run the checks for what you changed.
6. Update the documents, `CHANGELOG.md` and the feature status in [docs/03-FEATURES.md](docs/03-FEATURES.md).
7. Report what changed, what you ran, and what is not tested.

## Skills

They are in `.claude/skills/`.

| Skill | Use it when |
|---|---|
| `phu-add-feature` | Adding a new screen or a new kind of item to find |
| `phu-safety-review` | Changing anything that removes, moves, restores or runs with administrator rights |
| `phu-matching-rules` | Changing how files are linked to apps |
| `phu-platform-adapter` | Changing Windows, macOS or Linux code |
| `phu-tauri-command` | Adding or changing a call between the interface and the engine |
| `phu-ui-screen` | Building or changing a screen |
| `phu-testing` | Writing or running tests |
| `phu-debugging` | Finding the cause of a bug |
| `phu-release` | Preparing a release |

## Code from the reference project

BHUninstaller is MIT, so its code may be adapted. When you do, follow [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), and check the piece against the known problems in [docs/01-REFERENCE-REVIEW.md](docs/01-REFERENCE-REVIEW.md) first. Never use its name, logo, icons, screenshots or donation details.

## Money and accounts

Never buy, subscribe to or sign up for anything. Certificates and developer programs need the owner's approval.
