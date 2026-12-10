#!/bin/bash
# Installs a helper that you built yourself on Linux, for checks without the package (as root). Its units in
# /etc/systemd/system come before those of the package, until the package setup runs again and removes them.
# Needs systemd, systemd-resolved and the system OpenVPN 2.6+. Build the helper first (scripts/build.sh builds it static):
#   cargo build --release --manifest-path vpn-helper/Cargo.toml
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
HELPER_SOURCE="$HERE/../vpn-helper/target/x86_64-unknown-linux-musl/release/warren-vpnd"
[ -f "$HELPER_SOURCE" ] || HELPER_SOURCE="$HERE/../vpn-helper/target/release/warren-vpnd"
[ -f "$HELPER_SOURCE" ] || { echo "no helper at $HELPER_SOURCE; build it first"; exit 1; }
[ -x /usr/sbin/openvpn ] || { echo "OpenVPN is not installed. Install the openvpn package of your system"; exit 1; }
OPENVPN_VERSION="$(/usr/sbin/openvpn --version | head -1 | cut -d' ' -f2)"
[ "$(printf '%s\n2.6\n' "$OPENVPN_VERSION" | sort -V | head -1)" = "2.6" ] || { echo "OpenVPN $OPENVPN_VERSION is too old. Warren needs 2.6 or newer"; exit 1; }
systemctl is-active --quiet systemd-resolved || { echo "systemd-resolved does not run. Warren needs it for company names"; exit 1; }
HELPER=/usr/local/libexec/warren-vpnd UNITS=/etc/systemd/system
# TinyTunl is the old name of the app: remove its helper and keep its saved profiles.
# shortcut: only for machines that had TinyTunl, remove this block when nobody has it installed.
systemctl disable --now tinytunl-vpnd.socket 2>/dev/null || true
systemctl stop tinytunl-vpnd.service 2>/dev/null || true
if [ -d /var/lib/tinytunl ] && [ ! -e /var/lib/warren ]; then mv /var/lib/tinytunl /var/lib/warren; fi
rm -f "$UNITS/tinytunl-vpnd.socket" "$UNITS/tinytunl-vpnd.service" /usr/local/libexec/tinytunl-vpnd
rm -rf /run/tinytunl-vpn /var/log/tinytunl-vpn
# Stopping the service sends SIGTERM, and the old helper then stops its tunnels.
systemctl stop warren-vpnd.socket warren-vpnd.service 2>/dev/null || true
install -d -o root -g root -m 755 /usr/local/libexec
install -o root -g root -m 755 "$HELPER_SOURCE" "$HELPER"
# The units of the package, with the helper path of this script.
install -m 644 "$HERE/../packaging/linux/warren-vpnd.socket" "$UNITS/warren-vpnd.socket"
sed "s|^ExecStart=.*|ExecStart=$HELPER|" "$HERE/../packaging/linux/warren-vpnd.service" >"$UNITS/warren-vpnd.service"
chmod 644 "$UNITS/warren-vpnd.service"
systemctl daemon-reload
systemctl enable --now warren-vpnd.socket >/dev/null
for _ in $(seq 1 50); do [ -S /run/warren-vpn.sock ] && break; sleep 0.1; done
[ -S /run/warren-vpn.sock ] || { echo "systemd did not make the helper socket"; exit 1; }
echo "installed: $HELPER, OpenVPN $OPENVPN_VERSION from /usr/sbin/openvpn"
