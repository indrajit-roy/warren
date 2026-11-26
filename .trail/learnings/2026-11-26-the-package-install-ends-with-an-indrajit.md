---
title: "The package install ends with an error in this repo even when it worked, so scripts must not stop on it"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 1, tokens: 15278 }
id: l-8148b6e6
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/package.json
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/main.rs
  - apps/desktop/src-tauri/src/tray.rs
  - apps/desktop/src-tauri/src/vpn.rs
  - apps/desktop/src-tauri/src/window.rs
  - apps/desktop/src-tauri/tauri.conf.json
---

## Decided
The one-command install script goes on when the package install ends with an error. It runs the package install only when no packages are there yet, and lets the build step show a real failure.

## Tried and ruled out
- The package install as a normal step of the script: the script uses "stop on the first error", so it stopped on every run, also when all packages were installed.

## Watch out
- The error comes from one package (esbuild) that has a build script nobody approved. The packages are installed all the same, and the type check and the app build work.
- The fix at the cause is to approve or refuse that build script for the repo. That is the owner's decision, so it was not done.
- The install script was not run from start to end on the Mac where it was written, because that Mac had open VPN tunnels. Its Linux part was not run on Linux.

In the code:
- `pnpm install` and `vp install` both exit with code 1 and print "Ignored build scripts: esbuild".
- `scripts/install.sh` has `[ -d node_modules ] || pnpm install || true`.
- The cause can be fixed with `pnpm approve-builds`.
