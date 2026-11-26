---
title: "An animation that works on localhost can be gone on the live site, because the build turns a short-form animation without a name into none"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 7, tokens: 58458 }
id: l-71745c62
scope: repo
status: active
src: agent
touches:
  - apps/web/src/App.svelte
  - scripts/make_icons.py
---

## Decided
Write the timing of a shared animation as separate properties (duration, timing function, delay, count) when the name is set in a different rule.

## Tried and ruled out
The short form `animation: 9s cubic-bezier(...) -5s infinite` on a shared class, with `animation-name` on two more specific rules. It works with `vp dev`, which does not make the CSS smaller. `vp build` wrote the shared rule as `animation:none`, so the duration was lost and the ears did not move on the live site.

## Watch out
Check a motion change on the built files (`pnpm run build`, then serve `dist`), not only on the dev server. The reduced-motion rule `animation: none` still stops the motion, because it sets the duration back to 0.

In the code: `.ear` in `apps/web/src/App.svelte`.
