#!/usr/bin/env python3
"""Checks the VPN in the app from end to end with no screen (macOS and Linux).

The VPN helper must be installed (scripts/install_vpn_helper.sh, or on Linux the package or
scripts/install_vpn_helper_linux.sh), and no other VPN client may
be connected. The check drives the tray process through the automation channel and the web page
through the `eval` channel, and it checks the result with real DNS lookups.

Example:
  python3 scripts/check_vpn_app.py \\
    --profile Util-Server ~/vpn/util.ovpn util.example.com host.util.example.com \\
    --profile Staging-Server ~/vpn/staging.ovpn stag.example.com stag.example.com
"""

import argparse
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
IS_LINUX = sys.platform.startswith("linux")
if IS_LINUX:
    APP_BINARY = os.path.join(HERE, "../apps/desktop/src-tauri/target/release/warren")
    OVERRIDES_FILE = os.path.expanduser("~/.config/dev.warren.mvp/vpn-overrides.json")
    # The package puts the helper in /usr/libexec/warren/, the developer script in /usr/local/libexec/.
    HELPER_PATTERN = "libexec/(warren/)?warren-vpnd"
    OPENVPN_PATTERN = "openvpn --config /var/lib/warren/profiles/"
else:
    APP_BINARY = os.path.join(
        HERE, "../apps/desktop/src-tauri/target/release/bundle/macos/Warren.app/Contents/MacOS/warren"
    )
    OVERRIDES_FILE = os.path.expanduser(
        "~/Library/Application Support/dev.warren.mvp/vpn-overrides.json"
    )
    HELPER_PATTERN = "PrivilegedHelperTools/dev.warren.vpnd"
    OPENVPN_PATTERN = "Warren/bin/openvpn"
# The Expo page marks the parts that the checks use with `testID`, which React Native Web gives
# as `data-testid`. A profile card is `vpn-profile:NAME`.
REPORT_SCRIPT = (
    "window.__TAURI_INTERNALS__.invoke('report', {text: JSON.stringify("
    "Object.fromEntries([...document.querySelectorAll('[data-testid^=\"vpn-profile:\"]')].map(card => "
    "[card.dataset.testid.slice('vpn-profile:'.length), {"
    "status: card.querySelector('[data-testid=vpn-status]').textContent,"
    "switchOn: card.querySelector('[data-testid=vpn-connect]').getAttribute('aria-checked') === 'true',"
    "domains: [...card.querySelectorAll('[data-testid=vpn-domain]')].map(row => ({"
    "name: row.querySelector('[data-testid=vpn-domain-name]').textContent,"
    "company: !!row.querySelector('[data-testid=vpn-tag]'),"
    "checked: row.querySelector('[data-testid=vpn-domain-check]')?.getAttribute('aria-checked') === 'true'"
    "}))}])))})"
)


def card(profile):
    """Gives the script text that finds the card of a profile in the page."""
    return f"document.querySelector('[data-testid=\"vpn-profile:{profile}\"]')"


def part(profile, test_id):
    """Gives the script text that finds a marked part inside the card of a profile."""
    return f"{card(profile)}.querySelector('[data-testid={test_id}]')"


def resolves(host):
    """True when the system resolver finds an address for the host."""
    if IS_LINUX:
        return subprocess.run(["getent", "ahostsv4", host], capture_output=True).returncode == 0
    found = subprocess.run(
        ["dscacheutil", "-q", "host", "-a", "name", host], capture_output=True, text=True
    ).stdout
    return "ip_address" in found


def wait_until(condition, what, seconds=45):
    """Waits until `condition()` is true, and fails with `what` when it stays false."""
    deadline = time.time() + seconds
    while time.time() < deadline:
        if condition():
            return
        time.sleep(1)
    raise AssertionError(what)


def dns_table():
    """Gives the DNS table of the system as text."""
    if IS_LINUX:
        return subprocess.run(["resolvectl", "domain"], capture_output=True, text=True).stdout
    return subprocess.run(["scutil", "--dns"], capture_output=True, text=True).stdout


def running(pattern):
    """True when a process matches the pattern."""
    return subprocess.run(["pgrep", "-f", pattern], capture_output=True).returncode == 0


