---
title: "The download page's large mark is designed on a 1512px laptop screen, and wider screens must show that same look"
author: Indrajit-roy-sc
date: 2026-11-27
branch: feat/linux-support
cost: { minutes: 7, tokens: 29708 }
id: l-4f7e1516
scope: repo
status: active
src: agent
touches:
  - apps/web/src/App.svelte
---

## Decided
The owner says the look on their 1512px-wide laptop (MacBook, 3024x1964 Retina) is right. On a wider monitor (2560x1440), the large mark must take the same part of the screen as on the laptop. Up to 1512px wide, the mark keeps its px values. Above that, it grows with the screen width. The owner has not yet confirmed this version on the monitor.

## Tried and ruled out
- Fixing the mark next to the text column, calibrated at a 1440px screen: this moved the mark on the 1512px laptop, and the owner said the look was not right.

## Watch out
- Screen height does not change anything in this CSS. When the owner says "taller monitor", the difference is the screen width (the mark is fixed to the right edge of the screen, and the text is in a centred 1104px column).
- Use the owner's real screen width (system_profiler SPDisplaysDataType, "UI Looks like") as the base, not a guessed common width.

In the code: apps/web/src/App.svelte `.disc`: top max(136px, 9vw), right min(-130px, -8.6vw), width max(600px, 39.68vw). The vw values are the px values / 15.12. The phone rules (max-width 599px) set their own values.
