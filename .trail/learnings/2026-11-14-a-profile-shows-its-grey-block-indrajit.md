---
title: "A profile shows its grey block only under the pointer, and an open profile has no grey of its own"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 1, tokens: 19360 }
id: l-c1f5818e
scope: repo
status: active
src: agent
touches:
  - apps/web/src/vpn.css.ts
  - apps/expo/src/features/vpn/ProfileRow.tsx
---

## Decided
- The grey block of a profile (row and open details together) shows only with the pointer over the profile. On the web page it also shows while the keyboard is in the profile.
- An open profile on its own stays white. The user said that a grey open row looks the same as a hovered row, so the grey gave a false signal.
- Fields and buttons in the details use the normal grey fill, because they now sit on white.

## Tried and ruled out
- Grey for each open profile: dropped. With two profiles open, the page looked as if both were hovered.

## Watch out
- Do not use a white field or a white button in the details. It cannot be seen on the white surface. The "onInset" looks are removed for this cause.

In the code: `profile` in `apps/web/src/vpn.css.ts`, `isHovered` in `apps/expo/src/features/vpn/ProfileRow.tsx`.
