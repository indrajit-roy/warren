---
title: Linux tunnels are tested on a Mac in containers that use our own kernel with tun
author: Indrajit-roy-sc
date: 2026-12-02
branch: feat/linux-support
id: l-07eb9592
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/vpn.rs
  - apps/desktop/src-tauri/tauri.conf.json
  - apps/desktop/src-tauri/tauri.linux.conf.json
  - apps/web/public/install.sh
  - apps/web/src/App.svelte
  - apps/web/src/release.ts
  - apps/web/worker/index.ts
---

## Decided
Real tunnels and DNS rules on Ubuntu, Debian and Fedora are checked on a Mac with Apple's `container` tool. The default container kernel has no tun device, so a script builds the same kernel version with the same settings plus tun, and only the test containers use it (`--kernel`). A second container runs two OpenVPN servers and a name server for test domains; the normal helper check then runs inside each test system.

## Tried and ruled out
- `--cap-add ALL` with a Kata kernel: refused by the permission check, and not needed. CAP_NET_ADMIN and a /dev/net/tun node are enough.
- Fedora 45 with systemd as the first process: systemd 262 stops under Rosetta ("Failed to pin executor binary"). Fedora 45 runs without systemd as PID 1; the install checks run, the tunnel check is skipped there.

## Watch out
- A VPN server that sends no routes gives the helper no route_vpn_gateway, and the profile stays "connecting" with no end (macOS and Linux, since the first version). Company servers send routes, so the test server sends one route for each tunnel.
- `scripts/check_vpn_app.py` deletes the saved domain list of the app. Back it up before a run on your own computer.

In the code: packaging/linux/test/build_tun_kernel.sh, packaging/linux/test/server/, scripts/check_install_linux.sh --tunnel, vpn-helper/src/main.rs run_hook.
