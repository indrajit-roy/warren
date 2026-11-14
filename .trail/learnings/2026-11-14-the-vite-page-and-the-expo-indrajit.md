---
title: "The Vite page and the Expo page both stay for now, so their memory use can be compared before one is chosen"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 41, tokens: 74362 }
id: l-1440adc8
scope: repo
status: active
src: agent
touches:
  - scripts/bench_memory.py
---

## Decided
- The repository has separate apps and one shared package, because the user wants to keep both window pages alive and benchmark them in different scenarios on request, before one is removed.
- The stores, the data checks and the colour tokens are shared, because both pages must send the same commands to the tray process and show the same colours.
- The shared packages mobx, zod and the Tauri API have one version in the pnpm catalog, because two copies of mobx in one page stop the screen from updating.

## Tried and ruled out
- The Expo app as a standalone folder outside the workspace: it worked, but it needed a custom bundler rule to stop a second copy of mobx, and a second lock file.

## Watch out
- First numbers, release builds, window open: Vite page 108 MiB, Expo page 141 MiB. With 500 rows: 151 MiB and 328 MiB. The Expo page costs about four times more for each row. The tray process is the same in both.
- A new feature goes into both pages while both live. Do not remove one page unless the user asks.
- The check scripts test the Vite page only.

In the code: apps/desktop (Tauri shell), apps/web (Vite page), apps/mobile (Expo app), packages/core (shared). The switch is apps/desktop/src-tauri/tauri.expo.conf.json. The benchmark is scripts/bench_memory.py with --app and --rows.
