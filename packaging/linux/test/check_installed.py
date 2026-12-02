#!/usr/bin/env python3
"""Checks an installed Warren package on a test system (scripts/check_install_linux.sh runs it as
root, inside the container).

The test system has no tun device, so no tunnel can come up. The checks stop at the last step that
works without one: systemd starts the helper from its socket, the helper takes a profile, and
OpenVPN takes all the settings that the helper gives it (an OpenVPN 2.6 that got the 2.7 setting
`--dns-updown` would stop with "Unrecognized option").

Some test systems cannot run systemd as the first process (systemd 262 of Fedora 45 does not start
under Rosetta on a Mac). With --no-init, the checks look at the enabled socket unit on disk, and
start the helper by hand in place of systemd.

Example: python3 check_installed.py                      all checks
         python3 check_installed.py --no-init            all checks, without a running systemd
         python3 check_installed.py --removed [--no-init]  checks that nothing of the package stays
"""

import json
import os
import socket
import stat
import subprocess
import sys
import time

SOCKET_PATH = "/run/warren-vpn.sock"
ENABLED_SOCKET = "/etc/systemd/system/sockets.target.wants/warren-vpnd.socket"
NO_INIT = "--no-init" in sys.argv
HELPER = "/usr/libexec/warren/warren-vpnd"
# Only the settings matter here. OpenVPN stops at the certificate, after it read all settings.
PROFILE = """client
dev tun
proto udp
remote 192.0.2.1 1194
<ca>
-----BEGIN CERTIFICATE-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtest
-----END CERTIFICATE-----
</ca>
<cert>
-----BEGIN CERTIFICATE-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtest
-----END CERTIFICATE-----
</cert>
<key>
-----BEGIN PRIVATE KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtest
-----END PRIVATE KEY-----
</key>
"""


def run(*command):
    """Runs a command and gives its output as text. Example: run("systemctl", "is-active", "x")"""
    return subprocess.run(command, capture_output=True, text=True).stdout.strip()


def check(condition, message):
    """Stops all checks with the message when the condition is false."""
    if not condition:
        print(f"FAILED: {message}")
        sys.exit(1)
    print(f"ok: {message}")


def request(message):
    """Sends one request to the helper and gives the next event."""
    with socket.socket(socket.AF_UNIX) as link:
        link.settimeout(20)
        link.connect(SOCKET_PATH)
        link.sendall((json.dumps(message) + "\n").encode())
        return json.loads(link.makefile("r").readline())


def profile_state(profile):
    """Gives the state of one profile from the helper."""
    states = request({"cmd": "status"})["profiles"]
    return next(state for state in states if state["id"] == profile)


def start_helper_by_hand():
    """Starts the helper the way systemd would, for a test system without a running systemd.
    Without a socket from systemd, the helper makes its own socket. Gives the helper process."""
    helper = subprocess.Popen([HELPER], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    deadline = time.time() + 10
    while time.time() < deadline and not os.path.exists(SOCKET_PATH):
        time.sleep(0.2)
    return helper


def check_installed():
    """Checks the files, the socket, the libraries of the app and the helper with OpenVPN."""
    if NO_INIT:
        check(os.path.islink(ENABLED_SOCKET), "the helper socket is enabled (no systemd runs, so only on disk)")
    else:
        check(run("systemctl", "is-enabled", "warren-vpnd.socket") == "enabled", "the helper socket is enabled")
        check(run("systemctl", "is-active", "warren-vpnd.socket") == "active", "the helper socket is active")
        check(run("systemctl", "is-active", "warren-vpnd.service") != "active", "no helper runs before a client asks")
    info = os.stat(HELPER)
    check(info.st_uid == 0 and stat.S_IMODE(info.st_mode) == 0o755, f"{HELPER} belongs to root, mode 755")
    missing = [line for line in run("ldd", "/usr/bin/warren").splitlines() if "not found" in line]
    check(not missing, f"/usr/bin/warren finds all its libraries {missing or ''}")
    check(os.path.exists("/usr/sbin/openvpn"), run("/usr/sbin/openvpn", "--version").splitlines()[0])
    for legacy in ("/etc/systemd/system/warren-vpnd.socket", "/usr/local/libexec/warren-vpnd"):
        check(not os.path.exists(legacy), f"the old helper file {legacy} is gone")

    if NO_INIT:
        start_helper_by_hand()
        check(request({"cmd": "status"})["event"] == "state", "the helper, started by hand, answers a client")
    else:
        check(request({"cmd": "status"})["event"] == "state", "systemd starts the helper for a client")
        check(run("systemctl", "is-active", "warren-vpnd.service") == "active", "the helper runs as a service")
    answer = request({"cmd": "import", "name": "Check-Profile", "config": PROFILE})
    check(answer["event"] == "state", f"the helper takes a profile {answer.get('message', '')}")
    answer = request({"cmd": "connect", "profile": "Check-Profile", "domains": ["corp.example"]})
    check(answer["event"] == "state", f"the helper starts OpenVPN {answer.get('message', '')}")
    deadline = time.time() + 20
    while time.time() < deadline and profile_state("Check-Profile")["status"]["kind"] != "failed":
        time.sleep(0.5)
    status = profile_state("Check-Profile")["status"]
    check(status["kind"] == "failed", "OpenVPN ended (the test system has no VPN server)")
    # The failure reason is only the last line of the log. An error about a setting is above it.
    with open("/var/log/warren-vpn/Check-Profile.log") as file:
        log = file.read()
    print("   OpenVPN log: " + " / ".join(line.strip() for line in log.splitlines()[-4:]))
    check("Unrecognized option" not in log and "Options error" not in log,
          "OpenVPN took every setting that the helper gave it")
    request({"cmd": "disconnect", "profile": "Check-Profile"})
    request({"cmd": "remove", "profile": "Check-Profile"})


def check_dns_refusal():
    """Checks that the helper refuses to connect when /etc/resolv.conf skips systemd-resolved."""
    os.rename("/etc/resolv.conf", "/etc/resolv.conf.check")
    try:
        with open("/etc/resolv.conf", "w") as file:
            file.write("nameserver 192.0.2.53\n")
        request({"cmd": "import", "name": "Check-Profile", "config": PROFILE})
        answer = request({"cmd": "connect", "profile": "Check-Profile", "domains": ["corp.example"]})
        check(answer["event"] == "error" and "systemd-resolved" in answer["message"],
              "the helper refuses to connect while /etc/resolv.conf skips systemd-resolved")
        request({"cmd": "remove", "profile": "Check-Profile"})
    finally:
        os.replace("/etc/resolv.conf.check", "/etc/resolv.conf")


def check_removed():
    """Checks that removing the package also removed the helper, its socket and its units."""
    check(not os.path.exists(HELPER), "the helper is gone")
    check(not os.path.exists("/usr/lib/systemd/system/warren-vpnd.socket"), "the helper units are gone")
    if NO_INIT:
        check(not os.path.lexists(ENABLED_SOCKET), "the helper socket is no longer enabled")
    else:
        check(not os.path.exists(SOCKET_PATH), "the helper socket is gone")
        check(run("systemctl", "is-active", "warren-vpnd.socket") != "active", "systemd listens no more")


if __name__ == "__main__":
    if "--removed" in sys.argv:
        check_removed()
    else:
        check_installed()
        check_dns_refusal()
