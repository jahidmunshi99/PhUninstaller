<div align="center">

<img src="app/src-tauri/icons/icon.svg" width="96" height="96" alt="PhUninstaller logo">

# PhUninstaller

**A free, open-source uninstaller and leftover cleaner for Windows 11 and macOS.**

Remove apps together with the files they leave behind.<br>
See everything before it goes, and put it back if you change your mind.

[![Latest version](https://img.shields.io/github/v/release/jahidmunshi99/PhUninstaller?label=version&color=1557B0)](https://github.com/jahidmunshi99/PhUninstaller/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-1557B0)](LICENSE)

<br>

<a href="https://github.com/jahidmunshi99/PhUninstaller/releases/download/v1.0.0/PhUninstaller-1.0.0-windows-x64.exe"><img src="docs/images/download-windows.svg" alt="Download for Windows 11" height="56"></a>
&nbsp;
<a href="https://github.com/jahidmunshi99/PhUninstaller/releases/download/v1.0.0/PhUninstaller-1.0.0-macos-apple-silicon.dmg"><img src="docs/images/download-macos.svg" alt="Download for macOS, Apple silicon" height="56"></a>

<sub>Free · No account · No subscription · No telemetry</sub>

<sub>Created by <a href="https://github.com/jahidmunshi99"><b>Jahid Munshi</b></a></sub>

<br>

<img src="docs/images/review.png" alt="The review before a removal: the app's own uninstaller, then each leftover with its path, its size and the reason why it belongs to the app" width="860">

<sub>The review before anything is removed. The apps in these pictures are made up.</sub>

</div>

> [!IMPORTANT]
> This is the first version. Removing apps was tested on throwaway machines only, not yet on a computer in daily use.
> Keep a backup of your files, and try it first with an app that you can do without.

## Download

| Your computer | Needs | Download |
|---|---|---|
| **Windows** (64-bit, x64) | Windows 11 | [Download 1.0.0](https://github.com/jahidmunshi99/PhUninstaller/releases/download/v1.0.0/PhUninstaller-1.0.0-windows-x64.exe) |
| **Mac with Apple silicon** (M1 or newer) | macOS 15 or later | [Download 1.0.0](https://github.com/jahidmunshi99/PhUninstaller/releases/download/v1.0.0/PhUninstaller-1.0.0-macos-apple-silicon.dmg) |

There is no version for Macs with an Intel processor. Linux comes after 1.0.
All versions, their notes and the checksums are on the [releases page](https://github.com/jahidmunshi99/PhUninstaller/releases).

## Install

The files have no paid signature, so Windows and macOS warn you at the first start. Get them only from this page.

**Windows 11**

1. Open the `.exe` file.
2. At "Windows protected your PC" choose **More info**, then **Run anyway**.
3. Allow the administrator rights. PhUninstaller goes to Program Files, where other programs cannot change it.

**macOS**

1. Open the `.dmg` file and drag PhUninstaller to **Applications**.
2. Open it once. macOS says that it could not check the app.
3. Open **System Settings › Privacy & Security** and choose **Open Anyway** next to PhUninstaller.

Leave SmartScreen, your antivirus and Gatekeeper switched on. PhUninstaller does not need you to switch off any of them.

**New versions come to you.** PhUninstaller looks for a new version of itself at the start and shows a line when there is one.
Press **Update now**, and it loads the version, checks its signature and installs it. You can switch the check off in the settings.

## What you can do with it

| Screen | What you get |
|---|---|
| 📦 **Applications** | Every installed app with its size, publisher and version. Uninstall it together with its leftovers. |
| 🚀 **Startup Programs** | Switch off programs that start with the computer, and switch them back on. |
| 🧩 **Extensions** | See your browser extensions, and find old installers in Downloads and plug-ins on a Mac. |
| 🔎 **Remaining Files** | Find files of apps that are already gone. |
| 🧹 **Cleanup** | Clear caches, logs, crash reports, old temporary files and developer files. |
| 🔄 **Updates** | See which apps have a newer version, and open the publisher's page. |
| ↩️ **History** | See everything that was removed, and put it back. |

<details open>
<summary><b>See more pictures</b></summary>
<br>

| Applications | Remaining Files |
|---|---|
| <img src="docs/images/applications.png" alt="The list of installed apps, with the details of one app beside it" width="420"> | <img src="docs/images/remaining-files.png" alt="Files left behind by three apps that are gone" width="420"> |
| **Cleanup** | **History, dark theme** |
| <img src="docs/images/cleanup.png" alt="Caches, crash reports, temporary files and developer files with their sizes" width="420"> | <img src="docs/images/history.png" alt="An earlier removal with a button to put its files back" width="420"> |

</details>

## How to remove an app

1. Choose the app in **Applications** and press **Uninstall**.
2. Read the list. It shows every file, folder and registry key, and why it belongs to the app. Only sure matches are ticked.
3. Confirm. On Windows the app's own uninstaller runs first, then the leftovers are moved.
4. Changed your mind? Open **History** and press **Put back**.

> [!NOTE]
> What an app's own uninstaller deletes cannot be put back by PhUninstaller. The review screen says so before you confirm.

The [user guide](docs/13-USER-GUIDE.md) explains every screen and what to do when something goes wrong.

## Our promises

- **Nothing hidden.** You see the full list, with the path and the reason for every item, before anything is removed.
- **Nothing lost by surprise.** Files go to the Recycle Bin, the Trash or PhUninstaller's own quarantine. It deletes nothing permanently unless you ask for exactly that.
- **No guessing.** Only strong evidence is ticked for you. Guesses are shown unticked.
- **Private.** PhUninstaller collects nothing about you. It uses the internet only to look for newer versions, and the documents say [who is asked](docs/05-SAFETY-MODEL.md#network-and-privacy).

## Help and feedback

Found a problem or have an idea? [Open an issue](https://github.com/jahidmunshi99/PhUninstaller/issues/new).
Logs can hold the names of your apps and folders, so read them before you attach them. For a security problem follow [SECURITY.md](SECURITY.md).

## For developers

PhUninstaller is built with Tauri 2, Rust, React (JavaScript only) and Tailwind CSS.
[Build and release](docs/10-BUILD-AND-RELEASE.md) has the setup, [docs/README.md](docs/README.md) lists all documents, and [CONTRIBUTING.md](CONTRIBUTING.md) has the rules.
AI coding agents start with [AGENTS.md](AGENTS.md).

<details>
<summary><b>Project documents</b></summary>
<br>

| Document | What it covers |
|---|---|
| [User guide](docs/13-USER-GUIDE.md) | Installing and using the app |
| [Features](docs/03-FEATURES.md) | Every feature and its state |
| [Safety model](docs/05-SAFETY-MODEL.md) | What may be removed, how, and how it comes back |
| [Matching engine](docs/06-MATCHING-ENGINE.md) | How a file is linked to an app |
| [Architecture](docs/04-ARCHITECTURE.md) | System parts and boundaries |
| [Platforms](docs/07-PLATFORMS.md) | Windows, macOS and Linux |
| [Testing](docs/09-TESTING.md) | Test levels and hand tests |
| [Roadmap](docs/11-ROADMAP.md) | Phases and what comes next |
| [Decisions](docs/decisions/README.md) | Why things are the way they are |
| [Changelog](CHANGELOG.md) | What changed in each version |

</details>

## Credits

PhUninstaller is created and maintained by **[Jahid Munshi](https://github.com/jahidmunshi99)**, full-stack developer and UI/UX designer.
It builds on open-source work such as Tauri, Rust and React; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## ☕ Buy me a cup of tea

PhUninstaller is free, and I build it because I enjoy it.
If you would like to treat me to a cup of tea, [send me a message](https://linkedin.com/in/ebookformattingexpert). Thank you! ধন্যবাদ!

## License

PhUninstaller's own code is released under the [MIT License](LICENSE). Third-party components keep their own licences.

<div align="center"><sub>PhUninstaller · Made by <a href="https://github.com/jahidmunshi99">Jahid Munshi</a></sub></div>
