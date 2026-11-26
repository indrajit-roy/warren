---
title: "The Expo page names its font and draws the theme icon, because Linux fonts broke the layout"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 1, tokens: 1240 }
id: l-e508e9be
scope: repo
status: active
src: agent
touches:
  - apps/expo/src/common/styles.ts
  - apps/expo/src/common/Button.tsx
  - apps/expo/App.tsx
---

## Decided
- Each Expo text style spreads `uiFont`, a font list that starts with `system-ui`. In macOS WebKit that is San Francisco (no change on the Mac). In WebKitGTK it is the GNOME font, for example "Ubuntu Sans". Native iOS and Android builds keep their own font.
- The theme button shows a drawn icon (a ring with the left half filled), not the "◐" character. The button's label is now a spoken name ("Switch to light mode").

## Tried and ruled out
- React Native Web's default font list (-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, ...): on Linux the first match is Helvetica, which fontconfig maps to Nimbus Sans. Its heights put labels too high in fixed-height buttons.
- The "◐" character: Linux takes it from DejaVu Sans Mono or a Noto CJK font. The glyph is wider than its advance, and WebKit clips button content, so half of it was cut off. The text button's negative side margin makes the button exactly as wide as the text.

## Watch out
- A new text style in the Expo page must spread `uiFont`, or that text falls back to Nimbus Sans on Linux.
- The Vite page did not have this problem: it ships the Geist font, and its theme button is a fixed 24 x 24 box.
- To compare the two systems, render the same Expo build with a stubbed `__TAURI_INTERNALS__` in WebKitGTK (Python GI, off-screen window) and in macOS WebKit (WKWebView). An off-screen macOS window slows animation timers, so the add block may not finish opening.

In the code: apps/expo/src/common/styles.ts (uiFont), apps/expo/src/common/ThemeIcon.tsx, apps/expo/src/common/Button.tsx (icon prop), apps/expo/App.tsx.
