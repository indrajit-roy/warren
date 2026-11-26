---
title: "The download page is light, on warm paper, with the menu bar picture and the large pale mark"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 19, tokens: 248231 }
id: l-972163b0
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/package.json
  - apps/desktop/src-tauri/tauri.conf.json
  - apps/desktop/src-tauri/tauri.macos.conf.json
  - apps/expo/App.tsx
  - apps/expo/src/common/AsyncSwitch.tsx
  - apps/expo/src/common/Button.tsx
  - apps/expo/src/common/Checkbox.tsx
  - apps/expo/src/common/SwitchBody.tsx
---

## Decided
The download page is a light page on warm paper. One narrow text column reads like a note. A picture of the system bar is at the top, with the real Warren menu open. The large pale mark (the rabbit in the opening) is behind the menu and goes past the right edge. The owner chose this mix from four rendered options: the paper column, plus the menu of a second option, plus the large mark of a third.

The bar items, the menu and the mark hang from the right edge of the screen, as on a real desktop. The text column hangs from the left of the page container. On Linux the bar is black with the clock in the middle, as in GNOME.

## Tried and ruled out
- The first page: dark blue gradient, a glow, a glass card, step numbers in circles. The owner said it was too dark and looked made by a machine.
- The menu and mark fixed to the page container: the mark was cut by the screen edge by a small, different amount at each width, which looked like a mistake.
- The mark behind the heading on a phone: the heading ran through the rabbit. On a phone the mark is small and the heading starts below it.

## Watch out
- The menu picture must show the same items as the real tray menu. Change it when the tray menu changes.
- Below 1120 px there is no room for the menu next to the text, so only the bar and a smaller mark show.
- Headless Chrome on macOS does not make a window narrower than 500 px. To check a phone width, load the page in an iframe of that width.
- The page font is a small subset of Figtree (basic Latin). A new character outside it falls back to the system font.

In the code: apps/web/src/App.svelte (`.bar`, `.art`, `.disc`, `.menu`), apps/web/src/app.css (colours), `build_menu` in apps/desktop/src-tauri/src/tray.rs, apps/web/public/fonts/figtree.woff2, scripts/make_icons.py (copies logo.svg, mark.svg, tray.svg to apps/web/public).
