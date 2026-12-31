# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- The start page of the project has download buttons for Windows and macOS, pictures and the steps to install.

## [1.0.0] - 2026-12-31

The first release, for Windows 11 and macOS 15.

### Not tested yet

- Removing apps was run on throwaway machines at GitHub only, not on a computer in daily use. Keep a backup, and try it first with an app that you can do without.
- The prompts for administrator rights of Windows and macOS were not tried by a person.
- One user saw the window hang. The cause is not found yet.

### Added

- Project documents, decision records and skills for AI coding agents. Documents only, no code.
- Phase 1: app window with side bar, settings and theme, the engine workspace with settings and background jobs, automatic checks, and test builds for Windows and macOS.
- Phase 2: the list of installed apps on Windows (registry and Microsoft Store) and macOS, with icons, sizes, search, sorting, details and "Open folder". An explanation of Full Disk Access on macOS. The commands `phu list` and `phu info`. All of it only reads.
- Phase 3: a preview of what removing an app would take, with the reason for every item, what is shared with other apps, and the app's own uninstaller. The safety rules for paths and registry keys. The command `phu plan`. Nothing is removed.
- Phase 4: removing apps. The app's own uninstaller runs first, then the chosen leftovers go to the Recycle Bin or the Trash. What needs administrator rights goes to a quarantine, with one prompt. Registry keys are saved before they are deleted. History lists every removal and puts it back. The commands `phu remove`, `phu history` and `phu restore`.
- Phase 5: the Leftovers screen finds files of apps that are gone and says how it knows that. Expert mode in the settings also shows folders with an unknown owner, one at a time. The Cleanup screen lists caches, logs, crash reports, old temporary files and developer files. Nothing is ticked at the start, everything is reviewed, and History puts it back. The commands `phu leftovers` and `phu cleanup`.
- Phase 6: the Startup screen lists what starts by itself, says to which app it belongs, and switches it off and on without deleting anything. The Extensions screen finds installers in Downloads and, on a Mac, screen savers, settings panes and plug-ins, and lists the extensions of Chrome, Edge, Brave and Firefox. The commands `phu startup` and `phu extensions`.
- Phase 7: the Updates screen looks for newer versions of apps when asked, through WinGet on Windows, and through the app's own feed, the App Store and Homebrew on macOS. It opens the publisher's page and installs nothing. PhUninstaller looks for a new version of itself at the start, which can be switched off, and installs it with one click after checking its signature. The command `phu updates`. A user guide. The license texts of all libraries come with the app, and its uninstaller on Windows warns if files are still in the quarantine. A workflow that makes a draft of a release.
- After a first read-only test on a real Windows computer: a folder that may hold a database, messages or web pages of the user is not ticked and says why. Apps whose folder was only worked out show the recorded size if it is larger. A package for the menu of the Explorer no longer counts as another app. The list of extensions leaves out what the browser brought itself, and the Startup screen leaves out empty entries.
- A new look after the owner's screenshots: a blue side bar, cards on the left and details on the right, Expert mode as a switch on every list screen, settings in a dialog, filters for startup programs, and up-to-date apps on the Updates screen. Leftovers is now called Remaining Files, and Startup is called Startup Programs. Long lists are drawn piece by piece.
- Clickable designs of Applications, Review, Result and History, with made-up apps.

### Fixed

- The window stopped for moments while long lists were read or measured. Rows now arrive and are drawn in bundles, slow questions no longer hold up other answers, and measuring leaves half of the processor free. "Stop" also works while Cleanup looks for old temporary files.
- While a review is prepared, its sign now turns, so waiting does not look like a stop.
