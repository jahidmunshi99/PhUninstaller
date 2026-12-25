# Read-only test on a real Windows computer

- Program: a debug build of `phu`, which refuses every removal and every switch
- Date: 2026-12-25
- Computer: the owner's, Windows 11 Pro, build 26300, normal user without administrator rights
- Names of the owner's apps and folders are left out on purpose

Nothing was removed, switched or installed. The program only read, and its answers were compared with those of Windows.

| What | Compared with | Result |
|---|---|---|
| 97 apps, 234 hidden entries | The registry, for the 61 programs that are not from the Store | All 61 agree |
| Startup items | `Win32_StartupCommand` and the values of Task Manager | The states agree. One empty entry was listed |
| Newer versions | `winget list` | Newer versions agree for the apps that are in the list |
| Leftovers | Read by hand | None in normal mode. Expert mode listed 30 folders, none ticked |
| Extensions of Chrome, Edge and Firefox | Read by hand | Names and versions were read. Two that the browsers brought themselves were listed |
| Cleanup | Read by hand | Caches, temporary files, developer files and installers were listed, and open apps were named |
| Plans of all 97 apps | Read by hand | See below |

## Problems found and changed

- The folder of a database server was ticked although the databases of the user are in it. The same was true for a messenger and for a web server.
- An app whose folder was worked out from its icon got the size of its folder for pictures.
- A hidden package for the menu of the Explorer counted as another app, so the folder of its own app was not ticked.
- Extensions that belong to the browser, and an empty startup entry, were listed.

## Known limits

- If a browser has installed web pages as apps, their folders are inside the data of the browser. The safety rules then do not offer that data.
- Programs that record neither a folder nor an icon, such as some MSI packages, have few or no items.

## Not tried

Every removal, the installer, the window, the prompt of Windows for administrator rights, and switching a startup item.
