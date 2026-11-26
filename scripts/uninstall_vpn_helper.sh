#!/bin/bash
# Removes the VPN root helper, its tunnels, its DNS rules and the saved profiles. Run with sudo.
set -u
# bootout sends SIGTERM, and the helper then stops its tunnels and removes its DNS rules.
launchctl bootout system/dev.warren.vpnd 2>/dev/null
sleep 3
rm -f /Library/LaunchDaemons/dev.warren.vpnd.plist /Library/PrivilegedHelperTools/dev.warren.vpnd /var/run/warren-vpn.sock
rm -rf "/Library/Application Support/Warren" /var/run/warren-vpn /var/log/warren-vpn
echo "removed"
