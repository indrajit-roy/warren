#!/usr/bin/env python3
"""Checks that the app starts the install of the VPN helper by itself (macOS only).

Run it when the helper is NOT installed (sudo scripts/uninstall_vpn_helper.sh). The check asks the
app to import a profile, and expects the macOS admin password dialog. A script cannot type in that
dialog, so the check cancels it and expects the app to show the reason.

Example: python3 scripts/check_vpn_install.py
"""

import json
import os
import subprocess
import time

from check_vpn_app import APP_BINARY, running, wait_until

ALERTS_SCRIPT = (
    "window.__TAURI_INTERNALS__.invoke('report', {text: JSON.stringify("
    "[...document.querySelectorAll('[role=alert]')].map(alert => alert.textContent))})"
)
INSTALL_DIALOG = "osascript.*install_vpn_helper.sh"


def main():
    assert not os.path.exists("/Library/PrivilegedHelperTools/dev.controlplane.vpnd"), "uninstall the helper first"
    tray = subprocess.Popen(
        [APP_BINARY], stdin=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        env={**os.environ, "CONTROL_PLANE_AUTOMATION": "1"},
    )

    def send(line, wait_seconds=1.5):
        tray.stdin.write(line + "\n")
        tray.stdin.flush()
        time.sleep(wait_seconds)

    def alerts():
        send("eval " + ALERTS_SCRIPT, 0)
        return " ".join(json.loads(tray.stderr.readline()))

    try:
        time.sleep(6)
        assert "not set up" in alerts(), "with no helper, the page must say that the VPN is not set up"
        assert not running(INSTALL_DIALOG), "the app must not ask for the password before the first VPN use"
        print("start: no password dialog, the page says that the VPN is not set up")

        command = "vpn " + json.dumps({"cmd": "import", "name": "Install-Test", "config": "remote x 1\n"})
        send(command)
        send(command)
        wait_until(lambda: running(INSTALL_DIALOG), "import did not start the install of the helper", 10)
        dialogs = subprocess.run(["pgrep", "-f", INSTALL_DIALOG], capture_output=True, text=True).stdout.split()
        assert len(dialogs) == 1, f"two requests must give one dialog, found {len(dialogs)}"
        print("first VPN use: the app starts the install and macOS asks for the password, one time")

        subprocess.run(["kill", dialogs[0]])
        wait_until(lambda: "was not installed" in alerts(), "a cancelled install must show a reason", 10)
        print("install cancelled: the page shows the reason")
        print("ALL CHECKS PASSED")
    finally:
        tray.kill()


if __name__ == "__main__":
    main()
