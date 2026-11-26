---
title: "On macOS the page fills the window to its top edge, because the system title bar kept its old colour after a theme change"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 7, tokens: 85150 }
id: l-f458b129
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/src/window.rs
  - apps/desktop/src-tauri/capabilities/default.json
---

## Decided
On macOS the window has no separate title bar. The page goes up to the top edge and the three window buttons lie over it. The page keeps an empty strip of 28 at the top for the buttons, and a drag on that strip moves the window. Linux keeps the title bar of the system.

## Tried and ruled out
- The title bar of the system: after a change from light to dark in the app, the page turned dark and the title bar stayed white. Seen in pictures of the real window on macOS 27.2, also with the setting "system" on a dark Mac. Tauri sets only the appearance of the whole app, and the code of Tauri and tao has no call that could repaint the bar.
- A search for the cause inside AppKit: stopped. With the page under the bar there is no system surface left that can go stale.

## Watch out
- The drag strip needs the permission `core:window:allow-start-dragging`. Without it the window cannot be moved.
- The strip is found by the word "Macintosh" in the user agent, so a Mac browser shows it too.
- To take a picture of the real window: start the built app with `WARREN_AUTOMATION=1`, send `theme:<setting>`, and use `screencapture -l<window id>`. Do this only when no tunnel is open, because `quit` closes tunnels. The Swift of swiftly cannot build CoreGraphics here; use `xcrun swift`.

In the code: `run` in `apps/desktop/src-tauri/src/window.rs`, `apps/expo/src/common/TitleStrip.tsx`, `apps/desktop/src-tauri/capabilities/default.json`.
