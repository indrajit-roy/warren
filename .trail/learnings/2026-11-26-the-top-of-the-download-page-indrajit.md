---
title: "The top of the download page is a promise heading, then the two reasons to install as short lines with the key words in blue"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 11, tokens: 60787 }
id: l-a78429f4
scope: repo
status: active
replaces: l-e307cf06
src: agent
touches:
  - apps/web/src/App.svelte
  - apps/web/src/app.css
  - docs/memory-runs.json
---

## Decided
The heading is "The VPN client that stays out of your way." Below it are two facts, each with one short result line:
- "Under 30 MB in the background." / "You will forget it is running."
- "Only your domains in the tunnel." / "Tailscale and other VPNs keep working."
The fact lines are 20 px semibold in the dark heading blue, with the key words in one brighter blue. The result lines are normal grey text. The owner wants the reasons to install before the install command, short, and with colour that leads the eye.

The owner removed "company" and "menu bar" from the heading: the VPN does not have to be a company VPN, and the menu bar is not a selling point. Pritunl is not at the top. Step 2 says "Import an OpenVPN profile", with a small note that a Pritunl profile link works too.

## Tried and ruled out
- Two small text blocks side by side with two or three lines each: "still too much text".
- One sentence at 22 px with tinted boxes behind the key words: "too in the face".
- The same sentence at 18 px in grey with blue key words, as one or two lines: "not getting enough attention", it mixed with the heading above and the install tabs below.
- The facts as the heading, and a promise heading with one large sentence: shown, not chosen.

## Watch out
- The bright blue is only for the key facts. Do not use it for links or buttons.
- The memory promise is only for the background, with the window closed. With the window open the app uses much more. Keep the words "in the background".
- "Under 30 MB" is the owner's number. The measured value is about 17 MB for the menu bar app alone on macOS. It was not measured with a tunnel up, and not on Linux.

In the code: `.proofs` in apps/web/src/App.svelte, `--fact` in apps/web/src/app.css, docs/memory-runs.json.
