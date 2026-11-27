---
title: "The download page has three layouts: desktop, tablet that only hides the menu picture, and phone where the mark scales with the screen width"
author: Indrajit-roy-sc
date: 2026-11-27
branch: feat/linux-support
cost: { minutes: 6, tokens: 22404 }
id: l-95bf5117
scope: repo
status: active
replaces: l-b868fd49
src: agent
touches:
  - apps/web/src/App.svelte
---

## Decided
- Desktop (1120px and wider): the menu picture is shown. The large mark has its laptop look (base: a 1512px screen). Wider screens scale it with the width.
- Tablet (800px to 1119px): only the menu picture is hidden. The mark keeps its desktop size and place. The owner said that moving or resizing it on a tablet does not make sense.
- Phone (799px and narrower): the mark moves to the top corner. Its size and place are in vw, from the look of a 390px phone, so it is not too small on large phones. The space above the heading scales too, so the heading always starts below the mark.

## Tried and ruled out
- On tablet, moving the mark up to the corner (the first rule) or making it smaller (480px).
- A fixed 220px mark on all phones: too small on larger phones.

## Watch out
- The phone breakpoint was 599px. The owner raised it to 799px, so 600px to 799px also gets the full phone layout (one tile column, less padding).
- Between 600px and 799px, the scaled mark is large (up to about 450px). A maximum size can be added if it looks too big.

In the code: apps/web/src/App.svelte. The `@media (max-width: 1119px)` block only hides `.menu`. In `@media (max-width: 799px)`, `.disc` is top -13.33vw, right -17.95vw, width 56.41vw, and h1 margin-top is calc(43.08vw - 88px).
