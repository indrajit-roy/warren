#!/bin/bash
# Removes the VPN root helper on Linux, its tunnels, its DNS rules and the saved profiles (OpenVPN, a system
# package, stays). Run with sudo. Stopping the service sends SIGTERM, and the helper then stops its tunnels.
set -u
systemctl disable --now warren-vpnd.socket 2>/dev/null
systemctl stop warren-vpnd.service 2>/dev/null
rm -f /etc/systemd/system/warren-vpnd.socket /etc/systemd/system/warren-vpnd.service /usr/local/libexec/warren-vpnd /run/warren-vpn.sock
rm -rf /var/lib/warren /run/warren-vpn /var/log/warren-vpn
systemctl daemon-reload
echo "removed"
