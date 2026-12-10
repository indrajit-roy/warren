#!/usr/bin/env python3
# Checks the installed VPN helper through its socket (macOS and Linux): imports, connects, and the DNS rules with real
# lookups. As root it also kills OpenVPN and the helper, to check that nothing stays behind. Example:
#   sudo python3 scripts/check_vpn_helper.py --profile Util ~/vpn/util.ovpn util.example.com host.util.example.com [--profile ...]
import json, os, signal, socket, time
from _common import HELPER_PATTERN, IS_LINUX, IS_ROOT, OPENVPN_PATTERN, SOCKET_PATH, TUNNEL_PREFIX
from _common import footprint_mb, parse_profiles, pgrep, read_profile, resolves, run, wait_until

class Helper:
    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        self.socket.connect(SOCKET_PATH)
        self.lines = self.socket.makefile("r")

    # Sends one request and gives the next event. Example: helper.cmd("disconnect", profile="Util")
    def cmd(self, name, **fields):
        self.socket.sendall((json.dumps({"cmd": name, **fields}) + "\n").encode())
        return json.loads(self.lines.readline())

    # Reads events until the profile has the status `kind` (or `check(profile)` is true), and gives the profile.
    # A profile that fails during the wait for another status stops the check. An answer can be an older state.
    def wait(self, profile, kind, check=None, seconds=45):
        check = check or (lambda found: found["status"]["kind"] == kind)
        deadline = time.time() + seconds
        self.socket.settimeout(seconds)
        state = self.cmd("status")
        while time.time() < deadline:
            found = next(p for p in state["profiles"] if p["id"] == profile)
            if check(found):
                return found
            assert kind == "failed" or found["status"]["kind"] != "failed", found["status"]
            state = json.loads(self.lines.readline())
        raise AssertionError(f"{profile} did not get {kind}")

    # Connects the profiles (NAME, OVPN_FILE, DOMAIN, TEST_HOST) at once, waits for each, and gives the last one.
    def connect(self, *profiles):
        for name, _, domain, _ in profiles:
            self.cmd("connect", profile=name, domains=[domain])
        return [self.wait(name, "connected") for name, *_ in profiles][-1]

    # Disconnects the profiles at once and waits until each one is off.
    def disconnect(self, *profiles):
        for name, *_ in profiles:
            self.cmd("disconnect", profile=name)
        for name, *_ in profiles:
            self.wait(name, "off")

    def close(self):
        self.lines.close()  # The socket stays open until the reader of makefile() is closed too.
        self.socket.close()

# The number of DNS settings entries that the helper owns.
def our_dns_rules():
    if IS_LINUX:  # One line for each interface, for example "Link 9 (tun0): ~a.example.com".
        lines = run("resolvectl", "domain").splitlines()
        return sum(f"({TUNNEL_PREFIX}" in line and "~" in line.partition("):")[2] for line in lines)
    return run("scutil", input="list State:/Network/Service/warren-.*/DNS\n").count("warren-")

def route_interface(address):
    if IS_LINUX:
        words = run("ip", "route", "get", address).split()
        return words[words.index("dev") + 1] if "dev" in words else ""
    return next((line.split()[-1] for line in run("route", "-n", "get", address).splitlines() if "interface:" in line), "")

