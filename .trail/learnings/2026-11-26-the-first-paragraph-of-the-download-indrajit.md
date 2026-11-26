---
title: "The first paragraph of the download page says the two reasons to install, in one short sentence with the key words in blue"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 8, tokens: 78474 }
id: l-e307cf06
scope: repo
status: active
src: agent
touches:
  - apps/web/src/App.svelte
  - apps/web/src/app.css
  - docs/memory-runs.json
---

## Decided
The first paragraph is one sentence at normal lead size (18 px): "Runs in under 30 MB. Routes only your domains, so it works next to Tailscale and your other private networks." The two facts are in one brighter blue and semibold. No box, no tint. The owner wants the reasons to install before the install command.

Pritunl is not in the first paragraph. The owner said it is only a supported feature. It stays in the step "Add your profile".

## Tried and ruled out
- Two small text blocks side by side, each with a bold head and two lines: "still too much text", and no colour to lead the eye.
- Two large blue figures, and three short rows with a blue key column: not chosen.
- The same sentence at 22 px with tinted boxes behind the key words: "too in the face". The owner asked for premium and elegant, which meant smaller text and the normal page spacing.

## Watch out
- The blue for the facts is used for nothing else on the page. Do not use it for links or buttons.
- "Under 30 MB" is the owner's number. The measured value is about 17 MB for the menu bar app alone on macOS, with the window closed. It was not measured with a tunnel up, and not on Linux.

In the code: `.lead` in apps/web/src/App.svelte, `--fact` in apps/web/src/app.css, docs/memory-runs.json.
