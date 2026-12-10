#!/bin/bash
# Builds the Linux packages for teammates in an Ubuntu 24.04 (amd64) container and puts them in dist/: .deb (Ubuntu
# 24.04+, Debian 13) and .rpm (Fedora 43+, Silverblue, Bazzite). Its glibc 2.39 is one that all supported systems have.
# Uses Apple's `container` tool (with Rosetta) on macOS, Docker or Podman on Linux. The container builds from a copy
# of the repository, so this checkout stays as it is. Example: vp run app:package:linux
set -eu
cd "$(dirname "$0")/.."
IMAGE="warren-linux-build:24.04"
VERSION="$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' apps/desktop/src-tauri/tauri.conf.json)"
OUTS=("Warren-$VERSION-linux-amd64.deb" "Warren-$VERSION-linux-x86_64.rpm")
if [ "$(uname)" = "Darwin" ]; then
  TOOL=container WORK="${WARREN_LINUX_BUILD:-$HOME/Library/Caches/warren-linux-build}"
  RUN_OPTIONS=(--arch amd64 --rosetta --cpus "$(sysctl -n hw.ncpu)" --memory 8g) BUILD_OPTIONS=(--arch amd64)
else
  TOOL="$(command -v docker || command -v podman)" || { echo "install Docker or Podman"; exit 1; }
  WORK="${WARREN_LINUX_BUILD:-$HOME/.cache/warren-linux-build}" RUN_OPTIONS=(--platform linux/amd64) BUILD_OPTIONS=(--platform linux/amd64)
fi
# The image with the build tools is made again only when the Containerfile changes.
STAMP="$WORK/image-$(shasum -a 256 packaging/linux/Containerfile | cut -c1-12)"
if [ ! -f "$STAMP" ]; then
  "$TOOL" build "${BUILD_OPTIONS[@]}" -f packaging/linux/Containerfile -t "$IMAGE" packaging/linux
  mkdir -p "$WORK"
  touch "$STAMP"
fi
# The files that git does not ignore, with uncommitted changes. target/ and node_modules/ stay in $WORK for faster builds.
mkdir -p "$WORK/src" "$WORK/cargo-registry" dist
git ls-files -z --cached --others --exclude-standard | rsync -a --from0 --files-from=- . "$WORK/src/"
# pnpm fails when a package has an unapproved build script (esbuild), even with all packages installed.
# The leak check in package.sh looks for the container's home folder, /root.
"$TOOL" run --rm "${RUN_OPTIONS[@]}" -v "$WORK/src:/build" -v "$WORK/cargo-registry:/opt/cargo/registry" -w /build "$IMAGE" bash -c '
  set -eu
  pnpm install --frozen-lockfile --filter "@warren/desktop..." --filter "@warren/expo..." || true
  bash scripts/package.sh'
for OUT in "${OUTS[@]}"; do cp "$WORK/src/dist/$OUT" "dist/$OUT"; ls -l "dist/$OUT"; done
echo "Check them on fresh systems with: bash scripts/check_install_linux.sh"
echo "Publish them with: vp run app:publish"
