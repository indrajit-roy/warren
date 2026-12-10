#!/bin/bash
# Starts two OpenVPN servers with new keys, and writes their client profiles to /out/test-{a,b}.ovpn:
#   Test-A: udp 1194, tunnel 10.8.0.0/24, route 10.108.0.0/24, host.a.warren.test -> name server 10.8.0.1
#   Test-B: udp 1195, tunnel 10.9.0.0/24, route 10.109.0.0/24, host.b.warren.test -> name server 10.9.0.1
# The test domains are not public, so a name resolves only when the DNS rule of its tunnel is on.
set -eu
mkdir -p /dev/net /srv/keys /out
[ -c /dev/net/tun ] || mknod /dev/net/tun c 10 200
cd /srv/keys
# Makes a key and a certificate that the test CA signs. Example: certificate server serverAuth
certificate() {
  openssl req -newkey rsa:2048 -nodes -keyout "$1.key" -subj "/CN=$1" -out "$1.csr" 2>/dev/null
  printf "keyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=%s\n" "$2" >"$1.ext"
  openssl x509 -req -in "$1.csr" -CA ca.crt -CAkey ca.key -CAcreateserial -days 2 -extfile "$1.ext" -out "$1.crt" 2>/dev/null
}
openssl req -x509 -newkey rsa:2048 -nodes -keyout ca.key -subj "/CN=Warren Test CA" -days 2 -out ca.crt 2>/dev/null
certificate server serverAuth
certificate client clientAuth
ADDRESS="$(ip -4 route get 1.1.1.1 | awk '{for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1)}')"
# The helper needs at least one pushed route: without one, OpenVPN gives its hook no route_vpn_gateway.
for SERVER in "a 1194 10.8.0 10.108.0" "b 1195 10.9.0 10.109.0"; do
  read -r NAME PORT NET ROUTE <<<"$SERVER"
  printf '%s\n' "port $PORT" "proto udp" "dev tun-$NAME" "topology subnet" "server $NET.0 255.255.255.0" \
    "ca /srv/keys/ca.crt" "cert /srv/keys/server.crt" "key /srv/keys/server.key" "dh none" \
    "push \"dhcp-option DNS $NET.1\"" "push \"route $ROUTE.0 255.255.255.0\"" "keepalive 5 30" "verb 3" >"/srv/$NAME.conf"
  printf "client\ndev tun\nproto udp\nremote %s %s\nnobind\nremote-cert-tls server\nverb 3\n<ca>\n%s\n</ca>\n<cert>\n%s\n</cert>\n<key>\n%s\n</key>\n" \
    "$ADDRESS" "$PORT" "$(cat ca.crt)" "$(cat client.crt)" "$(cat client.key)" >"/out/test-$NAME.ovpn"
  openvpn --config "/srv/$NAME.conf" --daemon "server-$NAME" --log "/srv/$NAME.log"
done
# The name server answers only on the tunnel addresses, and only for the test domains.
exec dnsmasq --keep-in-foreground --no-resolv --no-hosts --bind-dynamic --listen-address=10.8.0.1 --listen-address=10.9.0.1 \
  --address=/a.warren.test/10.8.0.1 --address=/b.warren.test/10.9.0.1 --log-queries
