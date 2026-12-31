---
name: phu-release
description: Use when preparing a PhUninstaller version, installer, signature, update file or release notes.
---

# Release

Read first: `docs/10-BUILD-AND-RELEASE.md`. Only the owner publishes and only the owner spends money.

## Before the tag

- [ ] All checks pass on `main`.
- [ ] Private vulnerability reporting is switched on, as `SECURITY.md` promises.
- [ ] No open bug can lose files.
- [ ] Hand tests for Windows and macOS are recorded in `docs/test-reports/`.
- [ ] The version is the same in all files.
- [ ] The owner has agreed to this version by its number. Without that, no tag.
- [ ] `CHANGELOG.md`, feature status and `THIRD_PARTY_NOTICES.md` are correct.
- [ ] The key in `tauri.conf.json` is the one of the version before. Another one cuts off everybody who has it.
- [ ] No secret, private path or personal data is in the repository or the package.

## The draft

1. The tag on `main` starts `release.yml`, which runs all checks and makes a draft. Do not publish it.
2. Download the files and compare SHA-256.
3. On clean virtual machines: install, start, uninstall one test app, put it back, update from the version before, uninstall PhUninstaller.
4. Write the notes: what is new, what is fixed, what is not tested, and that the files are unsigned if they are.
5. Ask the owner to publish.
6. After that, put the new version in the download links of `README.md`, and new pictures in `docs/images` if the screens changed. Not earlier, because the links would lead nowhere.

## Never

- Delete or replace files of a published release. Make a new version.
- Put a signing key in a file, a log or a chat.
- Tell users to switch off SmartScreen, antivirus or Gatekeeper.
