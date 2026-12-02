#!/bin/bash
# Builds a Linux kernel for the tunnel checks of scripts/check_install_linux.sh (macOS only).
#
# The default kernel of Apple's `container` tool has no tun device, so OpenVPN cannot open a
# tunnel in a test system. This builds the same kernel version with the same settings (read from
# the default kernel), plus tun. Only the test containers that ask for it with --kernel use it;
# the default kernel and all other containers stay as they are.
#
# The kernel goes to ~/Library/Caches/warren-linux-build/kernel/Image-<version>-tun. A second run
# with the kernel present does nothing.
# Example: bash packaging/linux/test/build_tun_kernel.sh
set -eu
VERSION=6.12.28
WORK="${WARREN_LINUX_BUILD:-$HOME/Library/Caches/warren-linux-build}/kernel"
KERNEL="$WORK/Image-$VERSION-tun"
if [ -f "$KERNEL" ]; then echo "$KERNEL"; exit 0; fi
mkdir -p "$WORK"

# The settings of the default kernel, from a container that runs on it.
container run --rm docker.io/library/ubuntu:24.04 sh -c 'zcat /proc/config.gz' >"$WORK/config-default"
grep -q "^CONFIG_IKCONFIG=y" "$WORK/config-default" || { echo "could not read the default kernel settings"; exit 1; }

container run --rm --cpus "$(sysctl -n hw.ncpu)" --memory 8g -v "$WORK:/work" \
  docker.io/library/ubuntu:24.04 bash -c "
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
echo "$KERNEL"
