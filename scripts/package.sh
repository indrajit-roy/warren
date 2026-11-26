#!/bin/bash
# Builds the app and puts the package for this system in dist/, ready for scripts/publish.sh.
#   macOS: dist/Warren-<version>-mac-arm64.zip
#   Linux: dist/Warren-<version>-linux-<arch>.deb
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
  ARCH="$(dpkg --print-architecture)"
  DEB="$RELEASE/deb/Warren_${VERSION}_$ARCH.deb"
  [ -f "$DEB" ] || { echo "no package at $DEB; build it first"; exit 1; }
  OUT="dist/Warren-$VERSION-linux-$ARCH.deb"
  cp "$DEB" "$OUT"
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
  LEAK="$(dpkg-deb --fsys-tarfile "$OUT" | strings -n 6 | grep -c "$HOME/" || true)"
else
  LEAK="$(strings -n 6 "$BUNDLE"/Contents/MacOS/* "$BUNDLE"/Contents/Resources/vpn/* | grep -c "$HOME/" || true)"
fi
[ "$LEAK" = "0" ] || { echo "the build has $LEAK paths with $HOME; build with vp run app:build"; exit 1; }

echo "Made $OUT ($(du -h "$OUT" | cut -f1))"
echo "Publish it with: vp run app:publish"
