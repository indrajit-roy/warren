#!/bin/bash
# Builds the app and puts the package for this system in dist/, ready for scripts/publish.sh.
#   macOS: dist/Warren-<version>-mac-arm64.zip
#   Linux: dist/Warren-<version>-linux-amd64.deb and dist/Warren-<version>-linux-x86_64.rpm
#          (for teammates, build them with scripts/package_linux.sh)
# Example: vp run app:package              build, then pack
#          bash scripts/package.sh --no-build   pack the last build again
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
RELEASE="apps/desktop/src-tauri/target/release/bundle"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"

if [ "${1:-}" != "--no-build" ]; then
  pnpm run app:build
fi
mkdir -p dist

if [ "$(uname)" = "Linux" ]; then
  DEB="$RELEASE/deb/Warren_${VERSION}_amd64.deb"
  RPM="$RELEASE/rpm/Warren-$VERSION-1.x86_64.rpm"
  for FILE in "$DEB" "$RPM"; do
    [ -f "$FILE" ] || { echo "no package at $FILE; build it first"; exit 1; }
  done
  OUT="dist/Warren-$VERSION-linux-amd64.deb"
  OUT_RPM="dist/Warren-$VERSION-linux-x86_64.rpm"
  cp "$DEB" "$OUT"
  cp "$RPM" "$OUT_RPM"
else
  BUNDLE="$RELEASE/macos/Warren.app"
  [ -d "$BUNDLE" ] || { echo "no app at $BUNDLE; build it first"; exit 1; }
  # The app must still be whole after the build, or the teammate gets an app that macOS refuses.
  codesign --verify --strict "$BUNDLE"
  ARCHS="$(lipo -archs "$BUNDLE/Contents/MacOS/warren")"
  [ "$ARCHS" = "arm64" ] || { echo "the app is for '$ARCHS'; the site offers it as arm64"; exit 1; }
  OUT="dist/Warren-$VERSION-mac-arm64.zip"
  rm -f "$OUT"
  # ditto keeps the signature and file modes. Finder's Compress can break them.
  ditto -c -k --keepParent "$BUNDLE" "$OUT"
  # Unpack the zip once to check that what teammates get still opens.
  CHECK="$(mktemp -d)"
  trap 'rm -rf "$CHECK"' EXIT
  ditto -x -k "$OUT" "$CHECK"
  codesign --verify --strict "$CHECK/Warren.app"
fi

# The build must not show the home folder of the person who built it (scripts/build.sh).
if [ "$(uname)" = "Linux" ]; then
  # Both packages hold the same two programs.
  LEAK="$(strings -n 6 apps/desktop/src-tauri/target/release/warren \
    vpn-helper/target/x86_64-unknown-linux-musl/release/warren-vpnd | grep -c "$HOME/" || true)"
else
  LEAK="$(strings -n 6 "$BUNDLE"/Contents/MacOS/* "$BUNDLE"/Contents/Resources/vpn/* | grep -c "$HOME/" || true)"
fi
[ "$LEAK" = "0" ] || { echo "the build has $LEAK paths with $HOME; build with vp run app:build"; exit 1; }

echo "Made $OUT ($(du -h "$OUT" | cut -f1))"
if [ -n "${OUT_RPM:-}" ]; then echo "Made $OUT_RPM ($(du -h "$OUT_RPM" | cut -f1))"; fi
echo "Publish it with: vp run app:publish"
