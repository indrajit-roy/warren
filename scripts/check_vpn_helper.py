#!/usr/bin/env python3
"""Checks the installed VPN helper through its socket (macOS only).

It imports profiles, connects them, and checks the DNS rules with real lookups. As root it also
kills OpenVPN and the helper, to check that nothing stays behind.

Example:
  sudo python3 scripts/check_vpn_helper.py \\
    --profile Util-Server ~/vpn/util.ovpn util.example.com host.util.example.com \\
    --profile Staging-Server ~/vpn/staging.ovpn stag.example.com stag.example.com
"""

import argparse
import json
import os
import signal
import socket
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench_memory import footprint_mb

SOCKET_PATH = "/var/run/control-plane-vpn.sock"
IS_ROOT = os.geteuid() == 0


class Helper:
    """One connection to the helper. Example: Helper().request({"cmd": "status"})"""

    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(SOCKET_PATH)
        self.lines = self.socket.makefile("r")

    def request(self, message):
        """Sends one request and gives the next event."""
        self.socket.sendall((json.dumps(message) + "\n").encode())
        return json.loads(self.lines.readline())

    def wait_for(self, profile, kind, seconds=45):
        """Reads events until the profile has the wanted status, and gives its state."""
        deadline = time.time() + seconds
        self.socket.settimeout(seconds)
        state = self.request({"cmd": "status"})
        while time.time() < deadline:
            found = next(p for p in state["profiles"] if p["id"] == profile)
            if found["status"]["kind"] == kind:
                return found
            assert kind == "failed" or found["status"]["kind"] != "failed", found["status"]
            state = json.loads(self.lines.readline())
        raise AssertionError(f"{profile} did not become {kind}")

    def close(self):
        # The socket stays open until the reader made by makefile() is closed too.
        self.lines.close()
        self.socket.close()


def resolves(host):
    """True when the system resolver finds an address for the host."""
    if IS_ROOT:
        subprocess.run(["dscacheutil", "-flushcache"])
        subprocess.run(["killall", "-HUP", "mDNSResponder"], stderr=subprocess.DEVNULL)
        time.sleep(1.5)
    found = subprocess.run(
        ["dscacheutil", "-q", "host", "-a", "name", host], capture_output=True, text=True
    ).stdout
    return "ip_address" in found


def our_dns_rules():
    """Gives the number of DNS settings entries that the helper owns."""
    listing = subprocess.run(
        ["scutil"], input="list State:/Network/Service/control-plane-.*/DNS\n",
        capture_output=True, text=True,
    ).stdout
    return listing.count("control-plane-")


def route_interface(address):
    """Gives the network interface that traffic to the address uses. Example: "utun7"."""
    found = subprocess.run(["route", "-n", "get", address], capture_output=True, text=True).stdout
    return next((line.split()[-1] for line in found.splitlines() if "interface:" in line), "")


def process_ids(pattern):
    """Gives the ids of the processes whose command line matches the pattern."""
    found = subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True).stdout
    return [int(pid) for pid in found.split()]


