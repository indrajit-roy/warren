#!/usr/bin/env python3
# Checks the VPN in the app from end to end with no screen (macOS and Linux), with real DNS lookups.
# Needs the installed VPN helper (scripts/install_vpn_helper.sh, or the Linux package), and no other VPN client.
# Example: python3 scripts/check_vpn_app.py --profile Util ~/vpn/util.ovpn util.example.com host.util.example.com --profile ...
import json, os, pathlib, time
from _common import CONFIG_DIR, HELPER_PATTERN, IS_LINUX, OPENVPN_PATTERN, AppSession
from _common import parse_profiles, pgrep, read_profile, resolves, run, wait_until

OVERRIDES_FILE = f"{CONFIG_DIR}/vpn-overrides.json"
ADDED = "added-by-test.example.org"
# The window marks parts with `data-testid`. A profile card is `vpn-profile:NAME`.
VPN_CARDS = ("Object.fromEntries([...document.querySelectorAll('[data-testid^=\"vpn-profile:\"]')].map(card => [card.dataset.testid.slice('vpn-profile:'.length), {"
    "status: card.querySelector('[data-testid=vpn-status]').textContent, domains: [...card.querySelectorAll('[data-testid=vpn-domain]')]"
    ".map(row => ({name: row.querySelector('[data-testid=vpn-domain-name]').textContent, company: !!row.querySelector('[data-testid=vpn-tag]'),"
    "checked: row.querySelector('[data-testid=vpn-domain-check]')?.getAttribute('aria-checked') === 'true'}))}]))")

def part(profile, test_id):
    return f"document.querySelector('[data-testid=\"vpn-profile:{profile}\"]').querySelector('[data-testid={test_id}]')"

def dns_table():
    return run(*(["resolvectl", "domain"] if IS_LINUX else ["scutil", "--dns"]))

def main():
    (first, first_file, first_domain, first_host), (second, second_file, _, second_host) = parse_profiles()[:2]
    pathlib.Path(OVERRIDES_FILE).unlink(missing_ok=True)

    with AppSession() as app:
        status_is = lambda profile, text: lambda: app.report(VPN_CARDS).get(profile, {}).get("status") == text
        time.sleep(6)
        for name, path in ((first, first_file), (second, second_file)):
            app.send("vpn " + json.dumps({"cmd": "import", "name": name, "config": read_profile(path)}))
        # The domain list of a profile shows only after the row is open and "Edit" is clicked.
        app.click(part(first, "vpn-row"))
        app.click(part(first, "vpn-edit"))
        cards = app.report(VPN_CARDS)
        assert set(cards) >= {first, second}, cards
        assert cards[first]["status"] == "Off", cards[first]
        assert cards[first]["domains"] == [{"name": first_domain, "company": True, "checked": True}], cards[first]
        print("import: the page shows both profiles with the company domain list")

        app.click(part(first, "vpn-connect"))
        wait_until(status_is(first, "Connected"), f"{first} did not connect from the page")
        wait_until(lambda: resolves(first_host), f"{first_host} did not resolve")
        print(f"window: Connect on {first} works, {first_host} resolves")

        app.send(f"vpn-toggle:{second}")
        wait_until(status_is(second, "Connected"), f"{second} did not connect from the tray menu")
        wait_until(lambda: resolves(second_host), f"{second_host} did not resolve")
        assert resolves(first_host) and resolves("example.com")
        print(f"tray menu: toggle on {second} works, both profiles are up, the page shows it")

        app.send(f"eval (() => {{ const input = {part(first, 'vpn-domain-input')}; Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"
                 " 'value').set.call(input, 'Added-By-Test.example.org'); input.dispatchEvent(new Event('input', {bubbles: true})); })()")
        app.click(part(first, "vpn-add-domain"))
        wait_until(lambda: ADDED in dns_table(), "the added domain is not in the DNS table")
        assert {"name": ADDED, "company": False, "checked": True} in app.report(VPN_CARDS)[first]["domains"]
        print("window: a domain added in the page is in the system DNS table at once")

        app.click(part(first, "vpn-domain-check"))
        wait_until(lambda: not resolves(first_host), "a company domain that is turned off still resolves")
        app.click(part(first, "vpn-reset"))
        wait_until(lambda: resolves(first_host), "reset did not bring the company domain back")
        assert ADDED not in dns_table()
        assert not os.path.exists(OVERRIDES_FILE) or json.load(open(OVERRIDES_FILE)) == {}
        print("window: turning a company domain off stops its lookups, and reset restores the list")

        app.send("close-window", 4)
        assert resolves(first_host) and resolves(second_host), "tunnels must stay up with the window closed"
        app.send("open-window", 6)
        assert app.report(VPN_CARDS)[first]["status"] == "Connected", "a new window must show the current state"
        print("window closed and opened again: tunnels stay up, the new window shows them")

        app.send(f"vpn-toggle:{second}")
        wait_until(status_is(second, "Off"), f"{second} did not disconnect from the tray menu")
        assert resolves(first_host) and not resolves(second_host)
        print(f"tray menu: toggle off on {second} works, {first} stays up")

        app.send("quit", 5)
        assert app.process.poll() == 0, "the tray process must quit"
        wait_until(lambda: not pgrep(OPENVPN_PATTERN), "quit must stop all tunnels", 10)
        assert first_domain not in dns_table() and not resolves(first_host)
        wait_until(lambda: not pgrep(HELPER_PATTERN), "the helper must exit when idle", 40)
        print("quit: tunnels, DNS rules and the helper are all gone")
        print("ALL CHECKS PASSED")

if __name__ == "__main__":
    main()
