#!/usr/bin/env python3
# Checks an installed Warren package on a test system (scripts/check_install_linux.sh runs it as root).
# The test system has no tun device, so the checks stop at the last step that works without one: systemd
# starts the helper from its socket, the helper takes a profile, and OpenVPN takes all the settings that
# the helper gives it (an OpenVPN 2.6 that got the 2.7 setting `--dns-updown` would stop with "Unrecognized option").
# With --no-init (no systemd runs), the checks look at the enabled socket unit on disk and start the helper by hand.
# Example: python3 check_installed.py [--removed] [--no-init]   (--removed: nothing of the package stays)
import json, os, pathlib, socket, stat, subprocess, sys, time

SOCKET_PATH, HELPER = "/run/warren-vpn.sock", "/usr/libexec/warren/warren-vpnd"
ENABLED_SOCKET = "/etc/systemd/system/sockets.target.wants/warren-vpnd.socket"
NO_INIT = "--no-init" in sys.argv
# Only the settings matter here. OpenVPN stops at the certificate, after it read all settings.
PEM = "-----BEGIN {0}-----\nMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtest\n-----END {0}-----"
PROFILE = "client\ndev tun\nproto udp\nremote 192.0.2.1 1194\n" + "".join(
    f"<{tag}>\n{PEM.format(kind)}\n</{tag}>\n" for tag, kind in (("ca", "CERTIFICATE"), ("cert", "CERTIFICATE"), ("key", "PRIVATE KEY")))
NAME = "Check-Profile"

def run(*command):
    return subprocess.run(command, capture_output=True, text=True).stdout.strip()

def check(condition, message):
    print(f"{'ok' if condition else 'FAILED'}: {message}")
    if not condition:
        sys.exit(1)

# Sends one request to the helper and gives the next event. Example: request("remove", profile=NAME)
def request(cmd, **fields):
    with socket.socket(socket.AF_UNIX) as link:
        link.settimeout(20)
        link.connect(SOCKET_PATH)
        link.sendall((json.dumps({"cmd": cmd, **fields}) + "\n").encode())
        return json.loads(link.makefile("r").readline())

def wait_for(condition, seconds, step=0.5):
    deadline = time.time() + seconds
    while not (result := condition()) and time.time() < deadline:
        time.sleep(step)
    return result

# Checks the files, the socket, the libraries of the app and the helper with OpenVPN.
def check_installed():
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

    if NO_INIT:  # Without a socket from systemd, the helper makes its own socket.
        subprocess.Popen([HELPER], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        wait_for(lambda: os.path.exists(SOCKET_PATH), 10, 0.2)
        check(request("status")["event"] == "state", "the helper, started by hand, answers a client")
    else:
        check(request("status")["event"] == "state", "systemd starts the helper for a client")
        check(run("systemctl", "is-active", "warren-vpnd.service") == "active", "the helper runs as a service")
    answer = request("import", name=NAME, config=PROFILE)
    check(answer["event"] == "state", f"the helper takes a profile {answer.get('message', '')}")
    answer = request("connect", profile=NAME, domains=["corp.example"])
    check(answer["event"] == "state", f"the helper starts OpenVPN {answer.get('message', '')}")
    failed = lambda: next(p for p in request("status")["profiles"] if p["id"] == NAME)["status"]["kind"] == "failed"
    check(wait_for(failed, 20), "OpenVPN ended (the test system has no VPN server)")
    # The failure reason is only the last line of the log. An error about a setting is above it.
    log = pathlib.Path(f"/var/log/warren-vpn/{NAME}.log").read_text()
    print("   OpenVPN log: " + " / ".join(line.strip() for line in log.splitlines()[-4:]))
    check("Unrecognized option" not in log and "Options error" not in log, "OpenVPN took every setting that the helper gave it")
    request("disconnect", profile=NAME)
    request("remove", profile=NAME)

# Checks that the helper refuses to connect when /etc/resolv.conf skips systemd-resolved.
def check_dns_refusal():
    os.rename("/etc/resolv.conf", "/etc/resolv.conf.check")
    try:
        pathlib.Path("/etc/resolv.conf").write_text("nameserver 192.0.2.53\n")
        request("import", name=NAME, config=PROFILE)
        answer = request("connect", profile=NAME, domains=["corp.example"])
        check(answer["event"] == "error" and "systemd-resolved" in answer["message"], "the helper refuses to connect while /etc/resolv.conf skips systemd-resolved")
        request("remove", profile=NAME)
    finally:
        os.replace("/etc/resolv.conf.check", "/etc/resolv.conf")

def check_removed():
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
