# 10. Build and release

The files of every version are on the [releases page](https://github.com/jahidmunshi99/PhUninstaller/releases). The owner decides when there is a new one.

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

The reasons are in [decision 0009](decisions/0009-updates-with-one-click.md). At the start PhUninstaller asks GitHub for the newest finished release, unless the user switched that off. "Update now" reads `latest.json` of that release, loads the file for the system, checks the signature and the version in it, and installs it. Drafts and test versions such as `1.0.0-beta.1` are not offered.

| File of the release | For |
|---|---|
| `PhUninstaller-X.Y.Z-windows-x64.exe` | Installing by hand, and the update on Windows |
| `PhUninstaller-X.Y.Z-macos-apple-silicon.dmg` | Installing by hand |
| `PhUninstaller-X.Y.Z-macos-apple-silicon.app.tar.gz` | The update on macOS |
| `latest.json` | The newest version, and the address and signature of each file |

**The key.** The owner makes it once with `pnpm tauri signer generate`, on their own computer. The private part goes into the GitHub secret `TAURI_SIGNING_PRIVATE_KEY`, and if it has a password, that goes into `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. A second copy stays offline. The public part goes into `app/src-tauri/tauri.conf.json`. Changing it later cuts off everybody who has an older version.

The CI updates an installed copy on Windows and macOS with a key that it throws away, and sees that a wrong signature and a file of another version are refused.

## Versions

Semantic versions. The version is written once in `Cargo.toml`; Tauri reads it from there. `package.json` has a copy, and `pnpm check` compares the two.

## Release steps

1. All checks pass on `main`.
2. Hand tests for both systems are recorded.
3. `CHANGELOG.md` and the status in [03](03-FEATURES.md) are correct.
4. The owner agrees to the version. The version in `Cargo.toml` and `app/package.json` and the part `## [X.Y.Z]` in `CHANGELOG.md` are on `main`.
5. A tag `vX.Y.Z` on `main` starts `release.yml`. It stops if the tag is not the version, not on `main`, or has no notes, or if the secret key does not belong to the key in the app. It runs all checks of the CI, signs the files that passed them, and makes a **draft** with them, `latest.json` and `SHA256SUMS.txt`.
6. Download the draft's files, compare SHA-256, install on a clean virtual machine, update from the version before.
7. The owner publishes. From that moment installed copies offer the new version.

Older releases stay available. Uninstalling PhUninstaller is part of the hand test.
