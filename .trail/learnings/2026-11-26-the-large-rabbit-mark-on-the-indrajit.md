---
title: "The large rabbit mark on the download page moves its ears every 9 seconds, so the page draws it and does not use the file"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 8, tokens: 64326 }
id: l-0c3a2b3a
scope: repo
status: active
src: agent
touches:
  - apps/web/src/App.svelte
  - apps/web/src/app.css
  - brand/mark.svg
  - scripts/make_icons.py
---

## Decided
Every 9 seconds the right ear swings out 14 degrees and settles, and the left ear follows a moment later with 10 degrees. A move takes about one second, with a soft start and stop. The first move is about 3 seconds after the page opens. The motion does not run when the system setting "reduce motion" is on.

The page draws the mark as shapes (a disc in the mark colour, and the rabbit in the page colour on top, clipped to the disc), because a picture file used as a stencil cannot move its parts.

## Tried and ruled out
- Small, fast flicks (5 to 8 degrees, under half a second): the owner said the motion must be smoother and larger, because it happens only now and then and must be seen when it does.
- One ear only, both ears leaning the same way, both ears opening: shown, not chosen.

## Watch out
- The rabbit is the page colour, not a hole. If something else is put behind the mark, the rabbit will not show it.
- The ear shapes are a copy of those in the brand mark file. Change both when the mark changes.

In the code: `.disc`, `.ear`, `ear-swing` and `ear-follow` in apps/web/src/App.svelte, brand/mark.svg, scripts/make_icons.py.
