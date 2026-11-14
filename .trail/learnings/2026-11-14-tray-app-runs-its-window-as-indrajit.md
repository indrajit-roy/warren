---
title: Tray app runs its window as a separate process to save memory
author: Indrajit-roy-sc
date: 2026-11-14
standing: true
id: l-dbbc3560
scope: repo
status: active
src: init-sessions
---

## Decided
- The first version of the app was built so the always-running tray stays small. The React window lives in its own process and does not stay loaded in the tray.
- In the code: Tauri 2 app in `src-tauri`. Keep UI code in the separate window process. Do not move React into the tray process.

_From past Claude sessions here, Nov 14._
