---
title: On tablet widths the download page only hides the menu picture; the large mark keeps its desktop size and place
author: Indrajit-roy-sc
date: 2026-11-27
branch: feat/linux-support
cost: { minutes: 7, tokens: 44511 }
id: l-b868fd49
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/tauri.conf.json
  - apps/web/src/App.svelte
---

## Decided
From 600px to 1119px wide, the menu picture is hidden because it does not fit beside the text. The large rabbit mark stays exactly as on desktop. The owner said the desktop size is right and moving or shrinking it on a tablet does not make sense.

## Tried and ruled out
- Moving the mark up to the top corner, behind the heading, on tablet (the old rule).
- Keeping its place but making it smaller (480px): the owner said there is no reason to resize it.

## Watch out
Only phones (599px and narrower) move the mark to the corner and make it small.

In the code: apps/web/src/App.svelte, the `@media (max-width: 1119px)` block only hides `.menu`.
