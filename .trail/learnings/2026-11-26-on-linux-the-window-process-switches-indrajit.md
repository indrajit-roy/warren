---
title: "On Linux the window process switches the GTK theme name, or the page stays dark"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
id: l-0f406cfc
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/tray.rs
  - apps/desktop/src-tauri/src/vpn.rs
  - apps/desktop/src-tauri/src/window.rs
  - apps/desktop/src-tauri/tauri.conf.json
  - docs/vpn-plan.md
  - scripts/bench_memory.py
  - scripts/check_app.py
---

## Decided
- In light mode, the Linux window process sets its own GTK theme to the light variant of the system theme (for example "Yaru-dark" becomes "Yaru"). Only this process changes, not the system setting.

## Tried and ruled out
- Tauri's `set_theme` alone: on Linux it only sets GTK's "prefer dark" flag. WebKitGTK also takes a theme whose name ends in "-dark" as dark, so with a dark system theme both pages (`light-dark()` in the Vite page, `useColorScheme` in the Expo page) stayed dark.

## Watch out
- GTK calls must run on the main thread. Theme messages from the tray arrive on a reader thread, so `apply_theme` goes through `run_on_main_thread`.

In the code: apps/desktop/src-tauri/src/window.rs (apply_gtk_theme), gtk 0.18 as a Linux-only dependency in apps/desktop/src-tauri/Cargo.toml.
