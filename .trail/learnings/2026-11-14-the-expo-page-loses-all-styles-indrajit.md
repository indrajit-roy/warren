---
title: The Expo page loses all styles in a release build unless Tauri is told not to add a nonce to the style rule
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 1, tokens: 1308 }
id: l-124e15a0
scope: repo
status: active
src: agent
touches:
  - src-tauri/tauri.conf.json
---

## Decided

The Tauri config for the Expo page turns off Tauri's change of the style part of the content security policy, because otherwise the browser blocks every style rule of the page in a release build. The Vite page keeps the strict default, because its styles are a file and are not blocked.

## Tried and ruled out

Looking for the fault in the Expo export or in the styles. The export was correct, because the same files worked in dev mode and in a plain browser.

## Watch out

- In a release build, Tauri adds a nonce to the style rule of the policy. When a nonce is present, the browser ignores 'unsafe-inline'. React Native for web makes its style element at run time with no nonce, so the browser blocks it. Inline colours still show, so the page looks half styled.
- Dev mode does not add the nonce, so the fault shows only in a built app.
- After the fix, the built app reported 139 style rules and the correct font sizes.

In the code: `dangerousDisableAssetCspModification: ["style-src"]` in src-tauri/tauri.expo.conf.json. The base policy is in src-tauri/tauri.conf.json. To reproduce with no build, serve mobile/dist with the header `style-src 'self' 'unsafe-inline' 'nonce-x'`.
