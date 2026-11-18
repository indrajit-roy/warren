#!/bin/bash
# Builds the app with the Expo window and packs it as a zip to share with teammates in Slack.
# The app is not signed, so the message it prints has one Terminal line that installs the app
# and removes the macOS "downloaded from the internet" flag. It copies the message to the clipboard.
# Example: vp run app:package   ->  dist/TinyTunl-0.1.0.zip
# Add --no-build to pack the last build again.
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BUNDLE="apps/desktop/src-tauri/target/release/bundle/macos/TinyTunl.app"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"
ZIP_NAME="TinyTunl-$VERSION.zip"
ZIP="$ROOT/dist/$ZIP_NAME"

if [ "${1:-}" != "--no-build" ]; then
  # The installed app uses the Expo window. The web window build has no profile animations.
  pnpm run app:build:expo
fi
[ -d "$BUNDLE" ] || { echo "no app at $BUNDLE; build it first"; exit 1; }

# The app must still be whole after the build, or the teammate gets an app that macOS refuses.
codesign --verify --strict "$BUNDLE"
ARCHS="$(lipo -archs "$BUNDLE/Contents/MacOS/tinytunl")"

mkdir -p dist
rm -f "$ZIP"
# ditto keeps the signature and file modes. Finder's Compress can break them.
ditto -c -k --keepParent "$BUNDLE" "$ZIP"

# Unpack the zip once to check that what teammates get still opens.
CHECK="$(mktemp -d)"
trap 'rm -rf "$CHECK"' EXIT
ditto -x -k "$ZIP" "$CHECK"
codesign --verify --strict "$CHECK/TinyTunl.app"

# ditto cannot unpack straight into /Applications ("Operation not permitted"), because it tries to
# change that folder. So it unpacks to a temporary folder and the app is moved from there.
INSTALL="pkill -x tinytunl; rm -rf /Applications/TinyTunl.app; T=\$(mktemp -d) && ditto -xk ~/Downloads/$ZIP_NAME \"\$T\" && mv \"\$T/TinyTunl.app\" /Applications/ && xattr -dr com.apple.quarantine /Applications/TinyTunl.app && open /Applications/TinyTunl.app"
MESSAGE="*Install TinyTunl $VERSION* (Macs with Apple silicon only)
1. Download \`$ZIP_NAME\` from this message. Leave it in Downloads.
2. Open Terminal and paste:
\`\`\`
$INSTALL
\`\`\`
3. Find the tunnel icon in the menu bar. The first time you connect a VPN, macOS asks for your Mac password. This installs the VPN helper.

To update, download the new zip and paste its line. Safari unzips downloads by itself, so download with the Slack app or Chrome."

printf '%s\n' "$MESSAGE" | pbcopy
echo
echo "Made $ZIP ($(du -h "$ZIP" | cut -f1), $ARCHS)"
echo "Upload the zip to Slack and post this message with it. It is on the clipboard:"
echo "------------------------------------------------------------------------"
printf '%s\n' "$MESSAGE"
