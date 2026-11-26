#!/bin/bash
# Removes the VPN root helper on Linux, its tunnels, its DNS rules and the saved profiles.
# Run with sudo. OpenVPN stays, because it is a system package.
set -u
# Stopping the service sends SIGTERM, and the helper then stops its tunnels. The DNS rules go away
# with the tunnel interfaces.
systemctl disable --now warren-vpnd.socket 2>/dev/null
systemctl stop warren-vpnd.service 2>/dev/null
rm -f /etc/systemd/system/warren-vpnd.socket /etc/systemd/system/warren-vpnd.service
rm -f /usr/local/libexec/warren-vpnd /run/warren-vpn.sock
rm -rf /var/lib/warren /run/warren-vpn /var/log/warren-vpn
systemctl daemon-reload
echo "removed"
