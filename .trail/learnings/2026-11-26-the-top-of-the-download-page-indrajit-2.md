---
title: "The top of the download page is a promise heading, then two clear glass tiles with one fact each"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 5, tokens: 40071 }
id: l-b02aa548
scope: repo
status: active
replaces: l-a78429f4
src: agent
touches:
  - apps/web/src/App.svelte
  - apps/web/src/CopyCommand.svelte
  - apps/web/src/release.ts
  - apps/web/src/app.css
  - docs/memory-runs.json
---

## Decided
The heading is "The VPN client that stays out of your way." Below it are two equal glass tiles, side by side:
- "Under 30 MB" / "in the background. You will forget it is running."
- "Only your domains" / "in the tunnel. Tailscale and other VPNs keep working."
A tile has two tones only: the fact in one brighter blue (18 px semibold), then one grey sentence (15 px). The glass is a little brighter than the paper, with a bright top edge, a hairline around it, and a hint of the large mark's colour in one corner. No drop shadow. On a phone the tiles go one below the other.

The owner wants the reasons to install before the install command. "Company" and "menu bar" are out of the heading. Pritunl is only in step 2.

## Tried and ruled out
- Text blocks with two or three lines each: "too much text".
- One sentence with tinted boxes at 22 px: "too in the face". The same at 18 px in grey: "not enough attention".
- The facts as plain lines, stacked: left the right half of the column empty.
- Side by side with no surface, and with larger blue words: "too on my face", one mass of text with the heading.
- Tiles tinted with the mark colour, with a heavy dark middle line (three text tones): "too much happening and too much fighting for attention".

## Watch out
- The bright blue is only for the two facts. Do not use it for links or buttons.
- Keep two text tones in a tile. A third tone was the fault.
- The memory promise is only for the background, with the window closed. Keep the words "in the background".
- "Under 30 MB" is the owner's number. Measured: about 17 MB for the menu bar app alone on macOS, not with a tunnel up, not on Linux.

In the code: `.proofs` in apps/web/src/App.svelte, `--fact` and `--sky` in apps/web/src/app.css, docs/memory-runs.json.
