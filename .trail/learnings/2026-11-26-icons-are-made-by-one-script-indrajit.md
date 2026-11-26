---
title: "Icons are made by one script from SVG sources, and a dark gradient must not go through an SVG filter"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 15, tokens: 193928 }
id: l-c5da273f
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/expo/App.tsx
  - apps/expo/src/common/Button.tsx
  - apps/expo/src/common/Chevron.tsx
  - apps/expo/src/common/ErrorNote.tsx
  - apps/expo/src/common/ThemeIcon.tsx
  - apps/expo/src/common/styles.ts
  - apps/expo/src/features/vpn/VpnSection.tsx
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
---

## Decided
All icon files (PNG sizes, the macOS .icns, the .ico, tray images, Expo images, brand PNG files) are made by one script from a few SVG sources. Edit a source, run the script, commit the result. Nobody edits a PNG by hand.

There are two drawings of the app icon. The main one is for 48 px and larger. A second, simpler one (larger opening, thicker ears, no rings) is for 16 to 32 px, because the main drawing turns to mush at those sizes.

The PNG files that go into the Linux package are cut tighter than the macOS icon. macOS wants a wide empty margin around the tile. Linux launchers show icons edge to edge, so a macOS-style file looks small next to other apps.

The tray glyph has thicker ears and a wider gap than the logo mark, so it stays clear at 18 pt.

## Tried and ruled out
- The gradient tile with a drop-shadow filter on it: the dark gradient came out with visible horizontal steps (single colour channels jumped by up to 9 levels in one row). The cause is that librsvg runs filters in linear colour with 8 bits, and dark colours lose precision there.
- `color-interpolation-filters="sRGB"` on the `<filter>` element: no effect in rsvg-convert 2.63, the steps stayed.
- A fine noise layer to hide the steps: it hid them, but it made the .icns file about two times as large, and it treated the symptom.
- `tauri icon` to make the sizes: it cannot use a second drawing for small sizes or a tighter cut for Linux.

## Watch out
- The fix for the steps: only a plain dark tile goes through the shadow filter. The gradient tile is drawn on top of it with no filter. Keep it that way when you change the icon.
- To check for steps, read pixel values along one column of the 1024 px file. A preview image can show stripes that are not in the file, and can hide ones that are.
- The Linux package config lists its own PNG sizes. The first PNG in that list is the one Tauri puts in the program as the window icon, so the first entry is 128 px, not 16 px.
- The Linux package was not built on the Mac where this was made, so the installed icon sizes on Linux are not yet seen.

In the code:
- `scripts/make_icons.py` makes the files. It needs `rsvg-convert`; `.icns` needs `iconutil` (macOS only).
- Sources: `apps/desktop/src-tauri/icons/icon.svg`, `icon-small.svg`, `tray.svg`, `tray-linux.svg`, and `brand/mark.svg`, `brand/logo.svg`, `brand/logo-white.svg`.
- Linux sizes: `bundle.icon` in `apps/desktop/src-tauri/tauri.linux.conf.json`.
