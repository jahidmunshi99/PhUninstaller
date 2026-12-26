# 10. Build and release

The app builds and the release workflow is ready, but there is no release yet. The owner decides when there is one.

## Tools

| Tool | Version |
|---|---|
| Rust | Fixed in `rust-toolchain.toml` |
| Node.js | 22.12 or later |
| pnpm | Fixed in `package.json` |
| Windows | Visual Studio Build Tools with C++, WebView2 (part of Windows 11) |
| macOS | Xcode command-line tools |

## Everyday commands

```text
cargo test --workspace                    engine tests
cd app && pnpm install && pnpm tauri dev  start the app
cd app && pnpm check                      format, lint, types, tests, licenses
cd app && pnpm e2e                        tests in a browser
cd app && pnpm bundle                     the installer, with the helper inside
cargo run -p phu-cli -- list              the installed apps as text, or --json
cargo run -p phu-cli -- info "Name"       everything about one app
cargo run -p phu-cli -- plan "Name"       what a removal would take, changes nothing
```

`pnpm bundle` builds the helper first, writes the license texts of all libraries into one file for the package, and then calls `tauri build` with `tauri.bundle.conf.json`. With `pnpm tauri build` alone the helper is missing, and items that need administrator rights stay where they are.

## CI for every pull request

1. Rust: format, clippy without warnings, tests on Windows, macOS and Linux.
2. Interface: format, lint, JSDoc type check, tests, build.
3. Installers for Windows and macOS. The Windows one is installed and removed again, and both apps are started to see that the interface reaches the engine. The system tests run, and real apps are removed and put back, see [09](09-TESTING.md).
4. Known weaknesses and licenses: `cargo deny`, `pnpm audit`.
5. GitHub Actions are pinned to a commit. The default token can only read.

Allowed licenses: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, MPL-2.0 for unchanged libraries. Anything else needs a decision.

## Packages

| System | Format | Installed in |
|---|---|---|
| Windows x64 | NSIS `.exe`, `perMachine` | Program Files, needs one administrator prompt |
| macOS, Apple silicon | `.dmg` | `/Applications` |

A portable Windows version is not planned, because the helper would be in a folder that other programs can change.

## Signing

Signing costs nothing or something, depending on the choice, so it is the owner's decision. Until then releases are unsigned and say so.

| Option for Windows | Cost | Notes |
|---|---|---|
| No signature | Free | Windows shows a strong SmartScreen warning |
| SignPath Foundation | Free for accepted open-source projects | Asks for an OSI license, public documentation, a released version, verifiable reputation, MFA and a code-signing policy page. Acceptance is their decision |
| Azure Artifact Signing | About 10 USD a month | Individuals only in the USA and Canada. Organisations in the USA, Canada, EU and UK |
| OV certificate | About 150 to 300 USD a year | Available worldwide. The key must be on a hardware token or in a cloud service |

With all of them, new files can still show a warning until the publisher has built up a reputation. EV certificates no longer avoid this.

macOS: ad-hoc signed and **not notarized**, as in the owner's decision for Ph Reader. The user opens System Settings, Privacy & Security, Open Anyway. The documents never tell users to switch off Gatekeeper.

Sources, read on 2026-12-24: [Microsoft, code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [SignPath Foundation terms](https://signpath.org/terms), [Tauri, Windows installer](https://v2.tauri.app/distribute/windows-installer/).

## Updates of PhUninstaller itself

In 1.0 PhUninstaller only looks for a new version and opens the page with the releases. The user downloads and installs it. The check runs on a click, or at every start if the user switched that on. It reads the newest finished release from GitHub. Drafts and test versions such as `1.0.0-beta.1` are not offered.

**Open for the owner: updates with one click.** Tauri's updater can do that. It needs a private key that only the owner may make and keep, with a second copy offline. If the key is lost, existing installations cannot update any more. If it is stolen, somebody else can send them a program. So it is not built before the owner wants it.

## Versions

Semantic versions. The version is written once in `Cargo.toml`; Tauri reads it from there. `package.json` has a copy, and `pnpm check` compares the two.

## Release steps

1. All checks pass on `main`.
2. Hand tests for both systems are recorded.
3. `CHANGELOG.md` and the status in [03](03-FEATURES.md) are correct.
4. The owner agrees to the version. The version in `Cargo.toml` and `app/package.json` and the part `## [X.Y.Z]` in `CHANGELOG.md` are on `main`.
5. A tag `vX.Y.Z` on `main` starts `release.yml`. It stops if the tag is not the version, not on `main`, or has no notes. It runs all checks of the CI and makes a **draft** with the files that passed them and `SHA256SUMS.txt`.
6. Download the draft's files, compare SHA-256, install on a clean virtual machine, update from the version before.
7. The owner publishes.

Older releases stay available. Uninstalling PhUninstaller is part of the hand test.
