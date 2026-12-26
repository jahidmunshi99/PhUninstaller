# PhUninstaller

A desktop app that uninstalls programs properly, finds the files they leave behind, and lets you put a removal back.

> **Status: 1.0.0.** [Download it for Windows 11 or macOS 15](https://github.com/jahidmunshi99/PhUninstaller/releases/latest) and read the [user guide](docs/13-USER-GUIDE.md) first. The app lists what is installed, removes apps with their leftovers, finds files of apps that are gone, clears caches, switches startup items, lists browser extensions, finds old installers, looks for newer versions and puts things back. **Removing apps was tested on throwaway machines only, not yet on a computer in daily use, so keep a backup and try it with an app that you can do without.** See the [roadmap](docs/11-ROADMAP.md).

## What it will do

| Screen | What you can do there |
|---|---|
| Applications | See every installed app with its size, publisher and version, and uninstall it together with its leftovers |
| Startup | Switch off programs that start with the computer, and switch them back on |
| Extensions | See browser extensions, and find old installers in Downloads and plug-ins on a Mac |
| Leftovers | Find files from apps that are already gone |
| Cleanup | Clear caches, logs, crash reports and build output |
| Updates | See which apps have a newer version published |
| History | See everything that was removed, and put it back |

## Four promises

1. You see the full list, with the path and the reason for every item, before anything is removed.
2. PhUninstaller moves files to the Recycle Bin, the Trash or its own quarantine. It deletes nothing permanently unless you ask for exactly that.
3. Only strong evidence is ticked for you. Guesses are shown unticked.
4. PhUninstaller collects nothing about you. It uses the internet only to look for newer versions, of itself at every start unless you switch that off, and the documents say [who is asked](docs/05-SAFETY-MODEL.md#network-and-privacy).

An app's own uninstaller is outside promise 2: it deletes its own files, and PhUninstaller cannot bring those back. The app will say so on the review screen.

## Planned platforms

| Platform | Plan |
|---|---|
| Windows 11, x64 | First. In 1.0 |
| macOS 15 or later, Apple silicon | In 1.0 |
| Linux | After 1.0. The engine is compiled and tested on Linux from the first phase |

## Documents

How to use the app is in the [user guide](docs/13-USER-GUIDE.md). Developers start with [docs/README.md](docs/README.md). AI coding agents start with [AGENTS.md](AGENTS.md).

## Credits and license

PhUninstaller is released under the [MIT License](LICENSE).

The idea and feature set follow [BHUninstaller](https://github.com/wpexpertinbd/BHUninstaller) by Benjamin Biswas (BiswasHost), also MIT. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). PhUninstaller is a separate project and is not made or endorsed by BiswasHost.
