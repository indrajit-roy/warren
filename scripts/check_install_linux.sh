#!/bin/bash
# Checks the Linux packages in dist/ on fresh systems (Apple containers with systemd, macOS only) with the install
# command from a local copy of the site: install, install again (the update path), the helper with OpenVPN, removal.
# Debian 13 first must refuse to install while systemd-resolved is off. --tunnel also connects real tunnels (a kernel
# with tun, the test VPN server). --live uses https://warren.naru.fyi. systemd 262 (Fedora 45) does not start under
# Rosetta, so there the checks run without it. Example: bash scripts/check_install_linux.sh [--tunnel] [--live] [debian-13 ...]
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' apps/desktop/src-tauri/tauri.conf.json)"
DEB="dist/Warren-$VERSION-linux-amd64.deb" RPM="dist/Warren-$VERSION-linux-x86_64.rpm"
for FILE in "$DEB" "$RPM"; do [ -f "$FILE" ] || { echo "no $FILE; run vp run app:package:linux"; exit 1; }; done
PORT=8799 TUNNEL="" LIVE="" SITE_PID="" NO_INIT_SYSTEMS=" fedora-45 "
for _ in 1 2; do case "${1:-}" in --tunnel) TUNNEL=yes && shift ;; --live) LIVE=yes && shift ;; esac; done
SYSTEMS=("$@")
[ ${#SYSTEMS[@]} -gt 0 ] || SYSTEMS=(ubuntu-24.04 ubuntu-26.04 debian-13 fedora-43 fedora-45)
WORK="$(mktemp -d)"

remove() { container rm -f "$1" >/dev/null 2>&1 || true; }
# Keeps the exit code of the script. The wait stops bash printing "Terminated"; wrangler's child (workerd) needs its own kill.
clean_up() {
  local status=$?
  [ -z "$SITE_PID" ] || { kill "$SITE_PID"; wait "$SITE_PID"; } 2>/dev/null || true
  lsof -ti "tcp:$PORT" -sTCP:LISTEN | xargs kill 2>/dev/null || true
  for NAME in "${SYSTEMS[@]}" server; do remove "warren-check-$NAME"; done
  rm -rf "$WORK"
  exit "$status"
}
trap clean_up EXIT
if lsof -ti "tcp:$PORT" -sTCP:LISTEN >/dev/null; then echo "port $PORT is in use"; exit 1; fi
wrangler() { (cd apps/web && node_modules/.bin/wrangler "$@"); }
quiet() { "$@" >"$WORK/build.log" 2>&1 || { cat "$WORK/build.log"; exit 1; }; } # Shows the output only on failure.
wait_ok() { for _ in $(seq 1 60); do "$@" >/dev/null 2>&1 && return; sleep 1; done; return 1; } # Up to 60 s.
as_root() { container exec "$BOX" bash -c "$1"; }

if [ -n "$LIVE" ]; then
  echo "== https://warren.naru.fyi" # The live site must give the packages of this version, or the check proves nothing new.
  curl -fsS https://warren.naru.fyi/latest.json | python3 -c 'import json, sys; latest = json.load(sys.stdin)
old = [key for key in ("linux", "linuxRpm") if latest.get(key, {}).get("version") != sys.argv[1]]
sys.exit(f"the site has no {sys.argv[1]} for {old}; run scripts/publish.sh" if old else None)' "$VERSION"
else
  echo "== local site with $DEB and $RPM"
  pnpm --silent --filter @warren/web run build >/dev/null
  entry() {
    printf '{"version": "%s", "file": "%s", "size": %s, "sha256": "%s", "published": "2026-01-01T00:00:00Z"}' \
      "$VERSION" "$(basename "$1")" "$(stat -f %z "$1")" "$(shasum -a 256 "$1" | cut -d' ' -f1)"
  }
  printf '{"linux": %s, "linuxRpm": %s}' "$(entry "$DEB")" "$(entry "$RPM")" >"$WORK/latest.json"
  put() { wrangler r2 object put "warren-releases/$1" --local --persist-to "$WORK/state" --file "$2" "${@:3}" >/dev/null; }
  for FILE in "$DEB" "$RPM"; do put "releases/$VERSION/$(basename "$FILE")" "$ROOT/$FILE"; done
  put latest.json "$WORK/latest.json" --content-type application/json
  wrangler dev --ip 0.0.0.0 --port "$PORT" --persist-to "$WORK/state" >"$WORK/site.log" 2>&1 &
  SITE_PID=$!
  wait_ok curl -fsS "http://localhost:$PORT/latest.json" || { cat "$WORK/site.log"; exit 1; }
fi

KERNEL_OPTIONS=()
if [ -n "$TUNNEL" ]; then
  echo "== test VPN server"
  KERNEL_OPTIONS=(--kernel "$(bash packaging/linux/test/build_tun_kernel.sh | tail -1)" --cap-add CAP_NET_ADMIN)
  quiet container build -t warren-check-server:1 packaging/linux/test/server
  remove warren-check-server
  container run -d --name warren-check-server "${KERNEL_OPTIONS[@]}" warren-check-server:1 >/dev/null
  wait_ok container exec warren-check-server test -f /out/test-b.ovpn || true # The check below says why.
  for NAME in a b; do container exec warren-check-server cat "/out/test-$NAME.ovpn" >"$WORK/test-$NAME.ovpn"; done
  grep -q "^remote " "$WORK/test-b.ovpn" || { echo "the test VPN server did not start"; exit 1; }
fi

# Runs the install command as the user, as a teammate pastes it.
install_command() { container exec -u mate -e WARREN_BASE="$BASE" "$BOX" bash -c "$FETCH $BASE | sh"; }
# As on a desktop, points /etc/resolv.conf to the systemd-resolved stub, with upstream DNS server $1 (default: the
# container's own). Without systemd, systemd-resolved runs as a plain process. Example: setup_resolved "$GATEWAY"
setup_resolved() {
  as_root "UPSTREAM='${1:-}' NO_INIT='$no_init'"'
    [ -f /usr/lib/systemd/systemd-resolved ] || exit 0
    mkdir -p /etc/systemd/resolved.conf.d
    printf "[Resolve]\nDNS=%s\n" "${UPSTREAM:-$(sed -n "s/^nameserver //p" /etc/resolv.conf | head -1)}" >/etc/systemd/resolved.conf.d/upstream.conf
    if [ -z "$NO_INIT" ]; then
      systemctl enable --now systemd-resolved >/dev/null 2>&1; systemctl restart systemd-resolved
    else
      mkdir -p /run/systemd/resolve && chown systemd-resolve: /run/systemd/resolve
      setsid /usr/lib/systemd/systemd-resolved >/dev/null 2>&1 </dev/null &
      sleep 2
      install -m 755 /check/systemctl_no_init.sh /usr/local/bin/systemctl
    fi
    ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf'
}

# Checks one system, and gives a failure code at the first check that fails.
check_system() {
  local first_process=/sbin/init no_init="" resolved=systemd-resolved socket_on="systemctl is-active --quiet warren-vpnd.socket"
  local uninstall="DEBIAN_FRONTEND=noninteractive apt-get remove -y -q warren"
  FETCH="curl -fsSL"
  case "$SYSTEM" in
    ubuntu-24.04) FETCH="wget -qO-" ;; # Ubuntu Desktop 24.04 has wget, so it checks the wget path.
    ubuntu-*) ;;
    fedora-*) uninstall="dnf remove -y -q warren" ;;
    debian-*) resolved="" ;; # Debian does not use systemd-resolved from the start.
    *) echo "no test system named $SYSTEM"; exit 1 ;;
  esac
  quiet container build --arch amd64 --build-arg BASE="docker.io/library/${SYSTEM%%-*}:${SYSTEM#*-}" \
    --build-arg FETCH="${FETCH%% *}" --build-arg RESOLVED="$resolved" -t "warren-fresh:$SYSTEM" packaging/linux/test
  if [[ "$NO_INIT_SYSTEMS" == *" $SYSTEM "* ]]; then
    first_process="sleep infinity" no_init="--no-init" socket_on="test -L /etc/systemd/system/sockets.target.wants/warren-vpnd.socket"
    echo "-- (systemd cannot start here under Rosetta: the checks run without it)"
  fi
  remove "$BOX"
  # systemd mounts its own file systems (CAP_SYS_ADMIN). first_process is a command with its arguments.
  # shellcheck disable=SC2086
  container run -d --name "$BOX" --arch amd64 --rosetta --cap-add CAP_SYS_ADMIN \
    ${KERNEL_OPTIONS[@]+"${KERNEL_OPTIONS[@]}"} --tmpfs /run --tmpfs /run/lock \
    -v "$ROOT/packaging/linux/test:/check:ro" -v "$ROOT/scripts:/scripts:ro" \
    "warren-fresh:$SYSTEM" $first_process >/dev/null 2>&1
  [ -n "$no_init" ] || as_root 'systemctl is-system-running --wait >/dev/null 2>&1 || true'
  setup_resolved
  # The Mac is the gateway of the container network. It runs the local site and answers DNS.
  GATEWAY="$(container exec "$BOX" sh -c "ip route | awk '/^default/ {print \$3; exit}'")"
  BASE="http://$GATEWAY:$PORT"
  [ -z "$LIVE" ] || BASE=https://warren.naru.fyi

  if [ "$SYSTEM" = debian-13 ]; then
    echo "-- install without systemd-resolved (must stop and say how to turn it on)"
    if install_command >"$WORK/out" 2>&1; then cat "$WORK/out"; echo "FAILED: the install went on without systemd-resolved"; return 1; fi
    cat "$WORK/out"
    grep -q "systemd-resolved" "$WORK/out" || return 1
    # The commands from the message (a fresh container has empty apt lists), then the DNS server NetworkManager gives.
    as_root "apt-get update -q >/dev/null && DEBIAN_FRONTEND=noninteractive apt-get install -y -q systemd-resolved >/dev/null"
    setup_resolved "$GATEWAY"
  fi

  # Files of Warren 0.1, which installed the helper outside of the package. The package must remove them.
  as_root 'mkdir -p /usr/local/libexec && touch /usr/local/libexec/warren-vpnd /etc/systemd/system/warren-vpnd.socket'
  echo "-- install"
  install_command || return 1
  echo "-- checks"
  as_root "python3 /check/check_installed.py $no_init" || return 1
  echo "-- install again (the update path)"
  install_command >"$WORK/out" 2>&1 || { cat "$WORK/out"; return 1; }
  as_root "$socket_on" || { echo "FAILED: the socket is off after the update"; return 1; }
  echo "ok: install again works, and the socket is on"
  if [ -n "$TUNNEL" ] && [ -n "$no_init" ]; then
    echo "-- tunnels: SKIPPED, the tunnel check needs systemd, which cannot start on this test system"
  elif [ -n "$TUNNEL" ]; then
    echo "-- tunnels with the test domains"
    for NAME in a b; do container exec -i "$BOX" sh -c "cat >/root/test-$NAME.ovpn" <"$WORK/test-$NAME.ovpn"; done
    as_root 'mkdir -p /dev/net && { [ -c /dev/net/tun ] || mknod /dev/net/tun c 10 200; }
      python3 /scripts/check_vpn_helper.py --profile Test-A /root/test-a.ovpn a.warren.test host.a.warren.test \
        --profile Test-B /root/test-b.ovpn b.warren.test host.b.warren.test' || return 1
  fi
  echo "-- removal"
  as_root "$uninstall >/dev/null"
  as_root "python3 /check/check_installed.py --removed $no_init"
}

FAILED=()
for SYSTEM in "${SYSTEMS[@]}"; do
  printf '\n== %s\n' "$SYSTEM"
  BOX="warren-check-$SYSTEM"
  check_system || FAILED+=("$SYSTEM")
  remove "$BOX" # A test system with WebKitGTK takes about 1 GB of disk.
done
echo
if [ ${#FAILED[@]} -gt 0 ]; then echo "FAILED on: ${FAILED[*]}"; exit 1; fi
echo "All systems passed: ${SYSTEMS[*]}"
