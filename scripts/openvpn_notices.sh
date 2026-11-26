#!/bin/bash
# Makes the license files for the OpenVPN program that the macOS app includes
# (vendor/openvpn/openvpn, from scripts/build_openvpn.sh). OpenVPN and LZO use the GPLv2 license,
# so whoever shares the app must also give their source. OpenSSL and LZ4 need their license text.
#
# It makes, in vendor/openvpn/:
#   LICENSES.txt   the parts, their versions, and the full license texts. The app includes it.
#   notices.json   the same parts for the download page (scripts/publish.sh puts it in latest.json).
#   sources/       the source of OpenVPN and LZO, the build script and LICENSES.txt.
#                  scripts/publish.sh uploads them to https://warren.naru.fyi/sources/.
#
# build_openvpn.sh runs it at the end. The LZ4 version comes from Homebrew; give LZ4_VERSION when
# Homebrew was updated after the build.
# Example: LZ4_VERSION=1.10.0 bash scripts/openvpn_notices.sh
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/vendor/openvpn"
BREW="$(brew --prefix)"
[ -x "$OUT/openvpn" ] || { echo "no $OUT/openvpn; run scripts/build_openvpn.sh first"; exit 1; }

# "OpenVPN 2.7.9 ..." and "library versions: OpenSSL 3.6.4 25 Aug 2026, LZO 2.10"
VERSION_TEXT="$("$OUT/openvpn" --version | head -2)"
OPENVPN_VERSION="$(sed -n '1s/^OpenVPN \([^ ]*\).*/\1/p' <<<"$VERSION_TEXT")"
OPENSSL_VERSION="$(sed -n '2s/.*OpenSSL \([^ ]*\).*/\1/p' <<<"$VERSION_TEXT")"
LZO_VERSION="$(sed -n '2s/.*LZO \([^ ,]*\).*/\1/p' <<<"$VERSION_TEXT")"
LZ4_VERSION="${LZ4_VERSION:-$(brew list --versions lz4 | awk '{print $NF}')}"
echo "OpenVPN $OPENVPN_VERSION, OpenSSL $OPENSSL_VERSION, LZO $LZO_VERSION, LZ4 $LZ4_VERSION"

SOURCES="$OUT/sources"
mkdir -p "$SOURCES"
# Fetches a source file once and checks its SHA-256.
fetch() {
  local name="$1" url="$2" sha256="$3"
  if [ ! -f "$SOURCES/$name" ]; then
    curl -fsSL -o "$SOURCES/$name.part" "$url"
    mv "$SOURCES/$name.part" "$SOURCES/$name"
  fi
  [ "$(shasum -a 256 "$SOURCES/$name" | cut -d' ' -f1)" = "$sha256" ] ||
    { echo "$name does not match its SHA-256"; rm -f "$SOURCES/$name"; exit 1; }
}
OPENVPN_SHA256="$(sed -n 's/^SHA256="\${OPENVPN_SHA256:-\([0-9a-f]*\)}"/\1/p' "$ROOT/scripts/build_openvpn.sh")"
fetch "openvpn-$OPENVPN_VERSION.tar.gz" \
  "https://swupdate.openvpn.org/community/releases/openvpn-$OPENVPN_VERSION.tar.gz" "$OPENVPN_SHA256"
LZO_SHA256="$(brew info --json=v2 lzo | python3 -c 'import json, sys; print(json.load(sys.stdin)["formulae"][0]["urls"]["stable"]["checksum"])')"
fetch "lzo-$LZO_VERSION.tar.gz" \
  "https://www.oberhumer.com/opensource/lzo/download/lzo-$LZO_VERSION.tar.gz" "$LZO_SHA256"
cp "$ROOT/scripts/build_openvpn.sh" "$SOURCES/build_openvpn.sh"

# Writes one license text with a title line.
section() {
  printf '\n\n==== %s ====\n\n' "$1"
  cat "$2"
}
{
  printf 'Open-source parts of Warren for macOS\n\n'
  printf 'Warren.app/Contents/Resources/vpn/openvpn is OpenVPN %s, built by\n' "$OPENVPN_VERSION"
  printf 'scripts/build_openvpn.sh with these libraries linked into it:\n\n'
  printf '  %-16s %-14s source: %s\n' \
    "OpenVPN $OPENVPN_VERSION" GPL-2.0 "https://warren.naru.fyi/sources/openvpn-$OPENVPN_VERSION.tar.gz" \
    "LZO $LZO_VERSION" GPL-2.0 "https://warren.naru.fyi/sources/lzo-$LZO_VERSION.tar.gz" \
    "OpenSSL $OPENSSL_VERSION" Apache-2.0 "https://github.com/openssl/openssl/releases/tag/openssl-$OPENSSL_VERSION" \
    "LZ4 $LZ4_VERSION" BSD-2-Clause "https://github.com/lz4/lz4/releases/tag/v$LZ4_VERSION"
  printf '\nOpenVPN was not changed. The build script is at https://warren.naru.fyi/sources/build_openvpn.sh.\n'
  printf 'The license texts follow.\n'
  tar -xzOf "$SOURCES/openvpn-$OPENVPN_VERSION.tar.gz" "openvpn-$OPENVPN_VERSION/COPYING" >"$SOURCES/.openvpn-copying"
  section "OpenVPN: COPYING" "$SOURCES/.openvpn-copying"
  tar -xzOf "$SOURCES/openvpn-$OPENVPN_VERSION.tar.gz" "openvpn-$OPENVPN_VERSION/COPYRIGHT.GPL" >"$SOURCES/.openvpn-gpl"
  section "OpenVPN: COPYRIGHT.GPL (GNU General Public License version 2)" "$SOURCES/.openvpn-gpl"
  section "LZO: COPYING" "$BREW/opt/lzo/COPYING"
  section "OpenSSL: LICENSE.txt" "$BREW/opt/openssl@3/LICENSE.txt"
  section "LZ4: LICENSE" "$BREW/opt/lz4/LICENSE"
} >"$OUT/LICENSES.txt"
rm -f "$SOURCES/.openvpn-copying" "$SOURCES/.openvpn-gpl"
cp "$OUT/LICENSES.txt" "$SOURCES/openvpn-licenses.txt"

cat >"$OUT/notices.json" <<EOF
[
  {"name": "OpenVPN", "version": "$OPENVPN_VERSION", "license": "GPL-2.0", "source": "/sources/openvpn-$OPENVPN_VERSION.tar.gz"},
  {"name": "LZO", "version": "$LZO_VERSION", "license": "GPL-2.0", "source": "/sources/lzo-$LZO_VERSION.tar.gz"},
  {"name": "OpenSSL", "version": "$OPENSSL_VERSION", "license": "Apache-2.0", "source": "https://github.com/openssl/openssl/releases/tag/openssl-$OPENSSL_VERSION"},
  {"name": "LZ4", "version": "$LZ4_VERSION", "license": "BSD-2-Clause", "source": "https://github.com/lz4/lz4/releases/tag/v$LZ4_VERSION"}
]
EOF
echo "made $OUT/LICENSES.txt, $OUT/notices.json and $SOURCES/"
