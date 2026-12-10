#!/bin/bash
# Builds the app and puts the package for this system in dist/ for scripts/publish.sh: on macOS Warren-<version>-mac-arm64.zip,
# on Linux Warren-<version>-linux-amd64.deb and -linux-x86_64.rpm (for teammates, use scripts/package_linux.sh).
# Example: vp run app:package   or   bash scripts/package.sh --no-build   (pack the last build again)
set -eu
cd "$(dirname "$0")/.."
RELEASE="apps/desktop/src-tauri/target/release/bundle"
VERSION="$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' apps/desktop/src-tauri/tauri.conf.json)"
[ "${1:-}" = "--no-build" ] || pnpm run app:build
mkdir -p dist
if [ "$(uname)" = "Linux" ]; then
  OUTS=("dist/Warren-$VERSION-linux-amd64.deb" "dist/Warren-$VERSION-linux-x86_64.rpm")
  for PAIR in "deb/Warren_${VERSION}_amd64.deb:${OUTS[0]}" "rpm/Warren-$VERSION-1.x86_64.rpm:${OUTS[1]}"; do
    [ -f "$RELEASE/${PAIR%%:*}" ] || { echo "no package at $RELEASE/${PAIR%%:*}; build it first"; exit 1; }
    cp "$RELEASE/${PAIR%%:*}" "${PAIR#*:}"
  done
  PROGRAMS=(apps/desktop/src-tauri/target/release/warren vpn-helper/target/x86_64-unknown-linux-musl/release/warren-vpnd)
else
  BUNDLE="$RELEASE/macos/Warren.app" OUTS=("dist/Warren-$VERSION-mac-arm64.zip")
  [ -d "$BUNDLE" ] || { echo "no app at $BUNDLE; build it first"; exit 1; }
  # The app must still be whole after the build, or the teammate gets an app that macOS refuses.
  codesign --verify --strict "$BUNDLE"
  ARCHS="$(lipo -archs "$BUNDLE/Contents/MacOS/warren")"
  [ "$ARCHS" = "arm64" ] || { echo "the app is for '$ARCHS'; the site offers it as arm64"; exit 1; }
  # ditto keeps the signature and file modes (Finder's Compress can break them). Unpack once to check that it still opens.
  rm -f "${OUTS[0]}"
  ditto -c -k --keepParent "$BUNDLE" "${OUTS[0]}"
  CHECK="$(mktemp -d)"
  trap 'rm -rf "$CHECK"' EXIT
  ditto -x -k "${OUTS[0]}" "$CHECK"
  codesign --verify --strict "$CHECK/Warren.app"
  PROGRAMS=("$BUNDLE"/Contents/MacOS/* "$BUNDLE"/Contents/Resources/vpn/*)
fi
# The build must not show the home folder of the person who built it (scripts/build.sh).
LEAK="$(strings -n 6 "${PROGRAMS[@]}" | grep -c "$HOME/" || true)"
[ "$LEAK" = "0" ] || { echo "the build has $LEAK paths with $HOME; build with vp run app:build"; exit 1; }
for OUT in "${OUTS[@]}"; do echo "Made $OUT ($(du -h "$OUT" | cut -f1))"; done
echo "Publish it with: vp run app:publish"
