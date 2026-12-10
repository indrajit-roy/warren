#!/bin/bash
# Installs the VPN root helper and registers it with launchd (as root). The app runs it from its bundle at the first
# VPN use. By hand, build the helper and OpenVPN first:
#   cargo build --release --manifest-path vpn-helper/Cargo.toml && bash scripts/build_openvpn.sh
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
if [ -f "$HERE/warren-vpnd" ]; then # Inside the app bundle, the helper and OpenVPN are next to this script.
  HELPER_SOURCE="$HERE/warren-vpnd" OPENVPN_SOURCE="$HERE/openvpn"
else
  HELPER_SOURCE="$HERE/../vpn-helper/target/release/warren-vpnd" OPENVPN_SOURCE="${OPENVPN_SOURCE:-$HERE/../vendor/openvpn/openvpn}"
fi
[ -f "$OPENVPN_SOURCE" ] || { echo "no OpenVPN program at $OPENVPN_SOURCE; run scripts/build_openvpn.sh"; exit 1; }
SUPPORT="/Library/Application Support/Warren" HELPER=/Library/PrivilegedHelperTools/dev.warren.vpnd
PLIST=/Library/LaunchDaemons/dev.warren.vpnd.plist SOCKET=/var/run/warren-vpn.sock
# Stops a launchd job and waits until it is gone: the old helper needs a moment to stop its tunnels.
bootout() {
  launchctl bootout "system/$1" 2>/dev/null || true
  for _ in $(seq 1 100); do launchctl print "system/$1" >/dev/null 2>&1 || break; sleep 0.1; done
}
# TinyTunl is the old name of the app: remove its helper and keep its saved profiles.
# shortcut: only for Macs that had TinyTunl, remove this block when no teammate has it installed.
bootout dev.tinytunl.vpnd
if [ -d "/Library/Application Support/TinyTunl" ] && [ ! -e "$SUPPORT" ]; then mv "/Library/Application Support/TinyTunl" "$SUPPORT"; fi
rm -f /Library/LaunchDaemons/dev.tinytunl.vpnd.plist /Library/PrivilegedHelperTools/dev.tinytunl.vpnd /var/run/tinytunl-vpn.sock
rm -rf /var/run/tinytunl-vpn /var/log/tinytunl-vpn

bootout dev.warren.vpnd
install -d -o root -g wheel -m 755 "$SUPPORT" "$SUPPORT/bin" /var/log/warren-vpn
install -o root -g wheel -m 755 "$OPENVPN_SOURCE" "$SUPPORT/bin/openvpn"
install -o root -g wheel -m 755 "$HELPER_SOURCE" "$HELPER"
cat >"$PLIST" <<PLIST_END
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>dev.warren.vpnd</string>
  <key>ProgramArguments</key><array><string>$HELPER</string></array>
  <key>Sockets</key><dict><key>Listener</key><dict>
    <key>SockPathName</key><string>$SOCKET</string><key>SockPathMode</key><integer>438</integer>
  </dict></dict>
  <key>StandardErrorPath</key><string>/var/log/warren-vpn/helper.log</string>
</dict></plist>
PLIST_END
chown root:wheel "$PLIST"
chmod 644 "$PLIST"
rm -f "$SOCKET" # A socket file from an earlier run would end the wait below too early.
launchctl bootstrap system "$PLIST"
for _ in $(seq 1 50); do [ -S "$SOCKET" ] && break; sleep 0.1; done
[ -S "$SOCKET" ] || { echo "launchd did not make the helper socket"; exit 1; }
echo "installed: $HELPER, OpenVPN from $OPENVPN_SOURCE"
