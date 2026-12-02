---
title: "Linux packages install their own helper and work with OpenVPN 2.6, and company names need systemd-resolved in use"
author: Indrajit-roy-sc
date: 2026-12-02
branch: feat/linux-support
id: l-16ce5e7a
scope: repo
status: active
replaces: l-a73b159f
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
- One .deb (Ubuntu 24.04+, Debian 13) and one .rpm (Fedora 43+, Silverblue, Bazzite), both built in an Ubuntu 24.04 container. A program built on Ubuntu 26.04 needs glibc 2.43 and does not start on older systems. The helper is a static musl program.
- The package installs the helper and its systemd socket, not the app with pkexec. Only the socket is enabled, never the service: systemd starts the helper on demand and it exits when idle, so nothing runs while the VPN is off. Package files get the right SELinux labels on Fedora, removal is clean, and no polkit agent is needed. The macOS app still installs its own helper.
- OpenVPN 2.6 is enough. The only 2.7 feature used is `--dns-updown disable`, which turns off 2.7's own DNS script. 2.6 has no such script and stops on the unknown setting, so the helper sends it only to 2.7 and newer (and when the version is unknown).
- `--disable-dco` stays: with DCO a killed OpenVPN leaves its tun interface and routes behind, and company profiles use AES-128-CBC, which DCO does not support.
- systemd-resolved must answer the names: `/etc/resolv.conf` must name 127.0.0.53. The install command and the helper refuse otherwise, with the commands to turn it on. They never turn it on themselves, because that changes DNS for the whole machine (Debian does not use it by default). When resolved refuses a tunnel's DNS rule, the helper stops the tunnel and shows why, so "Connected" always means company names work.
- "User at the screen" is the user of the active seat0 session (logind); root owns /dev/console on Linux.

## Tried and ruled out
- Our own OpenVPN build on Linux, as on macOS: Warren has no auto-update, so OpenSSL fixes would reach teammates only when they reinstall; the distro OpenVPN gets them from apt/dnf. Reconsider only if SELinux on Fedora blocks the system OpenVPN.
- An always-running service, nftables, D-Bus, a user group, Flatpak, AppImage, AUR, nfpm/GoReleaser: none fit (resources, no kill switch, the Tauri bundler makes deb and rpm).
- An rpm Recommends of the GNOME AppIndicator extension as a plain name: on KDE it would pull in GNOME Shell. It is a rich dependency `(gnome-shell-extension-appindicator if gnome-shell)`.

## Watch out
- Apple's container kernel has no tun device, so the install checks stop before a tunnel comes up. Tunnels are checked with scripts/check_vpn_helper.py on a real computer. SELinux on Fedora and rpm-ostree updates were not checked on a real system.
- Under Rosetta, systemd's own services die on their system call filters, and systemd-binfmt removes the Rosetta entry. The test image turns both off; Warren's units have neither.
- The answer to a helper request can be an older state broadcast still in the socket. A check must wait until the state shows the change.

In the code: packaging/linux/ (units, postinst.sh, prerm.sh, postrm.sh, Containerfile), apps/desktop/src-tauri/tauri.linux.conf.json, vpn-helper/src/system/linux.rs (openvpn_system_args, check_dns_ready, set_dns_rule), apps/web/public/install.sh (install_linux, check_dns), scripts/package_linux.sh, scripts/check_install_linux.sh.
