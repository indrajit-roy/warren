#!/bin/bash
# Checks the Linux packages in dist/ the way a teammate gets them: on fresh systems, with the
# install command, from a local copy of https://warren.naru.fyi (the Worker and R2, run by
# wrangler dev). Each system is an Apple container (macOS only) in which systemd runs as on a
# real computer.
#
# For each system it checks the install, an install again (the update path), the helper with
# OpenVPN, and the removal. Debian 13 first shows that the install stops when systemd-resolved is
# off, then turns it on as the message says.
#
# With --tunnel, each system also connects real tunnels: the test systems run on a kernel with tun
# (packaging/linux/test/build_tun_kernel.sh), a second container runs two OpenVPN servers and a name
# server (packaging/linux/test/server), and scripts/check_vpn_helper.py checks the DNS rules of the
# test domains with real lookups, the reconnects, a killed OpenVPN, a killed helper and the idle
# exit. With --live, the install command gets the packages from https://warren.naru.fyi (after
# scripts/publish.sh) in place of the local site. Without --tunnel, the default kernel has no tun device, and the checks stop before a
# tunnel comes up.
#
# systemd 262 (Fedora 45) does not start under Rosetta ("Failed to pin executor binary"). On those
# systems (NO_INIT_SYSTEMS), the container runs without systemd as the first process:
# systemd-resolved runs as a plain process, the package scripts enable the socket on disk only, and
# the checks start the helper by hand. The rest of the checks is the same. The tunnel check needs
# systemd, so these systems skip it.
#
# Example: bash scripts/check_install_linux.sh                    all systems
#          bash scripts/check_install_linux.sh fedora-45 debian-13
#          bash scripts/check_install_linux.sh --tunnel debian-13  also with real tunnels
#          bash scripts/check_install_linux.sh --live              the published site
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' apps/desktop/src-tauri/tauri.conf.json)"
DEB="dist/Warren-$VERSION-linux-amd64.deb"
RPM="dist/Warren-$VERSION-linux-x86_64.rpm"
for FILE in "$DEB" "$RPM"; do
  [ -f "$FILE" ] || { echo "no $FILE; run vp run app:package:linux"; exit 1; }
done
PORT=8799
TUNNEL=""
LIVE=""
while [ "${1:-}" = "--tunnel" ] || [ "${1:-}" = "--live" ]; do
  if [ "$1" = "--tunnel" ]; then TUNNEL=yes; else LIVE=yes; fi
  shift
