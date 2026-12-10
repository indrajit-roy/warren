#!/bin/bash
# Makes the license files for the OpenVPN of the macOS app (from scripts/build_openvpn.sh). OpenVPN and LZO are GPLv2,
# so whoever shares the app must also give their source; OpenSSL and LZ4 need their license text. In vendor/openvpn/:
# LICENSES.txt (in the app), notices.json (scripts/publish.sh puts it in latest.json), and sources/ (which publish.sh
# uploads to https://warren.naru.fyi/sources/). The LZ4 version comes from Homebrew; give LZ4_VERSION when Homebrew
# was updated after the build. Example: LZ4_VERSION=1.10.0 bash scripts/openvpn_notices.sh
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/vendor/openvpn" BREW="$(brew --prefix)"
SOURCES="$OUT/sources" SITE="https://warren.naru.fyi/sources"
[ -x "$OUT/openvpn" ] || { echo "no $OUT/openvpn; run scripts/build_openvpn.sh first"; exit 1; }
# "OpenVPN 2.7.9 ..." and "library versions: OpenSSL 3.6.4 25 Aug 2026, LZO 2.10"
VERSION_TEXT="$("$OUT/openvpn" --version | head -2)"
OPENVPN_VERSION="$(sed -n '1s/^OpenVPN \([^ ]*\).*/\1/p' <<<"$VERSION_TEXT")"
OPENSSL_VERSION="$(sed -n '2s/.*OpenSSL \([^ ]*\).*/\1/p' <<<"$VERSION_TEXT")"
LZO_VERSION="$(sed -n '2s/.*LZO \([^ ,]*\).*/\1/p' <<<"$VERSION_TEXT")"
LZ4_VERSION="${LZ4_VERSION:-$(brew list --versions lz4 | awk '{print $NF}')}"
echo "OpenVPN $OPENVPN_VERSION, OpenSSL $OPENSSL_VERSION, LZO $LZO_VERSION, LZ4 $LZ4_VERSION"
OPENSSL_URL="https://github.com/openssl/openssl/releases/tag/openssl-$OPENSSL_VERSION"
LZ4_URL="https://github.com/lz4/lz4/releases/tag/v$LZ4_VERSION"
# Fetches a source file once and checks its SHA-256. Example: fetch name.tar.gz https://... <sha256>
fetch() {
  [ -f "$SOURCES/$1" ] || { curl -fsSL -o "$SOURCES/$1.part" "$2" && mv "$SOURCES/$1.part" "$SOURCES/$1"; }
  [ "$(shasum -a 256 "$SOURCES/$1" | cut -d' ' -f1)" = "$3" ] || { echo "$1 does not match its SHA-256"; rm -f "$SOURCES/$1"; exit 1; }
}
mkdir -p "$SOURCES"
fetch "openvpn-$OPENVPN_VERSION.tar.gz" "https://swupdate.openvpn.org/community/releases/openvpn-$OPENVPN_VERSION.tar.gz" \
  "$(sed -n 's/^SHA256="\${OPENVPN_SHA256:-\([0-9a-f]*\)}"/\1/p' "$ROOT/scripts/build_openvpn.sh")"
fetch "lzo-$LZO_VERSION.tar.gz" "https://www.oberhumer.com/opensource/lzo/download/lzo-$LZO_VERSION.tar.gz" \
  "$(brew info --json=v2 lzo | python3 -c 'import json, sys; print(json.load(sys.stdin)["formulae"][0]["urls"]["stable"]["checksum"])')"
cp "$ROOT/scripts/build_openvpn.sh" "$SOURCES/build_openvpn.sh"

TEXTS="$(mktemp -d)"
trap 'rm -rf "$TEXTS"' EXIT
tar -xzf "$SOURCES/openvpn-$OPENVPN_VERSION.tar.gz" -C "$TEXTS" --strip-components 1 \
  "openvpn-$OPENVPN_VERSION/COPYING" "openvpn-$OPENVPN_VERSION/COPYRIGHT.GPL"
{
  printf 'Open-source parts of Warren for macOS\n\nWarren.app/Contents/Resources/vpn/openvpn is OpenVPN %s, built by\n' "$OPENVPN_VERSION"
  printf 'scripts/build_openvpn.sh with these libraries linked into it:\n\n'
  printf '  %-16s %-14s source: %s\n' "OpenVPN $OPENVPN_VERSION" GPL-2.0 "$SITE/openvpn-$OPENVPN_VERSION.tar.gz" \
    "LZO $LZO_VERSION" GPL-2.0 "$SITE/lzo-$LZO_VERSION.tar.gz" \
    "OpenSSL $OPENSSL_VERSION" Apache-2.0 "$OPENSSL_URL" "LZ4 $LZ4_VERSION" BSD-2-Clause "$LZ4_URL"
  printf '\nOpenVPN was not changed. The build script is at %s/build_openvpn.sh.\nThe license texts follow.\n' "$SITE"
  for SECTION in "OpenVPN: COPYING|$TEXTS/COPYING" "OpenVPN: COPYRIGHT.GPL (GNU General Public License version 2)|$TEXTS/COPYRIGHT.GPL" \
    "LZO: COPYING|$BREW/opt/lzo/COPYING" "OpenSSL: LICENSE.txt|$BREW/opt/openssl@3/LICENSE.txt" "LZ4: LICENSE|$BREW/opt/lz4/LICENSE"; do
    printf '\n\n==== %s ====\n\n' "${SECTION%%|*}"
    cat "${SECTION#*|}"
  done
} >"$OUT/LICENSES.txt"
cp "$OUT/LICENSES.txt" "$SOURCES/openvpn-licenses.txt"
cat >"$OUT/notices.json" <<END
[
  {"name": "OpenVPN", "version": "$OPENVPN_VERSION", "license": "GPL-2.0", "source": "/sources/openvpn-$OPENVPN_VERSION.tar.gz"},
  {"name": "LZO", "version": "$LZO_VERSION", "license": "GPL-2.0", "source": "/sources/lzo-$LZO_VERSION.tar.gz"},
  {"name": "OpenSSL", "version": "$OPENSSL_VERSION", "license": "Apache-2.0", "source": "$OPENSSL_URL"},
  {"name": "LZ4", "version": "$LZ4_VERSION", "license": "BSD-2-Clause", "source": "$LZ4_URL"}
]
END
echo "made $OUT/LICENSES.txt, $OUT/notices.json and $SOURCES/"
