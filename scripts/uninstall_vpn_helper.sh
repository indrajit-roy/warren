#!/bin/bash
# Removes the VPN root helper, its tunnels, its DNS rules and the saved profiles. Run with sudo.
set -u
# bootout sends SIGTERM, and the helper then stops its tunnels and removes its DNS rules.
launchctl bootout system/dev.controlplane.vpnd 2>/dev/null
sleep 3
rm -f /Library/LaunchDaemons/dev.controlplane.vpnd.plist /Library/PrivilegedHelperTools/dev.controlplane.vpnd /var/run/control-plane-vpn.sock
rm -rf "/Library/Application Support/ControlPlane" /var/run/control-plane-vpn /var/log/control-plane-vpn
echo "removed"
