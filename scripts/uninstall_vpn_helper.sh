#!/bin/bash
# Removes the VPN root helper, its tunnels, its DNS rules and the saved profiles. Run with sudo.
set -u
# bootout sends SIGTERM, and the helper then stops its tunnels and removes its DNS rules.
launchctl bootout system/dev.tinytunl.vpnd 2>/dev/null
sleep 3
rm -f /Library/LaunchDaemons/dev.tinytunl.vpnd.plist /Library/PrivilegedHelperTools/dev.tinytunl.vpnd /var/run/tinytunl-vpn.sock
rm -rf "/Library/Application Support/TinyTunl" /var/run/tinytunl-vpn /var/log/tinytunl-vpn
echo "removed"
