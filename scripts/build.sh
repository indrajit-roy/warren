#!/bin/bash
# Builds the release app: first the VPN helper, then the app with its window. Linux packages for teammates come from
# scripts/package_linux.sh. Example: vp run app:build  ->  apps/desktop/src-tauri/target/release/bundle/
set -eu
cd "$(dirname "$0")/.."
# Rust writes the full source paths into its messages, and they show the builder's home folder.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
if [ "$(uname)" = "Linux" ]; then # A static (musl) helper needs no system library, so one file runs on each Linux system.
  cargo build --release --target x86_64-unknown-linux-musl --manifest-path vpn-helper/Cargo.toml
else # The macOS app includes our own OpenVPN build and its license texts.
  [ -f vendor/openvpn/openvpn ] || bash scripts/build_openvpn.sh
  [ -f vendor/openvpn/LICENSES.txt ] || bash scripts/openvpn_notices.sh
  cargo build --release --manifest-path vpn-helper/Cargo.toml
fi
pnpm --filter @warren/desktop run build
