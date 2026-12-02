#!/bin/sh
# Runs as root before the .deb or .rpm removes its files: on removal, stops the VPN helper and its
# socket. Stopping the helper also stops its tunnels, and their DNS rules go with them.
#
# The same file serves both package types. The first argument is "remove" from dpkg, and 0 from
# rpm. An upgrade gives "upgrade" (dpkg) or 1 (rpm): then the helper keeps going, and postinst.sh
# of the new version restarts it.
set -e
case "$1" in
  remove | 0) ;;
  *) exit 0 ;;
esac
if [ -d /run/systemd/system ]; then
  systemctl disable --now warren-vpnd.socket >/dev/null 2>&1 || true
  systemctl stop warren-vpnd.service >/dev/null 2>&1 || true
else
  systemctl disable warren-vpnd.socket >/dev/null 2>&1 || true
fi
exit 0
