#!/bin/bash
# Builds the release app: first the VPN helper, then the app with the Expo window.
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
cargo build --release --manifest-path vpn-helper/Cargo.toml
pnpm --filter @warren/desktop run build