# As root: the memory, OpenVPN reconnects, a killed OpenVPN and a killed helper. Gives a new Helper.
def check_kills(helper, profiles):
    name, _, _, host = profiles[0]
    helper_pid, engines = pgrep(HELPER_PATTERN)[0], pgrep(OPENVPN_PATTERN)
    print(f"memory with {len(engines)} tunnels: helper {footprint_mb(helper_pid):.1f} MiB, " + ", ".join(f"openvpn {footprint_mb(pid):.1f} MiB" for pid in engines))
    # OpenVPN reconnects by itself after sleep or a network change. SIGUSR1 keeps the tunnel interface, SIGHUP makes a new one.
    victim = pgrep(f"CP_PROFILE {name}$")[0]
    dns_server = helper.wait(name, "connected")["dns_servers"][0]
    for restart in (signal.SIGUSR1, signal.SIGHUP):
        os.kill(victim, restart)
        time.sleep(15)
        wait_until(lambda: route_interface(dns_server).startswith(TUNNEL_PREFIX) and resolves(host),
                   f"no route to {dns_server}, or {host} does not resolve, after {restart.name}", 60)
    print(f"OpenVPN reconnect (SIGUSR1, SIGHUP): the routes of {name} are back and {host} resolves")

    os.kill(victim, signal.SIGKILL)
    failed = helper.wait(name, "failed")
    assert not resolves(host) and our_dns_rules() == len(profiles) - 1
    print(f"OpenVPN killed: {name} shows failed ({failed['status']['reason'][:60]!r}), its rule is gone")
    helper.disconnect(profiles[0])

    helper.close()
    os.kill(helper_pid, signal.SIGKILL)
    time.sleep(1)
    # On Linux, systemd stops the OpenVPN of a killed helper and the DNS rules go with the interfaces; on macOS they stay.
    assert IS_LINUX or our_dns_rules() > 0, "the test expects a rule to be left by the killed helper"
    helper = Helper()
    state = helper.cmd("status")
    time.sleep(2)
    assert all(p["status"]["kind"] == "off" for p in state["profiles"]), state
    assert our_dns_rules() == 0 and not pgrep(OPENVPN_PATTERN)
    print("helper killed: the new helper removed the old tunnels and DNS rules")
    return helper

def main():
    profiles = parse_profiles()
    helper = Helper()
    extra = profiles[0][0] + "-extra"
    for name, path, _, _ in profiles:
        config = read_profile(path)
        assert (answer := helper.cmd("import", name=name, config=config))["event"] == "state", answer
        bad = helper.cmd("import", name=name + "-bad", config=config + "\nup /bin/sh\n")
        assert bad["event"] == "error" and "not allowed" in bad["message"], bad
    ids = lambda answer: [profile["id"] for profile in answer["profiles"]]
    assert extra in ids(answer := helper.cmd("import", name=extra, config=config)), answer
    assert extra not in ids(answer := helper.cmd("remove", profile=extra)), answer
    assert helper.cmd("remove", profile="No-Such-Profile")["event"] == "error"
    assert (bad := helper.cmd("connect", profile=profiles[0][0], domains=["x.com\nd.add Evil"]))["event"] == "error", bad
    print("import: good profiles saved and one removed; a profile with a script and a bad domain are refused")

    for profile in profiles:
        name, _, _, host = profile
        assert not resolves(host), f"{host} must not resolve before the tunnel is up"
        state = helper.connect(profile)
        assert resolves(host), f"{host} must resolve with only {name} connected"
        print(f"{name} alone: connected, DNS server {state['dns_servers']}, {host} resolves, skipped routes: {state['skipped_routes'] or 'none'}")
        helper.disconnect(profile)
        assert not resolves(host) and our_dns_rules() == 0
    print("each profile alone: the rule is gone after disconnect")

    helper.connect(*profiles)
    for *_, host in profiles:
        assert resolves(host), host
    assert resolves("example.com")
    print("all profiles together: each test host resolves, and a public name resolves")

    name, _, domain, host = profiles[0]
    for domains, expected, resolved in (([], [], False), (["*." + domain.upper()], [domain.lower()], True)):
        helper.cmd("set_domains", profile=name, domains=domains)
        helper.wait(name, f"the domains {expected}", lambda profile: profile["domains"] == expected, 10)
        assert resolves(host) == resolved, f"the domain list {domains} must apply at once"
    print("set_domains: a change applies to a connected tunnel at once, and an empty list removes the rule")

    if IS_ROOT:
        helper = check_kills(helper, profiles)
    else:
        print("SKIPPED (needs root): memory, kill of OpenVPN, kill of the helper")

    helper.connect(profiles[0])
    helper.close()
    time.sleep(14)
    assert our_dns_rules() == 0 and not pgrep(OPENVPN_PATTERN), "the helper must stop the tunnels when no client is connected for 10 seconds"
    print("app gone: the helper stopped the tunnels and removed the DNS rules")

    helper = Helper()
    helper.disconnect(*profiles)
    helper.close()
    assert our_dns_rules() == 0
    time.sleep(24)
    assert not pgrep(HELPER_PATTERN), "the idle helper must exit"
    assert Helper().cmd("status")["event"] == "state"
    print("idle: the helper exits with no tunnel and no client, and launchd or systemd starts it again on demand")
    print("ALL CHECKS PASSED")

if __name__ == "__main__":
    main()
