# 08. UI and UX

## Principles

1. The user should always know what will happen, what did happen, and how to go back.
2. One main action per screen.
3. Calm language. No warnings about "junk" or "problems found", no speed claims.
4. PhUninstaller has its own look. Do not copy the reference app's layout, icons or blue side bar.

## Layout

```text
+--------------------------------------------------------------+
| PhUninstaller                                     - [ ] x     |
+---------------+----------------------------------------------+
| Applications  |  Applications            [Search      ] Sort  |
| Leftovers     |  142 apps, 8 system entries hidden            |
| Cleanup       |                                               |
| Startup       |  [icon] Name        Publisher   Version Size  |
| Extensions    |  [icon] Name        Publisher   Version Size  |
| Updates       |  ...                                          |
|               |                                               |
| History       +----------------------------------------------+
| Settings      |  Name            [Open folder]   [Uninstall]  |
+---------------+----------------------------------------------+
```

- Side bar with icon and word, 208 px wide. It becomes icons with tooltips below 900 px.
- The list is a table. The selected app opens a panel below or at the side, depending on the width.
- Smallest window: 800 × 560. The main button is always visible at that size.
- New features get a place in the side bar through the feature list, see [12](12-ADDING-FEATURES.md).

## Review screen

The most important screen. It is a full page inside the window, not a small dialog.

```text
Remove Example Editor?

1. Its own uninstaller runs first                    Cannot be undone
   C:\Program Files\Example\unins000.exe

2. These leftovers are moved                         Can be put back
   [x] Example Editor     AppData\Roaming\Example Editor     210 MB
       Named exactly like this app
   [x] HKCU\Software\Example\Editor                    Registry key
       Inside the Example key and named Editor
   [ ] Example            AppData\Local\Example              12 MB
       Also used by Example Viewer

   4 items only loosely match this app.  Show

3 selected, 222 MB              [Cancel]  [Uninstall and move]
```

- The path can be selected and copied, and opened in the file manager.
- The group heading says whether the items can be put back.
- Enter does not press the main button when the screen opens. The focus is on the heading.
- For administrator rights, a shield is on the button and the text says that Windows or macOS will ask.

## States of every screen

| State | Shows |
|---|---|
| Not scanned | What the screen does, and a button |
| Scanning | Rows as they arrive, count so far, Cancel |
| Ready | The list |
| Ready and empty | "No leftovers found", with the time of the scan |
| Failed | What failed, what it means, Try again |
| Partly read | The list and a line such as "3 folders could not be read" |

Sizes: `210 MB`, `about 210 MB` when part could not be read, `Unknown` when nothing could.

## Result screen

It starts with one sentence that says what happened.

| Case | Headline |
|---|---|
| All done | Example Editor was removed |
| Uninstaller had removed everything | Example Editor was removed. Nothing was left behind |
| Some items refused | Example Editor was removed. 2 items were left in place |
| Uninstaller cancelled | Nothing was changed |
| Administrator prompt cancelled | 3 items were moved. 2 need administrator rights and were left in place |

Then the list, the way to History, and that space comes back when the Recycle Bin or the Trash is emptied.

## Colours

The starting point is a part of the colour set the owner approved for Ph Reader, so that the Ph apps look related. The light green is slightly darker here, for contrast on hovered rows. The owner can choose another accent before Phase 1 ends.

| Name | Light | Dark |
|---|---|---|
| `surface/chrome` | `#F3F4F6` | `#16191D` |
| `surface/panel` | `#FFFFFF` | `#1B1F24` |
| `surface/hover` | `#E9EBEE` | `#262B32` |
| `text/primary` | `#111418` | `#F1F3F5` |
| `text/secondary` | `#4A525D` | `#A3ACB7` |
| `text/on-accent` | `#FFFFFF` | `#0A1B33` |
| `accent/base` | `#1557B0` | `#7DB3FF` |
| `accent/soft` | `#E3EEFC` | `#1A2F4F` |
| `line/control` | `#7C8591` | `#6C7683` |
| `line/divider` | `#C6CBD2` | `#323840` |
| `danger/base` | `#B0123F` | `#FF8FA8` |
| `warning/base` | `#755C00` | `#F2D04B` |
| `success/base` | `#1B7038` | `#6FD38F` |

- Code uses the names, never the values.
- Red is only for permanent deletion and errors. Moving to the bin is a normal action with the accent colour.
- Colour never carries meaning alone.
- With a Windows contrast theme, the system's colours are used.

## Type, space, icons

- System font: Segoe UI Variable on Windows, SF Pro on macOS. Bangla falls back to Nirmala UI or Kohinoor Bangla.
- Sizes: 12, 13, 14, 16, 20 and 28 px. Body text 14 px. Numbers in tables use equal widths.
- Space in steps of 4 px. Rows are 44 px high, 36 px in the compact setting.
- One icon set: Lucide. Every icon has a fixed size.
- Movement lasts at most 150 ms and is off when the system asks for reduced motion.

## Accessibility

Target: WCAG 2.2 AA.

- Everything works with the keyboard. The focus is always visible.
- Tables, checkboxes and dialogs use React Aria Components.
- Progress and results are announced to screen readers, without repeating every row.
- Text can be enlarged to 200% without losing a button.

## Wording

| Use | Do not use |
|---|---|
| Move to Recycle Bin (Windows), Move to Trash (macOS) | Delete, Clean, Purge |
| Delete permanently | Remove, when it is permanent |
| Put back (the action), Back in place (the state) | Undo, Rollback |
| Leftovers | Junk, Garbage |
| 2 items could not be moved | Operation failed |

All text is in `app/src/locales/en.json`. English only in 1.0. Keep sentences whole in the file and use plural forms, so that Bangla can be added later.

## Before a screen is built

The owner sees a picture or a clickable sketch of each new screen first.

Applications, Review, Result, History, Leftovers, Cleanup, Startup and Extensions are drawn in `app/designs/`. They use the real components with made-up apps. `pnpm dev` shows them at `http://localhost:1430/designs/`, and `pnpm build:designs` makes one HTML file to send.
