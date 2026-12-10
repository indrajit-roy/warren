#!/bin/sh
# Runs as root before the .deb or .rpm removes its files ($1: "remove" (dpkg) or 0 (rpm)): stops the VPN helper (and so
# its tunnels and DNS rules) and its socket. On an upgrade the helper keeps going, and the new postinst.sh restarts it.
set -e
[ "$1" = remove ] || [ "$1" = 0 ] || exit 0
[ -d /run/systemd/system ] || { systemctl disable warren-vpnd.socket >/dev/null 2>&1 || true; exit 0; }
systemctl disable --now warren-vpnd.socket >/dev/null 2>&1 || true
systemctl stop warren-vpnd.service >/dev/null 2>&1 || true
