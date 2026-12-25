# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Project documents, decision records and skills for AI coding agents. Documents only, no code.
- Phase 1: app window with side bar, settings and theme, the engine workspace with settings and background jobs, automatic checks, and test builds for Windows and macOS.
- Phase 2: the list of installed apps on Windows (registry and Microsoft Store) and macOS, with icons, sizes, search, sorting, details and "Open folder". An explanation of Full Disk Access on macOS. The commands `phu list` and `phu info`. All of it only reads.
- Phase 3: a preview of what removing an app would take, with the reason for every item, what is shared with other apps, and the app's own uninstaller. The safety rules for paths and registry keys. The command `phu plan`. Nothing is removed.
- Phase 4: removing apps. The app's own uninstaller runs first, then the chosen leftovers go to the Recycle Bin or the Trash. What needs administrator rights goes to a quarantine, with one prompt. Registry keys are saved before they are deleted. History lists every removal and puts it back. The commands `phu remove`, `phu history` and `phu restore`.
- Clickable designs of Applications, Review, Result and History, with made-up apps.
