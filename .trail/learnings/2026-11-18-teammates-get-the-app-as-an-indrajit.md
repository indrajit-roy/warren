---
title: Teammates get the app as an unsigned zip and one Terminal line until a Developer ID certificate exists
author: Indrajit-roy-sc
date: 2026-11-18
branch: main
id: l-982c4177
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/tauri.conf.json
  - package.json
---

## Decided
- The app is shared in Slack as a zip with a one-line Terminal install, because the team has no Developer ID Application certificate yet. Only the Apple Account Holder can create one, and an admin cannot.
- The bundle gets an ad-hoc signature ("-"), because without it the bundle fails `codesign --verify` after it is copied. Replace "-" with the Developer ID identity when it exists, and then add notarization.

## Tried and ruled out
- `ditto -xk <zip> /Applications` fails with "Operation not permitted", because ditto tries to change the /Applications folder. Unpack to a temporary folder and move the app from there.
- Finder's Compress: it can break the signature. Use `ditto -c -k --keepParent`.

## Watch out
- The OpenVPN source hash in the OpenVPN build script was never checked against the signed release. Check it before a wide share.

In the code: scripts/package.sh (run with `vp run app:package`), bundle.macOS.signingIdentity in apps/desktop/src-tauri/tauri.conf.json.
