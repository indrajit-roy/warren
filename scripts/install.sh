#!/bin/bash
# Builds Warren, installs it on this machine and starts it. Works on macOS and on Linux.
# It also stops and removes TinyTunl, the old name of the app. Open VPN tunnels stop.
# Example: bash scripts/install.sh              build, install, start
#          bash scripts/install.sh --no-build   install the last build again
# Before the first run on Linux, install the build packages (README, section Linux).
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
RELEASE="apps/desktop/src-tauri/target/release"

if [ "${1:-}" != "--no-build" ]; then
  # pnpm ends with an error when a package has a build script that nobody approved (esbuild),
  # also when all packages are installed. A real failure shows in the build below.
  [ -d node_modules ] || pnpm install || true
  if [ "$(uname)" = "Darwin" ] && [ ! -f vendor/openvpn/openvpn ]; then
    bash scripts/build_openvpn.sh
  fi
  # The installed app uses the Expo window, as the package for teammates does.
  pnpm run app:build:expo
fi

# pkill gives an error when the app does not run. That is not a failure here.
pkill -x warren || true
pkill -x tinytunl || true

if [ "$(uname)" = "Linux" ]; then
  VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"
  DEB="$ROOT/$RELEASE/bundle/deb/Warren_${VERSION}_$(dpkg --print-architecture).deb"
  [ -f "$DEB" ] || { echo "no package at $DEB; run without --no-build"; exit 1; }
  OLD_PACKAGE="$(dpkg -S /usr/bin/tinytunl 2>/dev/null | cut -d: -f1)"
  if [ -n "$OLD_PACKAGE" ]; then sudo apt remove -y "$OLD_PACKAGE"; fi
  sudo apt install -y "$DEB"
  # setsid lets the app live on after this terminal closes.
  setsid warren >/dev/null 2>&1 &
  echo "Warren is installed and runs. Find its icon (a rabbit in a circle) in the top bar."
else
  BUNDLE="$RELEASE/bundle/macos/Warren.app"
  [ -d "$BUNDLE" ] || { echo "no app at $BUNDLE; run without --no-build"; exit 1; }
  rm -rf /Applications/Warren.app /Applications/TinyTunl.app
  # ditto keeps the signature and file modes.
  ditto "$BUNDLE" /Applications/Warren.app
  open /Applications/Warren.app
  echo "Warren is installed and runs. Find its icon (a rabbit in a circle) in the menu bar."
fi
echo "The first time you connect a VPN, the system asks for your password. This installs the VPN helper."