def main():
    """Runs each check in order and stops at the first one that fails."""
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--profile", nargs=4, action="append", required=True,
        metavar=("NAME", "OVPN_FILE", "DOMAIN", "TEST_HOST"),
    )
    (first, first_file, first_domain, first_host), (second, second_file, _, second_host) = (
        parser.parse_args().profile[:2]
    )
    if os.path.exists(OVERRIDES_FILE):
        os.remove(OVERRIDES_FILE)

    tray = subprocess.Popen(
        [APP_BINARY], stdin=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        env={**os.environ, "WARREN_AUTOMATION": "1"},
    )

    def send(line, wait_seconds=1.5):
        tray.stdin.write(line + "\n")
        tray.stdin.flush()
        time.sleep(wait_seconds)

    def page():
        """Asks the web page for its VPN cards and gives them as a dictionary."""
        send("eval " + REPORT_SCRIPT, 0)
        # On Linux, GTK and WebKit also write warnings to standard error. The report is the
        # first line that is a JSON object.
        while not (line := tray.stderr.readline()).startswith("{"):
            assert line, "the app ended before the page sent its report"
        return json.loads(line)

    def status_is(profile, text):
        return lambda: page().get(profile, {}).get("status") == text

    try:
        time.sleep(6)
        for name, path in ((first, first_file), (second, second_file)):
            with open(os.path.expanduser(path)) as file:
                send("vpn " + json.dumps({"cmd": "import", "name": name, "config": file.read()}))
        # The domain list of a profile shows only after the row is open and "Edit" is clicked.
        send(f"eval {part(first, 'vpn-row')}.click()")
        send(f"eval {part(first, 'vpn-edit')}.click()")
        cards = page()
        assert set(cards) >= {first, second}, cards
        assert cards[first]["status"] == "Off" and cards[first]["domains"] == [
            {"name": first_domain, "company": True, "checked": True}
        ], cards[first]
        print("import: the page shows both profiles with the company domain list")

        send(f"eval {part(first, 'vpn-connect')}.click()")
        wait_until(status_is(first, "Connected"), f"{first} did not connect from the page")
        wait_until(lambda: resolves(first_host), f"{first_host} did not resolve")
        print(f"window: Connect on {first} works, {first_host} resolves")

        send(f"vpn-toggle:{second}")
        wait_until(status_is(second, "Connected"), f"{second} did not connect from the tray menu")
        wait_until(lambda: resolves(second_host), f"{second_host} did not resolve")
        assert resolves(first_host) and resolves("example.com")
        print(f"tray menu: toggle on {second} works, both profiles are up, the page shows it")

        send(
            f"eval (() => {{ const input = {part(first, 'vpn-domain-input')};"
            "Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, 'Added-By-Test.example.org');"
            "input.dispatchEvent(new Event('input', {bubbles: true})); })()"
        )
        send(f"eval {part(first, 'vpn-add-domain')}.click()")
        wait_until(lambda: "added-by-test.example.org" in dns_table(), "the added domain is not in the DNS table")
        assert {"name": "added-by-test.example.org", "company": False, "checked": True} in page()[first]["domains"]
        print("window: a domain added in the page is in the system DNS table at once")

        send(f"eval {part(first, 'vpn-domain-check')}.click()")
        wait_until(lambda: not resolves(first_host), "a company domain that is turned off still resolves")
        send(f"eval {part(first, 'vpn-reset')}.click()")
        wait_until(lambda: resolves(first_host), "reset did not bring the company domain back")
        assert "added-by-test.example.org" not in dns_table()
        assert not os.path.exists(OVERRIDES_FILE) or json.load(open(OVERRIDES_FILE)) == {}
        print("window: turning a company domain off stops its lookups, and reset restores the list")

        send("close-window", 4)
        assert resolves(first_host) and resolves(second_host), "tunnels must stay up with the window closed"
        send("open-window", 6)
        assert page()[first]["status"] == "Connected", "a new window must show the current state"
        print("window closed and opened again: tunnels stay up, the new window shows them")

        send(f"vpn-toggle:{second}")
        wait_until(status_is(second, "Off"), f"{second} did not disconnect from the tray menu")
        assert resolves(first_host) and not resolves(second_host)
        print(f"tray menu: toggle off on {second} works, {first} stays up")

        send("quit", 5)
        assert tray.poll() == 0, "the tray process must quit"
        wait_until(lambda: not running(OPENVPN_PATTERN), "quit must stop all tunnels", 10)
        assert first_domain not in dns_table() and not resolves(first_host)
        wait_until(lambda: not running(HELPER_PATTERN), "the helper must exit when idle", 40)
        print("quit: tunnels, DNS rules and the helper are all gone")
        print("ALL CHECKS PASSED")
    finally:
        if tray.poll() is None:
            tray.kill()


if __name__ == "__main__":
    main()
