---
title: "The app window has the look of the download page: warm paper, one glass sheet for the profile list, and the large pale mark behind it"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 14, tokens: 256452 }
id: l-1642f68d
scope: repo
status: active
src: agent
touches:
  - apps/web/src/App.svelte
  - packages/core/src/tokens.ts
  - apps/expo/src/common/theme.ts
  - apps/expo/src/common/styles.ts
  - apps/expo/src/common/Mark.tsx
  - apps/expo/App.tsx
  - apps/expo/src/features/vpn/VpnSection.tsx
---

## Decided
- The user chose this from four rendered directions on 2026-11-26 ("B · Glass sheet"). The window uses the brand: paper background, Night for names and the logo, the Figtree font, and a dark theme on a deep blue-black.
- All profiles are on one sheet of liquid glass. A row has two lines: the name, then the status in its colour with the DNS servers or the failure reason after it in grey. There is no status dot and no DNS column.
- "Add profile" is the last row of the sheet, in the link colour. A press opens the add block inside the sheet, and the plus turns to a cross.
- The large pale mark is fixed at the lower right of the window and does not scroll.
- Earlier decisions stay: one colour for one status, the flat switch, and the domain editor hidden behind "Edit".

## Tried and ruled out
- "A · Paper list": the old one-line rows on paper, with a solid "Add profile" button. Quiet, but no glass and no mark.
- "C · Mark shows the state": a left column with the mark and "1 tunnel open". It repeats what the rows say.
- "D · Small panel": a 380 px wide window.
- The palest grey (`ink3`) for labels and notes: its contrast on paper is 3.3 to 1. Text now uses `ink` or `ink2`. `ink3` is only for marks.
- One green for the status text and the switch track: a green dark enough for text makes a dull track. So `upTrack` and `warnTrack` are brighter than `up` and `warn`.

## Watch out
- In the dark theme a field fill near the page colour cannot be seen on the glass. `fill` is lighter than the glass there on purpose.
- The mark is drawn with plain views (`Mark.tsx`), so it takes theme colours. Do not swap it for an image file.
- The font file is in `apps/expo/public/fonts/`, and `styles.ts` adds the `@font-face` rule with the weight range. The font helper of Expo gives no weight range, so bold would be false.
- To look at the real window without starting the app: export the Expo page to a temporary folder, serve it, and give the page a stand-in `__TAURI_INTERNALS__` that answers `get_theme` and `get_vpn`.

In the code: `packages/core/src/tokens.ts` (colours, `lightGlass`, `darkGlass`), `apps/expo/App.tsx`, `apps/expo/src/common/Mark.tsx`, `apps/expo/src/features/vpn/VpnSection.tsx`, `AddRow.tsx`, `ProfileRow.tsx`.
