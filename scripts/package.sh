#!/bin/bash
# Builds the app with the Expo window and packs it as a zip to share with teammates in Slack.
# The app is not signed, so the message it prints has one Terminal line that installs the app
# and removes the macOS "downloaded from the internet" flag. It copies the message to the clipboard.
# Example: vp run app:package   ->  dist/Warren-0.1.0.zip
# Add --no-build to pack the last build again.
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BUNDLE="apps/desktop/src-tauri/target/release/bundle/macos/Warren.app"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"

if [ "$(uname)" = "Linux" ]; then
  # On Linux the package is a .deb. apt installs OpenVPN 2.7 and systemd-resolved with it.
  # Example: vp run app:package  ->  dist/Warren-0.1.0-amd64.deb
  ARCH="$(dpkg --print-architecture)"
  if [ "${1:-}" != "--no-build" ]; then
    # The installed app uses the Expo window, as on macOS.
    pnpm run app:build:expo
  fi
  DEB="apps/desktop/src-tauri/target/release/bundle/deb/Warren_${VERSION}_$ARCH.deb"
  [ -f "$DEB" ] || { echo "no package at $DEB; build it first"; exit 1; }
  DEB_NAME="Warren-$VERSION-$ARCH.deb"
  mkdir -p dist
  cp "$DEB" "dist/$DEB_NAME"
  MESSAGE="*Install Warren $VERSION on Linux* (Ubuntu 26.04 or newer, $ARCH)
1. Download \`$DEB_NAME\` from this message. Leave it in Downloads.
2. Open a terminal and paste:
\`\`\`
pkill -x warren; pkill -x tinytunl; OLD=\$(dpkg -S /usr/bin/tinytunl 2>/dev/null | cut -d: -f1); [ -n \"\$OLD\" ] && sudo apt remove -y \"\$OLD\"; sudo apt install -y ~/Downloads/$DEB_NAME && (setsid warren >/dev/null 2>&1 &)
\`\`\`
3. Find the Warren icon (a rabbit in a circle) in the top bar. The first time you connect a VPN, Linux asks for your password. This installs the VPN helper."
  echo
  echo "Made dist/$DEB_NAME ($(du -h "dist/$DEB_NAME" | cut -f1))"
  echo "Upload the package to Slack and post this message with it:"
  echo "------------------------------------------------------------------------"
  printf '%s\n' "$MESSAGE"
  exit 0
fi

ZIP_NAME="Warren-$VERSION.zip"
ZIP="$ROOT/dist/$ZIP_NAME"

if [ "${1:-}" != "--no-build" ]; then
  # The installed app uses the Expo window. The web window build has no profile animations.
  pnpm run app:build:expo
fi
[ -d "$BUNDLE" ] || { echo "no app at $BUNDLE; build it first"; exit 1; }

# The app must still be whole after the build, or the teammate gets an app that macOS refuses.
codesign --verify --strict "$BUNDLE"
ARCHS="$(lipo -archs "$BUNDLE/Contents/MacOS/warren")"

mkdir -p dist
rm -f "$ZIP"
# ditto keeps the signature and file modes. Finder's Compress can break them.
ditto -c -k --keepParent "$BUNDLE" "$ZIP"

# Unpack the zip once to check that what teammates get still opens.
CHECK="$(mktemp -d)"
trap 'rm -rf "$CHECK"' EXIT
ditto -x -k "$ZIP" "$CHECK"
codesign --verify --strict "$CHECK/Warren.app"

# ditto cannot unpack straight into /Applications ("Operation not permitted"), because it tries to
# change that folder. So it unpacks to a temporary folder and the app is moved from there.
# The line also stops and removes TinyTunl, the old name of the app.
INSTALL="pkill -x warren; pkill -x tinytunl; rm -rf /Applications/Warren.app /Applications/TinyTunl.app; T=\$(mktemp -d) && ditto -xk ~/Downloads/$ZIP_NAME \"\$T\" && mv \"\$T/Warren.app\" /Applications/ && xattr -dr com.apple.quarantine /Applications/Warren.app && open /Applications/Warren.app"
MESSAGE="*Install Warren $VERSION* (Macs with Apple silicon only)
1. Download \`$ZIP_NAME\` from this message. Leave it in Downloads.
2. Open Terminal and paste:
\`\`\`
$INSTALL
\`\`\`
3. Find the Warren icon (a rabbit in a circle) in the menu bar. The first time you connect a VPN, macOS asks for your Mac password. This installs the VPN helper.

To update, download the new zip and paste its line. Safari unzips downloads by itself, so download with the Slack app or Chrome."

printf '%s\n' "$MESSAGE" | pbcopy
echo
echo "Made $ZIP ($(du -h "$ZIP" | cut -f1), $ARCHS)"
echo "Upload the zip to Slack and post this message with it. It is on the clipboard:"
echo "------------------------------------------------------------------------"
printf '%s\n' "$MESSAGE"
