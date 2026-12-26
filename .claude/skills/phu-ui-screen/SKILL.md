---
name: phu-ui-screen
description: Use when building or changing a PhUninstaller screen, dialog, component, colour or text.
---

# Screens

Read first: `docs/08-UI-UX.md`. A new screen needs a sketch the owner has approved.

## Steps

1. Write all texts in `app/src/locales/en.json` first. Use the word list in the document.
2. Build every state: not scanned, scanning, ready, empty, failed, partly read.
3. Use React Aria Components for controls and the colour names from the tokens. No colour values in components.
4. JavaScript with JSDoc only. No `.ts` or `.tsx` files.
5. Look at the screen, do not only read the code: light, dark, 800 × 560, 200% text.

## Checks

- [ ] The keyboard reaches everything, and the focus is visible.
- [ ] A dialog gives the focus back when it closes, and Escape closes it.
- [ ] Unknown size shows "Unknown", never 0.
- [ ] A long path and a long app name do not break the layout.
- [ ] Red is used only for permanent deletion and errors.
- [ ] The screen says what cannot be undone, before the click.
- [ ] Name, logo, drawings and texts are our own. The layout follows decision 0008.
- [ ] A long list uses `GrowingList`, and its rows are memoized.
- [ ] Vitest for the states, Playwright with axe for the flow.
