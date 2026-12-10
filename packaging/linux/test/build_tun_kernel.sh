#!/bin/bash
# Builds a Linux kernel with tun for the tunnel checks of scripts/check_install_linux.sh (macOS only): the default
# kernel of Apple's `container` tool has none. Same version and settings as the default kernel, plus tun; only
# containers that ask for it with --kernel use it. A second run reuses the kernel.
# Example: bash packaging/linux/test/build_tun_kernel.sh   ->  prints the kernel path
set -eu
VERSION=6.12.28 WORK="${WARREN_LINUX_BUILD:-$HOME/Library/Caches/warren-linux-build}/kernel"
KERNEL="$WORK/Image-$VERSION-tun"
if [ ! -f "$KERNEL" ]; then
  mkdir -p "$WORK"
  container run --rm docker.io/library/ubuntu:24.04 sh -c 'zcat /proc/config.gz' >"$WORK/config-default"
  grep -q "^CONFIG_IKCONFIG=y" "$WORK/config-default" || { echo "could not read the default kernel settings"; exit 1; }
  container run --rm --cpus "$(sysctl -n hw.ncpu)" --memory 8g -v "$WORK:/work" docker.io/library/ubuntu:24.04 bash -c "
    set -eu
    apt-get update -q >/dev/null
    DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends \
      build-essential flex bison bc libelf-dev libssl-dev curl ca-certificates xz-utils cpio python3 >/dev/null
    cd /tmp
    curl -fsSL https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-$VERSION.tar.xz | tar -xJ
    cd linux-$VERSION
    cp /work/config-default .config
    scripts/config --enable TUN
    make olddefconfig >/dev/null
    grep -q '^CONFIG_TUN=y' .config
    make -j\"\$(nproc)\" Image >/dev/null
    cp arch/arm64/boot/Image /work/Image-$VERSION-tun"
fi
echo "$KERNEL"
