---
title: "The theme setting is light, dark or system, chosen in a small menu behind the theme icon, and system is the setting at first start"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 11, tokens: 155085 }
id: l-2d67faf4
scope: repo
status: active
src: agent
touches:
  - apps/expo/src/features/theme/ThemeMenu.tsx
  - apps/desktop/src-tauri/src/protocol.rs
  - packages/core/src/theme-store.ts
---

## Decided
- On 2026-11-26 the user asked for the usual three choices in place of the light/dark toggle. With "system", the app has the theme of the system and changes when the system changes.
- The tray process owns the setting and saves it as one word. No saved file means "system".
- For "system" the app gives Tauri no theme (`set_theme(None)`), so the window and the page follow the system with no code of ours.
- In the window, the user chose "icon with a menu" from three rendered options: the icon button opens a small menu with System, Light and Dark and a check mark. The tray menu has a "Theme" submenu with the same three.

## Tried and ruled out
- Three words in the top bar: too much weight for a setting that is changed rarely.
- A quiet line below the list: easy to miss.
- A full-window backdrop inside the scroll view to catch outside clicks: it makes the page longer. The menu listens on the document for a pointer press and for Escape.

## Watch out
- The install script stops the running app with a normal signal, and the app closes all tunnels when it quits. Tell the user before an install.
- Do not run `check_app.py` while the user has tunnels open: its `quit` step closes them too.
- On Linux, "system" keeps the GTK theme name read at start. Not tested on Linux.
- The menu must have an opaque fill and a shadow. It lies over the glass sheet.

In the code: `ThemeMode` in `apps/desktop/src-tauri/src/protocol.rs`, `set_theme` in `window.rs` and `tray.rs`, `packages/core/src/theme-store.ts`, `apps/expo/src/features/theme/ThemeMenu.tsx`.
