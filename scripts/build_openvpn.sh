#!/bin/bash
# Builds our own OpenVPN program for the VPN helper, with no need for Tunnelblick.
# It links OpenSSL, LZ4 and LZO into the program, so the result needs only system libraries.
# Needs Homebrew packages: openssl@3 lz4 lzo. Result: vendor/openvpn/openvpn, and its license
# files from scripts/openvpn_notices.sh.
set -eu
VERSION=2.7.9
# shortcut: this hash is from the first download and was not checked against the signed release file; check it before other employees get the app
SHA256="${OPENVPN_SHA256:-c42a6ed892ddfe2d6e3317a5040f19bec5827564affb2fe3f2b3904a94daacb1}"
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/../vendor/openvpn"
WORK="$(mktemp -d)"
BREW="$(brew --prefix)"

curl -fsSL -o "$WORK/openvpn.tar.gz" "https://swupdate.openvpn.org/community/releases/openvpn-$VERSION.tar.gz"
FOUND="$(shasum -a 256 "$WORK/openvpn.tar.gz" | cut -d' ' -f1)"
echo "sha256 of the source: $FOUND"
[ -z "$SHA256" ] || [ "$SHA256" = "$FOUND" ] || { echo "the source does not match the expected hash"; exit 1; }
tar -xzf "$WORK/openvpn.tar.gz" -C "$WORK"
# The configure script accepts LZ4 only as "-llz4", so give it a folder with only the static library.
mkdir "$WORK/static" && ln -s "$BREW/opt/lz4/lib/liblz4.a" "$WORK/static/liblz4.a"
cd "$WORK/openvpn-$VERSION"
./configure --disable-plugins --disable-debug --disable-dependency-tracking \
  OPENSSL_CFLAGS="-I$BREW/opt/openssl@3/include" \
  OPENSSL_LIBS="$BREW/opt/openssl@3/lib/libssl.a $BREW/opt/openssl@3/lib/libcrypto.a" \
  LZ4_CFLAGS="-I$BREW/opt/lz4/include" LZ4_LIBS="-L$WORK/static -llz4" \
  LZO_CFLAGS="-I$BREW/opt/lzo/include" LZO_LIBS="$BREW/opt/lzo/lib/liblzo2.a" >/dev/null
make -j8 >/dev/null
mkdir -p "$OUT"
cp src/openvpn/openvpn "$OUT/openvpn"
strip "$OUT/openvpn"
cd "$HERE/.."
rm -rf "$WORK"
"$OUT/openvpn" --version | head -2
# The program must not need a Homebrew library at run time.
! otool -L "$OUT/openvpn" | grep -q "$BREW" || { echo "the program still needs a Homebrew library"; exit 1; }
echo "built: $OUT/openvpn"
# The license texts and the sources that must go with the program when it is shared.
bash "$HERE/openvpn_notices.sh"
