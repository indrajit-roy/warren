---
title: "The app is now Warren everywhere, and the old name TinyTunl stays only where a TinyTunl user is moved over"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
cost: { minutes: 7, tokens: 74871 }
id: l-a61671f5
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/src/tray.rs
  - scripts/install_vpn_helper.sh
  - scripts/install_vpn_helper_linux.sh
  - scripts/package.sh
  - vpn-helper/Cargo.toml
---

## Decided
The whole app got the name Warren: the visible name, the package names, the programs, the bundle and helper identifiers, the support folders, the socket and the automation variable. This follows the earlier full rename from Control Plane to TinyTunl.

This time teammates already have the app, so a person who had TinyTunl must not lose anything. Three places move them over:
- The app, at start, moves its own folder of saved files (theme, domain changes) from the old identifier to the new one. It never writes over a new folder.
- The helper install script, which runs as root at the first VPN use, stops and removes the TinyTunl helper and moves its saved profiles to the Warren folder.
- The install line for teammates stops and removes the old app.

## Tried and ruled out
- A rename of the visible name only: the user asked for the whole app, and two names in one code base confuse the next person.
- No move of saved files, as in the first rename: then each teammate must add all VPN profiles again, and a root helper with the old name stays on their Mac with nobody to remove it.

## Watch out
- The name TinyTunl is still in the code on purpose, in the three places above. Each one has a comment that starts with "shortcut:". Remove them when no teammate has TinyTunl installed.
- One line in the VPN plan document keeps the old name, because it names a real backup folder on the owner's Mac that did not move.
- Do not start a Warren build on a Mac where TinyTunl runs with live tunnels. At start, Warren moves the saved files away from the running app. The first VPN use then stops the old helper and its tunnels.
- The desktop app does not compile until the helper is built with its new name, because the app bundle lists the helper program as a resource.
- The move was tested with a unit test and by reading the built app. It was not run on a real install, and the Linux package was not built.

In the code:
- Rename: `TinyTunl` -> `Warren`, `TINYTUNL` -> `WARREN`, `tinytunl` -> `warren` in all tracked text files. Lock files were updated by `pnpm install` and `cargo`.
- Move of the user's files: `move_old_config` in `apps/desktop/src-tauri/src/tray.rs`, with its test.
- Helper take-over: the block after the variables in `scripts/install_vpn_helper.sh` and `scripts/install_vpn_helper_linux.sh`.
- Install lines: `scripts/package.sh`.
- Build order: `cargo build --release --manifest-path vpn-helper/Cargo.toml`, then the desktop app (`vp run app:build:expo` does both).
