#!/bin/bash
# Starts the test VPN server (see Containerfile). It makes new keys at each start, and writes the
# two client profiles to /out/test-a.ovpn and /out/test-b.ovpn:
#   Test-A: udp 1194, tunnel 10.8.0.0/24, route 10.108.0.0/24, name server 10.8.0.1,
#           host.a.warren.test -> 10.8.0.1
#   Test-B: udp 1195, tunnel 10.9.0.0/24, route 10.109.0.0/24, name server 10.9.0.1,
#           host.b.warren.test -> 10.9.0.1
# The test domains are not public, so a name resolves only when the DNS rule of its tunnel is on.
set -eu
mkdir -p /dev/net /srv/keys /out
[ -c /dev/net/tun ] || mknod /dev/net/tun c 10 200
cd /srv/keys

# Makes a key and a certificate that the test CA signs. Example: certificate server serverAuth
certificate() {
  local name="$1" usage="$2"
  openssl req -newkey rsa:2048 -nodes -keyout "$name.key" -subj "/CN=$name" -out "$name.csr" 2>/dev/null
  printf "keyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=%s\n" "$usage" >"$name.ext"
  openssl x509 -req -in "$name.csr" -CA ca.crt -CAkey ca.key -CAcreateserial -days 2 \
    -extfile "$name.ext" -out "$name.crt" 2>/dev/null
}
openssl req -x509 -newkey rsa:2048 -nodes -keyout ca.key -subj "/CN=Warren Test CA" -days 2 \
  -out ca.crt 2>/dev/null
certificate server serverAuth
certificate client clientAuth

ADDRESS="$(ip -4 route get 1.1.1.1 | awk '{for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1)}')"
# A company server sends the routes of its private network. The helper needs at least one route:
# without routes, OpenVPN gives no route_vpn_gateway to the helper's hook.
for SERVER in "a 1194 10.8.0 10.108.0" "b 1195 10.9.0 10.109.0"; do
  read -r NAME PORT NET ROUTE <<<"$SERVER"
  cat >"/srv/$NAME.conf" <<EOF
port $PORT
proto udp
dev tun-$NAME
topology subnet
server $NET.0 255.255.255.0
ca /srv/keys/ca.crt
cert /srv/keys/server.crt
key /srv/keys/server.key
dh none
push "dhcp-option DNS $NET.1"
push "route $ROUTE.0 255.255.255.0"
keepalive 5 30
verb 3
EOF
  {
    printf "client\ndev tun\nproto udp\nremote %s %s\nnobind\nremote-cert-tls server\nverb 3\n" "$ADDRESS" "$PORT"
    printf "<ca>\n%s\n</ca>\n" "$(cat ca.crt)"
    printf "<cert>\n%s\n</cert>\n" "$(cat client.crt)"
    printf "<key>\n%s\n</key>\n" "$(cat client.key)"
  } >"/out/test-$NAME.ovpn"
  openvpn --config "/srv/$NAME.conf" --daemon "server-$NAME" --log "/srv/$NAME.log"
done

# The name server answers only on the tunnel addresses, and only for the test domains.
exec dnsmasq --keep-in-foreground --no-resolv --no-hosts --bind-dynamic \
  --listen-address=10.8.0.1 --listen-address=10.9.0.1 \
  --address=/a.warren.test/10.8.0.1 --address=/b.warren.test/10.9.0.1 --log-queries
