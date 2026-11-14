#!/bin/bash
# Installs the VPN root helper and registers it with launchd. It must run as root.
# The app runs it from its bundle at the first use of the VPN. To run it by hand, build the helper
# first: cargo build --release --manifest-path vpn-helper/Cargo.toml
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
if [ -f "$HERE/control-plane-vpnd" ]; then
  # Inside the app bundle, the helper and OpenVPN are next to this script.
  HELPER_SOURCE="$HERE/control-plane-vpnd"
  OPENVPN_SOURCE="$HERE/openvpn"
else
  # In the project folder. Build OpenVPN first: scripts/build_openvpn.sh
  HELPER_SOURCE="$HERE/../vpn-helper/target/release/control-plane-vpnd"
  OPENVPN_SOURCE="${OPENVPN_SOURCE:-$HERE/../vendor/openvpn/openvpn}"
fi
[ -f "$OPENVPN_SOURCE" ] || { echo "no OpenVPN program at $OPENVPN_SOURCE; run scripts/build_openvpn.sh"; exit 1; }
SUPPORT="/Library/Application Support/ControlPlane"
HELPER="/Library/PrivilegedHelperTools/dev.controlplane.vpnd"
PLIST="/Library/LaunchDaemons/dev.controlplane.vpnd.plist"

launchctl bootout system/dev.controlplane.vpnd 2>/dev/null || true
# The old helper needs a moment to stop its tunnels. A bootstrap before that fails.
for _ in $(seq 1 100); do launchctl print system/dev.controlplane.vpnd >/dev/null 2>&1 || break; sleep 0.1; done
install -d -o root -g wheel -m 755 "$SUPPORT" "$SUPPORT/bin" /var/log/control-plane-vpn
install -o root -g wheel -m 755 "$OPENVPN_SOURCE" "$SUPPORT/bin/openvpn"
install -o root -g wheel -m 755 "$HELPER_SOURCE" "$HELPER"
cat > "$PLIST" <<PLIST_END
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>dev.controlplane.vpnd</string>
  <key>ProgramArguments</key><array><string>$HELPER</string></array>
  <key>Sockets</key>
  <dict>
    <key>Listener</key>
    <dict>
      <key>SockPathName</key><string>/var/run/control-plane-vpn.sock</string>
      <key>SockPathMode</key><integer>438</integer>
    </dict>
  </dict>
  <key>StandardErrorPath</key><string>/var/log/control-plane-vpn/helper.log</string>
</dict>
</plist>
PLIST_END
chown root:wheel "$PLIST"; chmod 644 "$PLIST"
# A socket file that an earlier run left would end the wait below too early.
rm -f /var/run/control-plane-vpn.sock
launchctl bootstrap system "$PLIST"
# launchd makes the socket a moment after bootstrap returns.
for _ in $(seq 1 50); do [ -S /var/run/control-plane-vpn.sock ] && break; sleep 0.1; done
[ -S /var/run/control-plane-vpn.sock ] || { echo "launchd did not make the helper socket"; exit 1; }
echo "installed: $HELPER, OpenVPN from $OPENVPN_SOURCE"
