#!/bin/bash
# Publishes the packages in dist/ on https://warren.naru.fyi.
# 1. Uploads each package of this version to the R2 bucket, under releases/<version>/.
# 2. Uploads the OpenVPN sources and license texts (macOS only; see openvpn_notices.sh).
# 3. Writes latest.json. The page and the install command read it.
# 4. Deploys the page and its Worker (apps/web).
# It prints the message to post in Slack.
#
# Make the macOS zip here (vp run app:package), and the Linux .deb and .rpm with
# vp run app:package:linux (an Ubuntu 24.04 container). A system with no package in dist/ keeps its
# last published package.
# Needs a Cloudflare login: CLOUDFLARE_API_TOKEN, or `wrangler login` (pnpm --filter @warren/web exec wrangler login).
# Example: vp run app:publish
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
SITE="https://warren.naru.fyi"
BUCKET="warren-releases"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# Runs wrangler from the site package, with the bucket on Cloudflare (not the local copy).
wrangler() {
  pnpm --silent --filter @warren/web exec wrangler "$@"
}

# Uploads one file to the bucket.
# Example: put "$ROOT/dist/x.zip" releases/0.1.0/x.zip application/zip "public, max-age=31536000, immutable"
put() {
  echo "upload $2"
  wrangler r2 object put "$BUCKET/$2" --remote --file "$1" --content-type "$3" --cache-control "$4" >/dev/null
}

# The first release makes the bucket. R2 must be on for the Cloudflare account.
if ! wrangler r2 bucket info "$BUCKET" >/dev/null 2>&1; then
  wrangler r2 bucket create "$BUCKET"
fi

MAC="dist/Warren-$VERSION-mac-arm64.zip"
LINUX="dist/Warren-$VERSION-linux-amd64.deb"
LINUX_RPM="dist/Warren-$VERSION-linux-x86_64.rpm"
[ -f "$MAC" ] || [ -f "$LINUX" ] || [ -f "$LINUX_RPM" ] ||
  { echo "no package for $VERSION in dist/; run vp run app:package"; exit 1; }

# The current latest.json, or an empty one before the first release.
if ! wrangler r2 object get "$BUCKET/latest.json" --remote --file "$WORK/latest.json" >/dev/null 2>&1; then
  echo "{}" >"$WORK/latest.json"
fi

# A published version must not change: browsers and Cloudflare keep its files for a year.
for SYSTEM_FILE in "mac:$MAC" "linux:$LINUX" "linuxRpm:$LINUX_RPM"; do
  SYSTEM="${SYSTEM_FILE%%:*}"
  FILE="${SYSTEM_FILE#*:}"
  [ -f "$FILE" ] || continue
  python3 - "$WORK/latest.json" "$SYSTEM" "$VERSION" "$FILE" <<'PYEOF'
import hashlib, json, sys
latest, system, version, path = sys.argv[1:]
entry = json.load(open(latest)).get(system)
if entry and entry["version"] == version:
    if entry["sha256"] != hashlib.sha256(open(path, "rb").read()).hexdigest():
        sys.exit(f"{system} {version} is already published with other content. Raise the version in tauri.conf.json.")
PYEOF
done

IMMUTABLE="public, max-age=31536000, immutable"
[ -f "$MAC" ] && put "$ROOT/$MAC" "releases/$VERSION/$(basename "$MAC")" application/zip "$IMMUTABLE"
[ -f "$LINUX" ] && put "$ROOT/$LINUX" "releases/$VERSION/$(basename "$LINUX")" application/vnd.debian.binary-package "$IMMUTABLE"
[ -f "$LINUX_RPM" ] && put "$ROOT/$LINUX_RPM" "releases/$VERSION/$(basename "$LINUX_RPM")" application/x-rpm "$IMMUTABLE"

NOTICES="vendor/openvpn/notices.json"
if [ -f "$MAC" ]; then
  [ -f "$NOTICES" ] || { echo "no $NOTICES; run scripts/openvpn_notices.sh"; exit 1; }
  for SOURCE in vendor/openvpn/sources/*; do
    case "$SOURCE" in
      *.tar.gz) TYPE=application/gzip ;;
      *) TYPE="text/plain; charset=utf-8" ;;
    esac
    put "$ROOT/$SOURCE" "sources/$(basename "$SOURCE")" "$TYPE" "public, max-age=3600"
  done
fi

# Writes the new latest.json: the packages of this version, the notices, and the rest unchanged.
python3 - "$WORK/latest.json" "$VERSION" "$MAC" "$LINUX" "$LINUX_RPM" "$NOTICES" <<'PYEOF'
import datetime, hashlib, json, os, sys
latest_path, version, mac, linux, linux_rpm, notices = sys.argv[1:]
latest = json.load(open(latest_path))
now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
for system, path in (("mac", mac), ("linux", linux), ("linuxRpm", linux_rpm)):
    if os.path.isfile(path):
        data = open(path, "rb").read()
        latest[system] = {
            "version": version,
            "file": os.path.basename(path),
            "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "published": now,
        }
if os.path.isfile(mac):
    latest["notices"] = json.load(open(notices))
    latest["licenses"] = "/sources/openvpn-licenses.txt"
json.dump(latest, open(latest_path, "w"), indent=2)
PYEOF
put "$WORK/latest.json" latest.json application/json "public, max-age=60"

pnpm --filter @warren/web run deploy

MESSAGE="*Install Warren $VERSION* (Mac with Apple silicon; Ubuntu 24.04+, Debian 13 or Fedora 43+)
Open $SITE, or paste this in Terminal:
\`\`\`
curl -fsSL $SITE | sh
\`\`\`
Then add your Pritunl profile link in Warren. To update later, paste the same line again."
if command -v pbcopy >/dev/null; then printf '%s\n' "$MESSAGE" | pbcopy; fi
echo
echo "Published. Post this in Slack (it is on the clipboard on macOS):"
echo "------------------------------------------------------------------------"
printf '%s\n' "$MESSAGE"
