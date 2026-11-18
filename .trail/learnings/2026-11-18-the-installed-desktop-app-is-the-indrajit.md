---
title: "The installed desktop app is the Expo window build, not the web window build"
author: Indrajit-roy-sc
date: 2026-11-18
branch: main
id: l-ba521df3
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/tauri.expo.conf.json
  - apps/web/src/VpnProfileCard.tsx
  - apps/expo/src/features/vpn/ProfileRow.tsx
---

## Decided
Reinstall the app in /Applications with the Expo window build, because that is the build the user uses day to day and its VPN profiles open with a slide animation.

## Watch out
There are two window builds of the same desktop app. The web build has no slide animation when a VPN profile opens, because its details render only when open (no `reveal` styles). Installing the web build by mistake made the user think the animations stopped working.

In the code:
- `vp run app:build:expo` builds with `apps/desktop/src-tauri/tauri.expo.conf.json` (window from `apps/expo/dist`). Use this one to reinstall.
- `vp run app:build` builds with `tauri.conf.json` (window from `apps/web/dist`).
- Web profile details: `apps/web/src/VpnProfileCard.tsx` renders `{isOpen && ...}`. Expo: `apps/expo/src/features/vpn/ProfileRow.tsx` uses `Collapsible`.
