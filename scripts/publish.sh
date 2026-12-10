#!/bin/bash
# Publishes the packages in dist/ on https://warren.naru.fyi: uploads them to the R2 bucket (releases/<version>/; with
# the macOS zip also the OpenVPN sources and licenses), writes latest.json, deploys apps/web, and prints a Slack post.
# A system with no package in dist/ keeps its last published one. Needs CLOUDFLARE_API_TOKEN or a wrangler login.
# Example: vp run app:publish   (after vp run app:package and vp run app:package:linux)
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
SITE="https://warren.naru.fyi" BUCKET="warren-releases" NOTICES="vendor/openvpn/notices.json" WORK="$(mktemp -d)"
VERSION="$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' apps/desktop/src-tauri/tauri.conf.json)"
MAC="dist/Warren-$VERSION-mac-arm64.zip" LINUX="dist/Warren-$VERSION-linux-amd64.deb" LINUX_RPM="dist/Warren-$VERSION-linux-x86_64.rpm"
trap 'rm -rf "$WORK"' EXIT
[ -f "$MAC" ] || [ -f "$LINUX" ] || [ -f "$LINUX_RPM" ] || { echo "no package for $VERSION in dist/; run vp run app:package"; exit 1; }
[ ! -f "$MAC" ] || [ -f "$NOTICES" ] || { echo "no $NOTICES; run scripts/openvpn_notices.sh"; exit 1; }
wrangler() { pnpm --silent --filter @warren/web exec wrangler "$@"; }
# Uploads one file to the bucket. Example: put "$ROOT/dist/x.zip" releases/0.1.0/x.zip application/zip "max-age=60"
put() {
  echo "upload $2"
  wrangler r2 object put "$BUCKET/$2" --remote --file "$1" --content-type "$3" --cache-control "$4" >/dev/null
}
# The first release makes the bucket (R2 must be on for the Cloudflare account). Before it, latest.json is empty.
wrangler r2 bucket info "$BUCKET" >/dev/null 2>&1 || wrangler r2 bucket create "$BUCKET"
wrangler r2 object get "$BUCKET/latest.json" --remote --file "$WORK/latest.json" >/dev/null 2>&1 || echo "{}" >"$WORK/latest.json"

# A published version must not change: browsers and Cloudflare keep its files for a year.
python3 - "$WORK/latest.json" "$VERSION" "$NOTICES" "$MAC" "$LINUX" "$LINUX_RPM" <<'PYEOF'
import datetime, hashlib, json, os, sys
latest_path, version, notices, mac, linux, linux_rpm = sys.argv[1:]
latest = json.load(open(latest_path))
now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
for system, path in (("mac", mac), ("linux", linux), ("linuxRpm", linux_rpm)):
    if os.path.isfile(path):
        data = open(path, "rb").read()
        sha256, published = hashlib.sha256(data).hexdigest(), latest.get(system)
        if published and published["version"] == version and published["sha256"] != sha256:
            sys.exit(f"{system} {version} is already published with other content. Raise the version in tauri.conf.json.")
        latest[system] = {"version": version, "file": os.path.basename(path), "size": len(data), "sha256": sha256, "published": now}
if os.path.isfile(mac):
    latest.update(notices=json.load(open(notices)), licenses="/sources/openvpn-licenses.txt")
json.dump(latest, open(latest_path, "w"), indent=2)
PYEOF

for FILE_TYPE in "$MAC:application/zip" "$LINUX:application/vnd.debian.binary-package" "$LINUX_RPM:application/x-rpm"; do
  FILE="${FILE_TYPE%%:*}"
  [ ! -f "$FILE" ] || put "$ROOT/$FILE" "releases/$VERSION/$(basename "$FILE")" "${FILE_TYPE#*:}" "public, max-age=31536000, immutable"
done
if [ -f "$MAC" ]; then
  for SOURCE in vendor/openvpn/sources/*; do
    TYPE="text/plain; charset=utf-8"
    [[ "$SOURCE" != *.tar.gz ]] || TYPE=application/gzip
    put "$ROOT/$SOURCE" "sources/$(basename "$SOURCE")" "$TYPE" "public, max-age=3600"
  done
fi
put "$WORK/latest.json" latest.json application/json "public, max-age=60"
pnpm --filter @warren/web run deploy

MESSAGE="*Install Warren $VERSION* (Mac with Apple silicon; Ubuntu 24.04+, Debian 13 or Fedora 43+)
Open $SITE, or paste this in Terminal:
\`\`\`
curl -fsSL $SITE | sh
\`\`\`
Then add your Pritunl profile link in Warren. To update later, paste the same line again."
if command -v pbcopy >/dev/null; then printf '%s\n' "$MESSAGE" | pbcopy; fi
printf '\nPublished. Post this in Slack (it is on the clipboard on macOS):\n%s\n%s\n' "$(printf '%.0s-' {1..72})" "$MESSAGE"
