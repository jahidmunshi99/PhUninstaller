# 13. User guide

How to install and use PhUninstaller. The files are on the [releases page](https://github.com/jahidmunshi99/PhUninstaller/releases/latest).

## Before you start

- Windows 11 on an x64 computer, or macOS 15 or later on a Mac with Apple silicon.
- Keep a backup of your files. PhUninstaller can put back what it moved, but a backup is still the only way back when a drive fails.

## Install

Compare the checksum of the file with the one in `SHA256SUMS.txt` if you want to be sure that it is complete:

```text
Windows:  certutil -hashfile <file> SHA256
macOS:    shasum -a 256 <file>
```

### Windows

1. Open the `.exe` file.
2. The file has no paid signature, so Windows shows "Windows protected your PC". Choose "More info" and check that you got the file from this project's page. Then choose "Run anyway".
3. Windows asks for administrator rights, because PhUninstaller goes to Program Files, where other programs cannot change it.

### macOS

1. Open the `.dmg` file and drag PhUninstaller to Applications.
2. Open it. macOS says that it could not check the app, because the app is not registered with Apple.
3. Open System Settings, Privacy & Security, and choose "Open Anyway" next to PhUninstaller.

Leave SmartScreen, your antivirus and Gatekeeper switched on. PhUninstaller does not need you to switch off any of them.

On macOS some folders stay hidden until you give PhUninstaller Full Disk Access. The settings of the app show what is hidden and open the right page. PhUninstaller works without it. After an update you may have to remove the entry there and add it again.

## Remove an app

1. Choose the app in Applications and press "Uninstall".
2. Read the list. It shows every file, folder and registry key, and why PhUninstaller thinks that it belongs to the app. Only sure matches are ticked.
3. Confirm. On Windows the app's own uninstaller runs first. What it deletes cannot be put back.
4. The last screen says what was moved and what was left, with the reason.

Close the app before you remove it. PhUninstaller never closes an app for you.

## Put something back

Open History, choose the removal and press "Put back". This works for whole removals and for single items.

- Files are in the Recycle Bin or the Trash. When you empty it, they are gone for good.
- Files that needed administrator rights are in the quarantine, a folder of PhUninstaller. They use space until you delete them in History. That cannot be undone.
- If something new is in the old place, it is not overwritten.

## The other screens

| Screen | Good to know |
|---|---|
| Startup Programs | Switching an item off deletes nothing. Services, scheduled tasks and the login items of macOS are not listed |
| Extensions | Browser extensions are only shown. Remove them in the browser. Old installers and plug-ins can be moved to the bin |
| Remaining Files | Files of apps that are gone. Expert mode, the switch at the top right, also shows folders whose owner is unknown. Look closely at those |
| Cleanup | Caches, logs and developer files. Space comes back when you empty the bin |
| Updates | Looks for newer versions when you press the button. It opens the page of the publisher and installs nothing. "Not checked" means that nobody could say, so there may be a newer version |

## Internet

PhUninstaller uses the internet only for the Updates screen, and to look for a new version of itself. The Updates screen asks only when you press the button. The second check runs at every start, and you can switch it off in the settings. Which services are asked is in the [safety model](05-SAFETY-MODEL.md#network-and-privacy).

## Update PhUninstaller

When there is a new version, a line above the screen says so. Press "Update now". PhUninstaller loads it, checks its signature, closes and opens again. On Windows you are asked for administrator rights. History and quarantine stay.

If that does not work, press "Open the page", download the new version and install it over the old one.

## Command line

`phu` does the same without a window. It is not part of the installer yet and has to be built from the source code, see [10](10-BUILD-AND-RELEASE.md).

## Uninstall PhUninstaller

Look at History first. If files are still in the quarantine, put them back or delete them. The uninstaller on Windows warns you if you forgot.

- **Windows:** Settings, Apps, Installed apps.
- **macOS:** drag PhUninstaller from Applications to the Trash.

The history, the settings and the quarantine stay on the computer, so that a new installation can still put things back. The folders are listed in [04](04-ARCHITECTURE.md#files-the-app-writes) if you want to delete them.

## Something is wrong

- An app is missing: look at the note below the list. It says how many entries are hidden and which places could not be read.
- An item was left: the reason is beside it. Often a program still uses the file. Restart the computer and look for leftovers.
- Report a problem on the [issues page](https://github.com/jahidmunshi99/PhUninstaller/issues). The logs help, but they can hold the names of your apps and folders, so read them before you send them. For a security problem follow [SECURITY.md](../SECURITY.md).
