#!/usr/bin/env python3
# Checks that the app starts the install of the VPN helper by itself at the first VPN use (macOS only).
# Run it with no helper installed (sudo scripts/uninstall_vpn_helper.sh). A script cannot type in the password
# dialog, so the check cancels it and expects the app to show the reason. Example: python3 scripts/check_vpn_install.py
import json, os, signal, time
from _common import AppSession, pgrep, wait_until

ALERTS = "[...document.querySelectorAll('[role=alert]')].map(alert => alert.textContent)"
INSTALL_DIALOG = "osascript.*install_vpn_helper.sh"

def main():
    assert not os.path.exists("/Library/PrivilegedHelperTools/dev.warren.vpnd"), "uninstall the helper first"
    with AppSession() as app:
        alerts = lambda: " ".join(app.report(ALERTS))
        time.sleep(6)
        assert "not set up" in alerts(), "with no helper, the page must say that the VPN is not set up"
        assert not pgrep(INSTALL_DIALOG), "the app must not ask for the password before the first VPN use"
        print("start: no password dialog, the page says that the VPN is not set up")

        for _ in range(2):
            app.send("vpn " + json.dumps({"cmd": "import", "name": "Install-Test", "config": "remote x 1\n"}))
        wait_until(lambda: pgrep(INSTALL_DIALOG), "import did not start the install of the helper", 10)
        assert len(dialogs := pgrep(INSTALL_DIALOG)) == 1, f"two requests must give one dialog, found {len(dialogs)}"
        print("first VPN use: the app starts the install and macOS asks for the password, one time")

        os.kill(dialogs[0], signal.SIGTERM)
        wait_until(lambda: "was not installed" in alerts(), "a cancelled install must show a reason", 10)
        print("install cancelled: the page shows the reason\nALL CHECKS PASSED")

if __name__ == "__main__":
    main()
