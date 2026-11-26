---
title: "Teammates install Warren with one curl line from warren.naru.fyi, and the Expo page is the only window page"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 1, tokens: 1179 }
id: l-aea18087
scope: repo
status: active
src: agent
touches:
  - README.md
  - package.json
  - scripts/install.sh
  - scripts/package.sh
---

## Decided
- The app is not signed by Apple. Files that browsers and Slack download get the quarantine mark, and macOS blocks an unsigned app with it. `curl` does not add the mark, so `curl -fsSL https://warren.naru.fyi | sh` installs with no xattr step and no Safari unzip problem. The same line installs the .deb on Linux and is also the update path.
- Packages live in Cloudflare R2 (bucket warren-releases), served by a Worker. A published version never changes (cached for a year); publish refuses the same version with other bytes, so raise the version.
- The React/Vite window page was removed. apps/web is now the Svelte download site. The Expo page is the only window page, and the end-to-end checks drive it through testIDs (data-testid).
- The macOS app ships our OpenVPN build with LZO (both GPLv2), so the site hosts their source tarballs and the build script, and the app includes the license texts.
- Release builds remap the home folder in Rust source paths, so the binaries do not show who built them.

## Tried and ruled out
- Keeping packages as Worker static assets: works with no R2, but old versions disappear at each deploy. R2 was turned on instead.

## Watch out
- Do not deploy the site with a bare `wrangler deploy` from apps/web by hand without the bucket; use `vp run app:publish`.
- Updating Warren replaces the helper binary, so the first connect after an update asks for the password and restarts the helper.

In the code: apps/web/public/install.sh, apps/web/worker/index.ts, apps/web/wrangler.jsonc, scripts/publish.sh, scripts/package.sh, scripts/build.sh, scripts/openvpn_notices.sh, apps/desktop/src-tauri/tauri.conf.json
