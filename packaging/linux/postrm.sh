#!/bin/sh
# Runs as root after the .deb or .rpm removed its files: makes systemd forget the helper units.
# "apt purge" also deletes the saved VPN profiles (they have private keys) and the logs.
#
# The same file serves both package types. The first argument is "remove" or "purge" from dpkg,
# and 0 from rpm (rpm has no purge, so the profiles stay, as with apt remove).
set -e
case "$1" in
  remove | purge | 0)
    if [ -d /run/systemd/system ]; then systemctl daemon-reload || true; fi
    ;;
esac
if [ "$1" = purge ]; then
  rm -rf /var/lib/warren /var/log/warren-vpn
fi
exit 0
