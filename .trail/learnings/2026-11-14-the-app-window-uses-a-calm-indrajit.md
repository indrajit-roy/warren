---
title: "The app window uses a calm, dense look: spacing and soft fills make the groups, borders are rare, and rarely changed settings stay quiet"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 3, tokens: 37218 }
id: l-dd79e7de
scope: repo
status: active
src: agent
touches:
  - src/index.css
  - src/App.tsx
  - src/ThemeToggle.tsx
  - src/VpnSection.tsx
  - src/VpnProfileCard.tsx
  - scripts/check_vpn_app.py
---

## Decided
- The window is compact and calm. One row for each VPN profile, with the status in colour and a connect switch.
- Groups come from space and a soft background fill. Lines and borders are kept out on purpose.
- A setting that the user changes rarely gets low visual weight. The domains of a profile show as one grey text line. The checkboxes, the add field and the reset show only after a click on "Edit".
- One colour has one meaning: green connected, amber connecting, red failed, grey off. Blue is only for the main action and for "Edit".

## Tried and ruled out
- Large cards with all domains always open: wastes screen space.
- A table with uppercase headings, a code font and a colour strip on the left of each row: too serious, and the strip repeats what the status colour already says.
- Pills, letter tiles, domain chips, a pulse, a bounce and a colour wash: the user called this childish and cluttered.

## Watch out
- Do not add a second signal for a state that already has a colour.
- New controls for rare actions go behind a quiet text button, not into the open view.

In the code: the tokens and the layout rules are in src/index.css. The row and the hidden editor are in src/VpnProfileCard.tsx. scripts/check_vpn_app.py must open a row and click "Edit" before it reads the domains.