def main():
    """Runs each check in order and stops at the first one that fails."""
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--profile", nargs=4, action="append", required=True,
        metavar=("NAME", "OVPN_FILE", "DOMAIN", "TEST_HOST"),
    )
    profiles = parser.parse_args().profile
    helper = Helper()

    for name, path, _, _ in profiles:
        with open(os.path.expanduser(path)) as file:
            config = file.read()
        answer = helper.request({"cmd": "import", "name": name, "config": config})
        assert answer["event"] == "state", answer
        bad = helper.request({"cmd": "import", "name": name + "-bad", "config": config + "\nup /bin/sh\n"})
        assert bad["event"] == "error" and "not allowed" in bad["message"], bad
    extra = helper.request({"cmd": "import", "name": profiles[0][0] + "-extra", "config": config})
    assert profiles[0][0] + "-extra" in [profile["id"] for profile in extra["profiles"]], extra
    gone = helper.request({"cmd": "remove", "profile": profiles[0][0] + "-extra"})
    assert profiles[0][0] + "-extra" not in [profile["id"] for profile in gone["profiles"]], gone
    assert helper.request({"cmd": "remove", "profile": "No-Such-Profile"})["event"] == "error"
    bad = helper.request({"cmd": "connect", "profile": profiles[0][0], "domains": ["x.com\nd.add Evil"]})
    assert bad["event"] == "error", bad
    print("import: good profiles saved and one removed; a profile with a script and a bad domain are refused")

    for name, _, domain, host in profiles:
        assert not resolves(host), f"{host} must not resolve before the tunnel is up"
        helper.request({"cmd": "connect", "profile": name, "domains": [domain]})
        state = helper.wait_for(name, "connected")
        assert resolves(host), f"{host} must resolve with only {name} connected"
        print(f"{name} alone: connected, DNS server {state['dns_servers']}, {host} resolves, "
              f"skipped routes: {state['skipped_routes'] or 'none'}")
        helper.request({"cmd": "disconnect", "profile": name})
        helper.wait_for(name, "off")
        assert not resolves(host) and our_dns_rules() == 0
    print("each profile alone: the rule is gone after disconnect")

    for name, _, domain, _ in profiles:
        helper.request({"cmd": "connect", "profile": name, "domains": [domain]})
    for name, _, _, host in profiles:
        helper.wait_for(name, "connected")
        assert resolves(host), host
    assert resolves("example.com")
    print("all profiles together: each test host resolves, and a public name resolves")

    name, _, domain, host = profiles[0]
    helper.request({"cmd": "set_domains", "profile": name, "domains": []})
    assert not resolves(host), "an empty domain list must remove the rule"
    helper.request({"cmd": "set_domains", "profile": name, "domains": ["*." + domain.upper()]})
    assert resolves(host), "the new domain list must apply at once"
    print("set_domains: a change applies to a connected tunnel at once")

    if not IS_ROOT:
        print("SKIPPED (needs root): memory, kill of OpenVPN, kill of the helper")
    else:
        helper_pid = process_ids("PrivilegedHelperTools/dev.controlplane.vpnd$")[0]
        engines = process_ids("ControlPlane/bin/openvpn")
        print(f"memory with {len(engines)} tunnels: helper {footprint_mb(helper_pid):.1f} MiB, "
              + ", ".join(f"openvpn {footprint_mb(pid):.1f} MiB" for pid in engines))

        # OpenVPN reconnects by itself after sleep or a network change. SIGUSR1 is the reconnect
        # that keeps the tunnel interface, and SIGHUP is the one that makes a new interface.
        victim = process_ids(f"CP_PROFILE {name}$")[0]
        dns_server = helper.wait_for(name, "connected")["dns_servers"][0]
        for restart in (signal.SIGUSR1, signal.SIGHUP):
            os.kill(victim, restart)
            time.sleep(15)
            deadline = time.time() + 60
            while time.time() < deadline and not (route_interface(dns_server).startswith("utun") and resolves(host)):
                time.sleep(2)
            assert route_interface(dns_server).startswith("utun"), f"no route to {dns_server} after {restart.name}"
            assert resolves(host), f"{host} must resolve after {restart.name}"
        print(f"OpenVPN reconnect (SIGUSR1, SIGHUP): the routes of {name} are back and {host} resolves")

        os.kill(victim, signal.SIGKILL)
        failed = helper.wait_for(name, "failed")
        assert not resolves(host) and our_dns_rules() == len(profiles) - 1
        print(f"OpenVPN killed: {name} shows failed ({failed['status']['reason'][:60]!r}), its rule is gone")
        helper.request({"cmd": "disconnect", "profile": name})
        helper.wait_for(name, "off")

        helper.close()
        os.kill(helper_pid, signal.SIGKILL)
        time.sleep(1)
        assert our_dns_rules() > 0, "the test expects a rule to be left by the killed helper"
        helper = Helper()
        state = helper.request({"cmd": "status"})
        time.sleep(2)
        assert all(p["status"]["kind"] == "off" for p in state["profiles"]), state
        assert our_dns_rules() == 0 and not process_ids("ControlPlane/bin/openvpn")
        print("helper killed: the new helper removed the old tunnels and DNS rules")

    name, _, domain, _ = profiles[0]
    helper.request({"cmd": "connect", "profile": name, "domains": [domain]})
    helper.wait_for(name, "connected")
    helper.close()
    time.sleep(14)
    assert our_dns_rules() == 0 and not process_ids("ControlPlane/bin/openvpn"), \
        "the helper must stop the tunnels when no client is connected for 10 seconds"
    print("app gone: the helper stopped the tunnels and removed the DNS rules")
    helper = Helper()

    for name, _, _, _ in profiles:
        helper.request({"cmd": "disconnect", "profile": name})
    for name, _, _, _ in profiles:
        helper.wait_for(name, "off")
    helper.close()
    assert our_dns_rules() == 0
    time.sleep(24)
    assert not process_ids("PrivilegedHelperTools/dev.controlplane.vpnd$"), "the idle helper must exit"
    helper = Helper()
    assert helper.request({"cmd": "status"})["event"] == "state"
    print("idle: the helper exits with no tunnel and no client, and launchd starts it again on demand")
    print("ALL CHECKS PASSED")


if __name__ == "__main__":
    main()
