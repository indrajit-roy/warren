---
title: "On Linux the VPN helper turns off OpenVPN's kernel driver and checks the screen user through logind"
author: Indrajit-roy-sc
date: 2026-11-26
branch: feat/linux-support
id: l-a73b159f
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/src/tray.rs
  - apps/desktop/src-tauri/src/vpn.rs
  - apps/desktop/src-tauri/src/window.rs
  - apps/desktop/src-tauri/tauri.conf.json
  - docs/vpn-plan.md
  - scripts/bench_memory.py
  - scripts/check_app.py
---

## Decided
- The helper starts OpenVPN with `--disable-dco` on Linux. With DCO (the kernel `ovpn` driver), a killed OpenVPN process leaves its interface and routes behind. A plain `tun` interface goes away with the process, as on macOS. Company profiles use AES-128-CBC, and DCO needs AEAD ciphers, so DCO gives no gain here.
- Linux uses the OpenVPN of the system package (2.7 or newer, for `--dns-updown`), not our own build. The .deb depends on it.
- "User at the screen" on Linux is the user of the active session on seat0 (loginctl). Root owns /dev/console on Linux, so the macOS check does not work there.
- Split DNS on Linux is systemd-resolved: `~domain` rules and `default-route false` on the tunnel interface. The hook sends the interface name (`dev`), because resolved keys settings by interface.

## Tried and ruled out
- Leaving DCO on: the "OpenVPN killed" step of check_vpn_helper.py left a `tun1` of type `ovpn` with linkdown routes.

## Watch out
- The answer to a helper request can be an older state broadcast that is still in the socket. A check must wait until the state shows the change (`wait_for_domains`), or it races the helper.
- Over SSH there is no route to company servers, so Linux checks used two OpenVPN test servers in Docker with dnsmasq. They can answer for the mock company domains, so check_vpn_app.py works without company keys.

In the code: vpn-helper/src/system/linux.rs (OPENVPN_SYSTEM_ARGS, console_user, set_dns_rule), vpn-helper/src/system/macos.rs, scripts/install_vpn_helper_linux.sh, scripts/check_vpn_helper.py.
