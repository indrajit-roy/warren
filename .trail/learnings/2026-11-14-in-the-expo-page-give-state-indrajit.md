---
title: "In the Expo page, give state to screen readers with aria props, because accessibilityState adds nothing on web"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 5, tokens: 53416 }
id: l-07bebe9d
scope: repo
status: active
src: agent
touches:
  - apps/expo/App.tsx
  - apps/expo/src/common/AsyncSwitch.tsx
  - apps/expo/src/common/Button.tsx
  - apps/expo/src/common/Chevron.tsx
  - apps/expo/src/common/Collapsible.tsx
  - apps/expo/src/common/ErrorNote.tsx
  - apps/expo/src/common/Switch.tsx
  - apps/expo/src/common/SwitchBody.tsx
  - apps/expo/src/common/motion.ts
  - apps/expo/src/common/styles.ts
---

## Decided
Switches and rows in the Expo page use `aria-checked`, `aria-busy` and `aria-expanded`. With `accessibilityState`, the web export had no `aria-checked` attribute at all, so a screen reader could not tell on from off. `accessibilityRole` and `accessibilityLabel` do still reach the web page.

## Tried and ruled out
`accessibilityState={{ checked, busy }}` on a `Pressable`: measured in the built web page on 2026-11-14, `getAttribute("aria-checked")` gave null. After the change to `aria-checked` it gave "true".

## Watch out
The type check and the lint do not find this. Read the attribute in the built page. Not tested on a phone.

In the code: apps/expo/src/common/SwitchBody.tsx, apps/expo/src/features/vpn/ProfileRow.tsx. Versions: react-native-web 0.21.4, React Native 0.88.1.
