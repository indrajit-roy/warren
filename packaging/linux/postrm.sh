#!/bin/sh
# Runs as root after the .deb or .rpm removed its files ($1: "remove" or "purge" (dpkg), 0 (rpm)): makes systemd forget
# the helper units. Purge also deletes the saved VPN profiles (they have private keys) and the logs; rpm has no purge.
set -e
case "$1" in remove | purge | 0) if [ -d /run/systemd/system ]; then systemctl daemon-reload || true; fi ;; esac
if [ "$1" = purge ]; then rm -rf /var/lib/warren /var/log/warren-vpn; fi
exit 0
