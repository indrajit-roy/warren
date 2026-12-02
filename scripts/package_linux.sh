#!/bin/bash
# Builds the Linux packages for teammates in an Ubuntu 24.04 container (amd64), and puts them in
# dist/ for scripts/publish.sh:
#   dist/Warren-<version>-linux-amd64.deb    Ubuntu 24.04 and newer, Debian 13
#   dist/Warren-<version>-linux-x86_64.rpm   Fedora 43 and newer, Silverblue, Bazzite
#
# Why a container: a program built on a new Linux needs the new glibc, and it does not start on
# older systems. Ubuntu 24.04 has glibc 2.39, which all supported systems have or exceed.
#
# On macOS it uses Apple's `container` tool (with Rosetta for amd64). On Linux it uses Docker or
# Podman. The container builds from a copy of the repository, so the node_modules of this
# checkout stay as they are.
# Example: vp run app:package:linux
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
IMAGE="warren-linux-build:24.04"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"
if [ "$(uname)" = "Darwin" ]; then
  TOOL=container
  WORK="${WARREN_LINUX_BUILD:-$HOME/Library/Caches/warren-linux-build}"
  RUN_OPTIONS=(--arch amd64 --rosetta --cpus "$(sysctl -n hw.ncpu)" --memory 8g)
  BUILD_OPTIONS=(--arch amd64)
else
  TOOL="$(command -v docker || command -v podman)" || { echo "install Docker or Podman"; exit 1; }
  WORK="${WARREN_LINUX_BUILD:-$HOME/.cache/warren-linux-build}"
  RUN_OPTIONS=(--platform linux/amd64)
  BUILD_OPTIONS=(--platform linux/amd64)
fi

# The image has the build tools. It is made once, and again when the Containerfile changes.
STAMP="$WORK/image-$(shasum -a 256 packaging/linux/Containerfile | cut -c1-12)"
if [ ! -f "$STAMP" ]; then
  "$TOOL" build "${BUILD_OPTIONS[@]}" -f packaging/linux/Containerfile -t "$IMAGE" packaging/linux
  mkdir -p "$WORK"
  touch "$STAMP"
fi

# The files of the repository (also new files that git does not ignore), with the changes that are
# not committed. target/ and node_modules/ of earlier builds stay in $WORK, so a new build is faster.
mkdir -p "$WORK/src" "$WORK/cargo-registry"
git ls-files -z --cached --others --exclude-standard | rsync -a --from0 --files-from=- . "$WORK/src/"

"$TOOL" run --rm "${RUN_OPTIONS[@]}" \
  -v "$WORK/src:/build" -v "$WORK/cargo-registry:/opt/cargo/registry" -w /build \
  "$IMAGE" bash -c '
    set -eu
    # pnpm ends with an error when a package has a build script that nobody approved (esbuild),
    # also when all packages are installed. A real failure shows in the build below.
    pnpm install --frozen-lockfile --filter "@warren/desktop..." --filter "@warren/expo..." || true
    # The home folder of the container is /root. The leak check in package.sh looks for it.
    bash scripts/package.sh'

mkdir -p dist
cp "$WORK/src/dist/Warren-$VERSION-linux-amd64.deb" "$WORK/src/dist/Warren-$VERSION-linux-x86_64.rpm" dist/
ls -l "dist/Warren-$VERSION-linux-amd64.deb" "dist/Warren-$VERSION-linux-x86_64.rpm"
echo "Check them on fresh systems with: bash scripts/check_install_linux.sh"
echo "Publish them with: vp run app:publish"
