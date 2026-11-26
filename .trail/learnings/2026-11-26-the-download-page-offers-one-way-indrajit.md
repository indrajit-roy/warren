---
title: "The download page offers one way to install, the command, and Copy is the one solid button"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 8, tokens: 54385 }
id: l-00e1ab82
scope: repo
status: active
src: agent
touches:
  - apps/web/index.html
  - apps/web/public/fonts/OFL.txt
  - apps/web/public/fonts/figtree.woff2
  - apps/web/public/logo.svg
  - apps/web/public/mark.svg
  - apps/web/public/tray.svg
  - apps/web/src/App.svelte
  - apps/web/src/CopyCommand.svelte
  - apps/web/src/app.css
  - brand/README.md
---

## Decided
The page shows only the install command. The link to the zip or deb file, and the two answers "install by hand", are removed. The owner: "Two options are confusing." The Copy button is the only solid button on the page (dark brand blue), because the page exists to get that command copied.

## Tried and ruled out
- A download link below the command, with version and size: a second way to install next to the first.
- Copy as plain text: it was the quietest control on the page, though it is the main action.

## Watch out
- The packages are still on the site (the install script downloads them). Only the page does not link to them.
- The page still reads the release file, but only for the open-source notices in the footer. When it does not load, the page works and shows no notice.
- The page no longer shows the version number anywhere.

In the code: apps/web/src/App.svelte, apps/web/src/CopyCommand.svelte, apps/web/src/release.ts, apps/web/worker/index.ts (`/releases/`, `/download/`).
