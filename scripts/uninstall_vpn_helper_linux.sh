#!/bin/bash
# Removes the VPN root helper on Linux, its tunnels, its DNS rules and the saved profiles.
# Run with sudo. OpenVPN stays, because it is a system package.
set -u
# Stopping the service sends SIGTERM, and the helper then stops its tunnels. The DNS rules go away
# with the tunnel interfaces.
systemctl disable --now tinytunl-vpnd.socket 2>/dev/null
systemctl stop tinytunl-vpnd.service 2>/dev/null
rm -f /etc/systemd/system/tinytunl-vpnd.socket /etc/systemd/system/tinytunl-vpnd.service
rm -f /usr/local/libexec/tinytunl-vpnd /run/tinytunl-vpn.sock
rm -rf /var/lib/tinytunl /run/tinytunl-vpn /var/log/tinytunl-vpn
systemctl daemon-reload
echo "removed"
