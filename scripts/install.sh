#!/bin/bash
# Builds Warren, installs it on this machine (macOS or Linux) and starts it. It also stops and removes TinyTunl, the
# old name of the app. Open VPN tunnels stop. Before the first run on Linux, install the build packages (README, Linux).
# Example: bash scripts/install.sh [--no-build]   (--no-build installs the last build again)
set -eu
cd "$(dirname "$0")/.."
RELEASE="$PWD/apps/desktop/src-tauri/target/release/bundle" BAR="menu bar"
if [ "${1:-}" != "--no-build" ]; then
  # pnpm fails when a package has an unapproved build script (esbuild), even with all packages installed.
  [ -d node_modules ] || pnpm install || true
  pnpm run app:build
fi
pkill -x 'warren|tinytunl' || true
if [ "$(uname)" = "Linux" ]; then
  VERSION="$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' apps/desktop/src-tauri/tauri.conf.json)"
  DEB="$RELEASE/deb/Warren_${VERSION}_$(dpkg --print-architecture).deb" BAR="top bar"
  [ -f "$DEB" ] || { echo "no package at $DEB; run without --no-build"; exit 1; }
  OLD_PACKAGE="$(dpkg -S /usr/bin/tinytunl 2>/dev/null | cut -d: -f1)"
  [ -z "$OLD_PACKAGE" ] || sudo apt remove -y "$OLD_PACKAGE"
  sudo apt install -y "$DEB"
  setsid warren >/dev/null 2>&1 &
else
  [ -d "$RELEASE/macos/Warren.app" ] || { echo "no app at $RELEASE/macos/Warren.app; run without --no-build"; exit 1; }
  rm -rf /Applications/Warren.app /Applications/TinyTunl.app
  ditto "$RELEASE/macos/Warren.app" /Applications/Warren.app # ditto keeps the signature and file modes.
  open /Applications/Warren.app
fi
echo "Warren is installed and runs. Find its icon (a rabbit in a circle) in the $BAR."
echo "The first time you connect a VPN, the system asks for your password. This installs the VPN helper."
