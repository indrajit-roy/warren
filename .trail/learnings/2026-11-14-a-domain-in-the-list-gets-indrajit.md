---
title: "A domain in the list gets a small check box, not a switch, and the user's own domains can be turned off too"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 8, tokens: 150491 }
id: l-ef5161ad
scope: repo
status: active
src: agent
touches:
  - scripts/check_vpn_app.py
  - apps/expo/src/common/motion.ts
  - apps/web/src/vpn.css.ts
  - packages/core/src/vpn-store.ts
  - apps/desktop/src-tauri/src/vpn.rs
---

## Decided
- In the domain editor, each domain has a small check box (16 px). A switch was too large for one short line in a dense list. Switches stay for the connection of a profile only.
- A domain that the user added can now be turned off and stay in the list. Before, the user could only remove it.
- Buttons respond to the pointer: a soft layer in the colour of the label on hover, a stronger layer and a small shrink (4 %) on press. Text buttons get a soft block and no underline.
- Each line in the details of a profile is 28 px high, and the gap between the sections is 12 px. Thus a label is level with the first line of its value.

## Tried and ruled out
- A second saved list for "user domains that are off": not necessary. The saved `disabled` list now holds any domain that is off, company or own. Old saved files stay valid.

## Watch out
- `scripts/check_vpn_app.py` reads `input[type=checkbox]` in each domain row. An own domain now gives `checked: true`, not `null`.
- The web check box is a real `<input type="checkbox">` with `appearance: none`. Keep it a real input, or the check script and the keyboard stop working.

In the code: `apps/expo/src/common/Checkbox.tsx`, `useGrip` in `apps/expo/src/common/motion.ts`, `checkbox` in `apps/web/src/vpn.css.ts`, `overridesAfter` in `packages/core/src/vpn-store.ts`, `domain_entries` in `apps/desktop/src-tauri/src/vpn.rs`.