done
SYSTEMS=("$@")
NO_INIT_SYSTEMS=" fedora-45 "
[ ${#SYSTEMS[@]} -gt 0 ] || SYSTEMS=(ubuntu-24.04 ubuntu-26.04 debian-13 fedora-43 fedora-45)

WORK="$(mktemp -d)"
SITE_PID=""
# Stops the local site and the test systems.
clean_up() {
  # The script keeps its own exit code: the stopped site must not change it.
  local status=$?
  # The wait stops bash from printing "Terminated" for the stopped site.
  [ -z "$SITE_PID" ] || { kill "$SITE_PID"; wait "$SITE_PID"; } 2>/dev/null || true
  # wrangler runs the site in a child process (workerd), which a kill of wrangler leaves running.
  lsof -ti "tcp:$PORT" -sTCP:LISTEN | xargs kill 2>/dev/null || true
  for SYSTEM in "${SYSTEMS[@]}"; do container rm -f "warren-check-$SYSTEM" >/dev/null 2>&1 || true; done
  container rm -f warren-check-server >/dev/null 2>&1 || true
  rm -rf "$WORK"
  exit "$status"
}
trap clean_up EXIT
if lsof -ti "tcp:$PORT" -sTCP:LISTEN >/dev/null; then echo "port $PORT is in use"; exit 1; fi

# Runs wrangler of the site package with its local copy of R2 in $WORK.
wrangler() {
  (cd apps/web && node_modules/.bin/wrangler "$@")
}

if [ -n "$LIVE" ]; then
  echo "== https://warren.naru.fyi"
  # The live site must give the packages of this version, or the check proves nothing new.
  curl -fsS https://warren.naru.fyi/latest.json | python3 -c '
import json, sys
latest, version = json.load(sys.stdin), sys.argv[1]
for key in ("linux", "linuxRpm"):
    found = latest.get(key, {}).get("version")
    if found != version: sys.exit(f"the site has {key} {found}, not {version}; run scripts/publish.sh")
' "$VERSION"
else
echo "== local site with $DEB and $RPM"
pnpm --silent --filter @warren/web run build >/dev/null
python3 - "$WORK/latest.json" "$VERSION" "$DEB" "$RPM" <<'PYEOF'
import hashlib, json, os, sys
path, version, deb, rpm = sys.argv[1:]
latest = {}
for key, file in (("linux", deb), ("linuxRpm", rpm)):
    data = open(file, "rb").read()
    latest[key] = {"version": version, "file": os.path.basename(file), "size": len(data),
                   "sha256": hashlib.sha256(data).hexdigest(), "published": "2026-01-01T00:00:00Z"}
json.dump(latest, open(path, "w"))
PYEOF
for FILE in "$DEB" "$RPM"; do
  wrangler r2 object put "warren-releases/releases/$VERSION/$(basename "$FILE")" --local \
    --persist-to "$WORK/state" --file "$ROOT/$FILE" >/dev/null
done
wrangler r2 object put warren-releases/latest.json --local --persist-to "$WORK/state" \
  --file "$WORK/latest.json" --content-type application/json >/dev/null
wrangler dev --ip 0.0.0.0 --port "$PORT" --persist-to "$WORK/state" >"$WORK/site.log" 2>&1 &
SITE_PID=$!
for _ in $(seq 1 60); do
  curl -fsS "http://localhost:$PORT/latest.json" >/dev/null 2>&1 && break
  sleep 1
done
curl -fsS "http://localhost:$PORT/latest.json" >/dev/null || { cat "$WORK/site.log"; exit 1; }
fi

# With --tunnel: the kernel with tun, and the test VPN server with its two client profiles.
KERNEL_OPTIONS=()
if [ -n "$TUNNEL" ]; then
  echo "== test VPN server"
  KERNEL="$(bash packaging/linux/test/build_tun_kernel.sh | tail -1)"
  KERNEL_OPTIONS=(--kernel "$KERNEL" --cap-add CAP_NET_ADMIN)
  container build -t warren-check-server:1 packaging/linux/test/server >"$WORK/build.log" 2>&1 ||
    { cat "$WORK/build.log"; exit 1; }
  container rm -f warren-check-server >/dev/null 2>&1 || true
  container run -d --name warren-check-server "${KERNEL_OPTIONS[@]}" warren-check-server:1 >/dev/null
  for _ in $(seq 1 60); do
    container exec warren-check-server test -f /out/test-b.ovpn 2>/dev/null && break
    sleep 1
  done
  for NAME in a b; do
    container exec warren-check-server cat "/out/test-$NAME.ovpn" >"$WORK/test-$NAME.ovpn"
  done
  grep -q "^remote " "$WORK/test-b.ovpn" || { echo "the test VPN server did not start"; exit 1; }
fi

# Builds the test system image of one system name, for example "debian-13".
image_for() {
  local name="$1" base fetch=curl resolved=systemd-resolved
  case "$name" in
    ubuntu-*) base="docker.io/library/ubuntu:${name#ubuntu-}" ;;
    debian-*) base="docker.io/library/debian:${name#debian-}"; resolved="" ;;
    fedora-*) base="docker.io/library/fedora:${name#fedora-}" ;;
    *) echo "no test system named $name"; exit 1 ;;
  esac
  # Ubuntu Desktop 24.04 has wget, so that system checks the wget path of the install command.
  [ "$name" = ubuntu-24.04 ] && fetch=wget
  container build --arch amd64 --build-arg BASE="$base" --build-arg FETCH="$fetch" \
    --build-arg RESOLVED="$resolved" -t "warren-fresh:$name" packaging/linux/test >"$WORK/build.log" 2>&1 ||
    { cat "$WORK/build.log"; exit 1; }
}

# Runs a shell command as root in the test system.
as_root() {
  container exec "$BOX" bash -c "$1"
}

# Runs the install command as the user, as a teammate pastes it.
install_command() {
  local fetch="curl -fsSL"
  [ "$SYSTEM" = ubuntu-24.04 ] && fetch="wget -qO-"
  container exec -u mate -e WARREN_BASE="$BASE" "$BOX" bash -c "$fetch $BASE | sh"
}

# Connects the two test profiles through the installed helper, as root, and checks the DNS rules
# with real lookups (scripts/check_vpn_helper.py). Needs --tunnel.
check_tunnels() {
  for NAME in a b; do
    container exec -i "$BOX" sh -c "cat >/root/test-$NAME.ovpn" <"$WORK/test-$NAME.ovpn"
  done
  as_root 'mkdir -p /dev/net && { [ -c /dev/net/tun ] || mknod /dev/net/tun c 10 200; }'
  as_root 'python3 /scripts/check_vpn_helper.py \
    --profile Test-A /root/test-a.ovpn a.warren.test host.a.warren.test \
    --profile Test-B /root/test-b.ovpn b.warren.test host.b.warren.test'
}

