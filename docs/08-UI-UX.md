# 08. UI and UX

## Principles

1. The user should always know what will happen, what did happen, and how to go back.
2. One main action per screen.
3. Calm language. No warnings about "junk" or "problems found", no speed claims.
4. The layout follows the screenshots of the reference app that the owner sent on 2026-12-26, see [0008](decisions/0008-layout-of-the-reference.md). Name, logo and drawings are our own.

## Layout

```text
+--------+----------------------+---------------------------------------+
| [icon] | Applications      (r) |                     ( ) Expert mode  |
|  Apps  | [Search     ] [Name] | +-----------------------------------+ |
| [icon] | 142 applications     | | [icon]  Name                  Size | |
| Startup| +------------------+ | |         Developer, status ...      | |
| [icon] | | [i] Name    Size | | +-----------------------------------+ |
|  ...   | +------------------+ | General                               |
|        | | [i] Name    Size | | | Version                        1.0 | |
| [icon] | +------------------+ +---------------------------------------+
|Settings| ...                  | You see everything ...     [Uninstall] |
+--------+----------------------+---------------------------------------+
```

- Blue side bar, 104 px wide. Each item is a square of 70 px with a small sign (22 px) above the word, and the open one is white. There are 16 to 24 px between them, depending on the height. In a window lower than 712 px the words do not fit, so squares of 40 px show only the signs, with the names as tooltips. The version stands at the bottom.
- Every list screen has two sides (`Panes.jsx`): cards on the left, and on the right what is chosen. Without a choice, the right side says what the screen is for.
- The main button is at the bottom right. "Remove" on Remaining Files, Cleanup and Extensions opens the review and moves nothing.
- "Select all remaining files" leaves out folders with an unknown owner.
- Expert mode is a switch on every list screen and also in the settings.
- The settings are a dialog over the open screen.
- Cleanup and Extensions show only the categories that are looked at on this system. "Nothing found" is never said about a place that was not looked at.
- Smallest window: 800 × 560. The main button is always visible at that size. Below 720 px, which only enlarged text reaches, the sides are below each other and the side bar has only signs.
- Long lists go through `GrowingList.jsx`, and their rows are memoized. A row gets only values that stay the same, or the window stops while a scan is running.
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

The light colours follow the owner's screenshots. Some are a little darker, so that every text reaches the contrast of WCAG AA. The dark colours are our own.

| Name | Light | Dark |
|---|---|---|
| `surface/chrome` | `#eef2f8` | `#0f1622` |
| `surface/pane` | `#f7f9fc` | `#141d2b` |
| `surface/panel` | `#ffffff` | `#1b2637` |
| `surface/hover` | `#e3e9f2` | `#263449` |
| `surface/backdrop` | `rgb(15 23 42 / 0.45)` | `rgb(0 0 0 / 0.55)` |
| `text/primary` | `#0f172a` | `#f1f5fb` |
| `text/secondary` | `#56667c` | `#a9b7cb` |
| `text/on-accent` | `#ffffff` | `#0a1b33` |
| `accent/base` | `#0b5fe0` | `#7db3ff` |
| `accent/soft` | `#eaf2ff` | `#1a3357` |
| `line/control` | `#73839a` | `#7587a0` |
| `line/divider` | `#dbe3ee` | `#2c3a50` |
| `danger/base` | `#b0123f` | `#ff8fa8` |
| `warning/base` | `#8f4408` | `#f2c04b` |
| `warning/soft` | `#fef6e7` | `#33291a` |
| `success/base` | `#15703a` | `#6fd38f` |
| `brand/top` | `#2470f0` | `#1b57bd` |
| `brand/middle` | `#0c60e6` | `#1247a3` |
| `brand/bottom` | `#0a47b0` | `#0a2f73` |
| `brand/text` | `#ffffff` | `#ffffff` |
| `brand/active` | `#f7faff` | `#eaf2ff` |
| `brand/active-text` | `#0948b3` | `#0948b3` |

- Code uses the names, never the values.
- Red is only for permanent deletion and errors. Moving to the bin is a normal action with the accent colour.
- Colour never carries meaning alone.
- With a Windows contrast theme, the system's colours are used.

## Type, space, icons

- System font: Segoe UI Variable on Windows, SF Pro on macOS. Bangla falls back to Nirmala UI or Kohinoor Bangla.
- Sizes: 11 (side bar only), 12, 13, 14, 16, 20 and 28 px. Body text 14 px. Numbers in tables use equal widths.
- Space in steps of 4 px. Cards in a list are at least 72 px high.
- One icon set: Lucide. Every icon has a fixed size.
- Movement lasts at most 150 ms and is off when the system asks for reduced motion.

## Accessibility

Target: WCAG 2.2 AA.

- Everything works with the keyboard. The focus is always visible.
- Checkboxes, switches and dialogs use React Aria Components.
- Progress and results are announced to screen readers, without repeating every row.
- Text can be enlarged to 200% without losing a button.

## Wording

| Use | Do not use |
|---|---|
| Move to Recycle Bin (Windows), Move to Trash (macOS) | Delete, Clean, Purge |
| Delete permanently | Remove, when it is permanent |
| Put back (the action), Back in place (the state) | Undo, Rollback |
| Remaining Files (the screen), leftovers (in sentences) | Junk, Garbage |
| 2 items could not be moved | Operation failed |

All text is in `app/src/locales/en.json`. English only in 1.0. Keep sentences whole in the file and use plural forms, so that Bangla can be added later.

## Before a screen is built

The owner sees a picture or a clickable sketch of each new screen first.

Applications, Review, Result, History, Leftovers, Cleanup, Startup and Extensions are drawn in `app/designs/`. They use the real components with made-up apps. `pnpm dev` shows them at `http://localhost:1430/designs/`, and `pnpm build:designs` makes one HTML file to send.
