#!/bin/bash
# Installs the VPN root helper on Linux and registers it with systemd. It must run as root.
# The app runs it from its package (with pkexec) at the first use of the VPN. To run it by hand,
# build the helper first: cargo build --release --manifest-path vpn-helper/Cargo.toml
# Needs: systemd, systemd-resolved, and OpenVPN 2.7 or newer from the system package.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
if [ -f "$HERE/tinytunl-vpnd" ]; then
  # Inside the app package, the helper is next to this script.
  HELPER_SOURCE="$HERE/tinytunl-vpnd"
else
  HELPER_SOURCE="$HERE/../vpn-helper/target/release/tinytunl-vpnd"
fi
[ -f "$HELPER_SOURCE" ] || { echo "no helper at $HELPER_SOURCE; build it first"; exit 1; }

# The helper runs this OpenVPN. It needs version 2.7 for --dns-updown.
OPENVPN=/usr/sbin/openvpn
[ -x "$OPENVPN" ] || { echo "OpenVPN is not installed. Install it: sudo apt install openvpn"; exit 1; }
OPENVPN_VERSION="$("$OPENVPN" --version | head -1 | cut -d' ' -f2)"
[ "$(printf '%s\n2.7\n' "$OPENVPN_VERSION" | sort -V | head -1)" = "2.7" ] \
  || { echo "OpenVPN $OPENVPN_VERSION is too old. TinyTunl needs 2.7 or newer"; exit 1; }
# The helper sends split DNS rules to systemd-resolved.
systemctl is-active --quiet systemd-resolved \
  || { echo "systemd-resolved does not run. TinyTunl needs it for company names"; exit 1; }

HELPER=/usr/local/libexec/tinytunl-vpnd
UNITS=/etc/systemd/system
SOCKET=/run/tinytunl-vpn.sock

# Stopping the service sends SIGTERM, and the old helper then stops its tunnels.
systemctl stop tinytunl-vpnd.socket tinytunl-vpnd.service 2>/dev/null || true
install -d -o root -g root -m 755 /usr/local/libexec
install -o root -g root -m 755 "$HELPER_SOURCE" "$HELPER"

cat > "$UNITS/tinytunl-vpnd.socket" <<UNIT_END
[Unit]
Description=TinyTunl VPN helper socket

[Socket]
ListenStream=$SOCKET
# Each user can connect. The helper itself checks that the user is the one at the screen.
SocketMode=0666
RemoveOnStop=yes

[Install]
WantedBy=sockets.target
UNIT_END

cat > "$UNITS/tinytunl-vpnd.service" <<UNIT_END
[Unit]
Description=TinyTunl VPN helper
Requires=tinytunl-vpnd.socket
After=network.target systemd-resolved.service

[Service]
# The helper ends by itself when no tunnel is up and no client is connected. The socket stays,
# and systemd starts the helper again for the next client.
ExecStart=$HELPER
LogsDirectory=tinytunl-vpn
UNIT_END
chmod 644 "$UNITS/tinytunl-vpnd.socket" "$UNITS/tinytunl-vpnd.service"

systemctl daemon-reload
systemctl enable --now tinytunl-vpnd.socket >/dev/null
for _ in $(seq 1 50); do [ -S "$SOCKET" ] && break; sleep 0.1; done
[ -S "$SOCKET" ] || { echo "systemd did not make the helper socket"; exit 1; }
echo "installed: $HELPER, OpenVPN $OPENVPN_VERSION from $OPENVPN"
