#!/bin/sh
# Runs as root after the .deb or .rpm put its files in place: turns on the socket of the VPN
# helper. systemd then starts the helper when the app opens the socket, and the helper ends when
# the VPN is off, so nothing runs while the VPN is not used.
#
# The same file serves both package types. The first argument is "configure" from dpkg, and
# 1 (install) or 2 (upgrade) from rpm.
set -e
case "$1" in
  configure | 1 | 2) ;;
  *) exit 0 ;;
esac

# Warren 0.1 installed the helper from the app, outside of the package. Remove that copy, so
# systemd uses the units of this package. TinyTunl is the old name of the app: its helper goes
# too, and its saved profiles move to Warren.
# shortcut: remove this block when no teammate has Warren 0.1 or TinyTunl.
if [ -d /run/systemd/system ]; then
  systemctl disable --now tinytunl-vpnd.socket >/dev/null 2>&1 || true
  systemctl stop tinytunl-vpnd.service >/dev/null 2>&1 || true
fi
if [ -d /var/lib/tinytunl ] && [ ! -e /var/lib/warren ]; then mv /var/lib/tinytunl /var/lib/warren; fi
rm -f /etc/systemd/system/tinytunl-vpnd.socket /etc/systemd/system/tinytunl-vpnd.service \
  /usr/local/libexec/tinytunl-vpnd
rm -rf /run/tinytunl-vpn /var/log/tinytunl-vpn
rm -f /etc/systemd/system/warren-vpnd.socket /etc/systemd/system/warren-vpnd.service \
  /usr/local/libexec/warren-vpnd

# enable only makes links, so it also works when systemd does not run (a container, or an
# image build).
systemctl enable warren-vpnd.socket >/dev/null 2>&1 || true
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload
  # Stop the helper of the old version. Its tunnels end, and the next request starts the new one.
  systemctl stop warren-vpnd.service >/dev/null 2>&1 || true
  systemctl restart warren-vpnd.socket
fi
exit 0
