#!/bin/bash
# Builds the release app: first the VPN helper, then the app with the Expo window.
# On Linux, use scripts/package_linux.sh for packages that teammates install: it builds on
# Ubuntu 24.04, so the app also starts on older systems.
# Rust puts the full path of each source file into its error messages. These paths start with the
# home folder, so they show the name of the person who built the app. --remap-path-prefix writes
# "~" in place of the home folder.
# Example: vp run app:build   ->  apps/desktop/src-tauri/target/release/bundle/
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
if [ "$(uname)" = "Darwin" ]; then
  # The macOS app includes our own OpenVPN build and its license texts.
  [ -f vendor/openvpn/openvpn ] || bash scripts/build_openvpn.sh
  [ -f vendor/openvpn/LICENSES.txt ] || bash scripts/openvpn_notices.sh
fi
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
if [ "$(uname)" = "Linux" ]; then
  # The Linux helper is a static (musl) program: it needs no system library, so the same file runs
  # on each Linux system. The packages take it from target/x86_64-unknown-linux-musl/.
  cargo build --release --target x86_64-unknown-linux-musl --manifest-path vpn-helper/Cargo.toml
else
  cargo build --release --manifest-path vpn-helper/Cargo.toml
fi
pnpm --filter @warren/desktop run build
