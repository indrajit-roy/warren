---
title: "The top of the download page is a promise heading, then two liquid glass tiles with one fact each"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 9, tokens: 78454 }
id: l-2d3d1c48
scope: repo
status: active
replaces: l-b02aa548
src: agent
touches:
  - apps/web/src/App.svelte
  - apps/web/src/app.css
---

## Decided
The heading is "The VPN client that stays out of your way." Below it are two equal tiles, side by side:
- "Under 30 MB in the background." / "You will forget it is running."
- "Only your domains in the tunnel." / "Tailscale and other VPNs still work."
The fact is one line (16 px): key words in one brighter blue, the rest grey. The result is one grey line (14 px). The tile is liquid glass on plain paper: clear in the middle, a bright rim that is strongest at the top left, and a soft light in the mark colour inside the lower edge. No outline, no drop shadow. On a phone the tiles go one below the other.

The owner wants the reasons to install before the install command, the fact and its place ("in the background") on one line, and the two tiles next to each other.

## Tried and ruled out
- Plain text in many forms (blocks, one sentence, stacked lines, side by side): too much text, or lost between the heading and the install tabs, or "too on my face".
- Tinted tiles with three text tones at 20 px: "too much fighting for attention".
- Tiles one below the other at full width: "It should still sit next to each other."
- Fills shown and not chosen: flat paper, pressed in, a colour wash, warm to cool, a white card with an outline, glass over a cloud of the mark colour, glass with a drop shadow.

## Watch out
- The sizes 16 px and 14 px are what lets each line stay one line in a half-width tile (6 px to spare). Longer words or larger text break a line in two. Measure after a text change.
- Two text tones in a tile. The bright blue is only for the key words of the two facts.
- The memory promise is only for the background. Keep the words "in the background". "Under 30 MB" is the owner's number: measured about 17 MB for the menu bar app alone on macOS.

In the code: `.proofs` in apps/web/src/App.svelte, `--fact` and `--sky` in apps/web/src/app.css.