# Checks one system. It gives a failure code at the first check that fails.
check_system() {
  local first_process=/sbin/init check_options=""
  if [[ "$NO_INIT_SYSTEMS" == *" $SYSTEM "* ]]; then
    first_process="sleep infinity"
    check_options="--no-init"
    echo "-- (systemd cannot start here under Rosetta: the checks run without it)"
  fi
  container rm -f "$BOX" >/dev/null 2>&1 || true
  # systemd needs to mount its own file systems, which takes CAP_SYS_ADMIN.
  # shellcheck disable=SC2086 # first_process is a command with its arguments.
  container run -d --name "$BOX" --arch amd64 --rosetta --cap-add CAP_SYS_ADMIN \
    ${KERNEL_OPTIONS[@]+"${KERNEL_OPTIONS[@]}"} --tmpfs /run --tmpfs /run/lock \
    -v "$ROOT/packaging/linux/test:/check:ro" -v "$ROOT/scripts:/scripts:ro" \
    "warren-fresh:$SYSTEM" $first_process >/dev/null 2>&1
  # The container gives a plain /etc/resolv.conf. On a desktop with systemd-resolved, the file
  # points to its stub, so the test system does the same with the container's DNS server.
  if [ -z "$check_options" ]; then
    as_root 'systemctl is-system-running --wait >/dev/null 2>&1 || true'
    as_root 'if [ -f /usr/lib/systemd/systemd-resolved ]; then
        up="$(sed -n "s/^nameserver //p" /etc/resolv.conf | head -1)"
        mkdir -p /etc/systemd/resolved.conf.d
        printf "[Resolve]\nDNS=%s\n" "$up" >/etc/systemd/resolved.conf.d/upstream.conf
        systemctl enable --now systemd-resolved >/dev/null 2>&1; systemctl restart systemd-resolved
        ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
      fi'
  else
    as_root 'up="$(sed -n "s/^nameserver //p" /etc/resolv.conf | head -1)"
      mkdir -p /etc/systemd/resolved.conf.d /run/systemd/resolve
      printf "[Resolve]\nDNS=%s\n" "$up" >/etc/systemd/resolved.conf.d/upstream.conf
      chown systemd-resolve: /run/systemd/resolve
      setsid /usr/lib/systemd/systemd-resolved >/dev/null 2>&1 </dev/null &
      sleep 2
      ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
      install -m 755 /check/systemctl_no_init.sh /usr/local/bin/systemctl'
  fi
  # The Mac is the gateway of the container network. It runs the local site and answers DNS.
  GATEWAY="$(container exec "$BOX" sh -c "ip route | awk '/^default/ {print \$3; exit}'")"
  BASE="http://$GATEWAY:$PORT"
  [ -z "$LIVE" ] || BASE=https://warren.naru.fyi

  if [ "$SYSTEM" = debian-13 ]; then
    echo "-- install without systemd-resolved (must stop and say how to turn it on)"
    if install_command >"$WORK/out" 2>&1; then
      cat "$WORK/out"; echo "FAILED: the install went on without systemd-resolved"; return 1
    fi
    cat "$WORK/out"
    grep -q "systemd-resolved" "$WORK/out" || { return 1; }
    # The commands from the message. The apt lists of a fresh container are empty.
    as_root 'apt-get update -q >/dev/null && DEBIAN_FRONTEND=noninteractive apt-get install -y -q systemd-resolved >/dev/null
      systemctl enable --now systemd-resolved
      ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf'
    # A Debian desktop gets the DNS server from NetworkManager; the container has none.
    as_root "mkdir -p /etc/systemd/resolved.conf.d
      printf '[Resolve]\nDNS=$GATEWAY\n' >/etc/systemd/resolved.conf.d/upstream.conf
      systemctl restart systemd-resolved"
  fi

  # Files of Warren 0.1, which installed the helper outside of the package. The package must remove them.
  as_root 'mkdir -p /usr/local/libexec && touch /usr/local/libexec/warren-vpnd /etc/systemd/system/warren-vpnd.socket'

  echo "-- install"
  if ! install_command; then return 1; fi
  echo "-- checks"
  if ! as_root "python3 /check/check_installed.py $check_options"; then return 1; fi
  echo "-- install again (the update path)"
  if ! install_command >"$WORK/out" 2>&1; then cat "$WORK/out"; return 1; fi
  if ! as_root "if [ -n '$check_options' ]; then test -L /etc/systemd/system/sockets.target.wants/warren-vpnd.socket
      else systemctl is-active --quiet warren-vpnd.socket; fi"; then
    echo "FAILED: the socket is off after the update"; return 1
  fi
  echo "ok: install again works, and the socket is on"
  if [ -n "$TUNNEL" ]; then
    echo "-- tunnels with the test domains"
    if [ -n "$check_options" ]; then
      echo "SKIPPED: the tunnel check needs systemd, which cannot start on this test system"
    else
      check_tunnels || return 1
    fi
  fi
  echo "-- removal"
  case "$SYSTEM" in
    fedora-*) as_root 'dnf remove -y -q warren >/dev/null' ;;
    *) as_root 'DEBIAN_FRONTEND=noninteractive apt-get remove -y -q warren >/dev/null' ;;
  esac
  as_root "python3 /check/check_installed.py --removed $check_options"
}

FAILED=()
for SYSTEM in "${SYSTEMS[@]}"; do
  echo
  echo "== $SYSTEM"
  BOX="warren-check-$SYSTEM"
  image_for "$SYSTEM"
  check_system || FAILED+=("$SYSTEM")
  # A test system with WebKitGTK takes about 1 GB of disk.
  container rm -f "$BOX" >/dev/null 2>&1 || true
done

echo
if [ ${#FAILED[@]} -gt 0 ]; then
  echo "FAILED on: ${FAILED[*]}"
  exit 1
fi
echo "All systems passed: ${SYSTEMS[*]}"
