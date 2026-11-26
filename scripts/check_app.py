#!/usr/bin/env python3
"""Checks the whole app from end to end with no screen (macOS only).

It starts the release app in automation mode, reads and clicks the web page through the
`eval` channel, and checks the data list, the theme in both directions, the window process
life, and Quit.

Example: python3 scripts/check_app.py
"""

import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
if sys.platform.startswith("linux"):
    # On Linux the .deb holds the same binary that the build leaves here.
    APP_BINARY = os.path.join(HERE, "../apps/desktop/src-tauri/target/release/tinytunl")
    THEME_FILE = os.path.expanduser("~/.config/dev.tinytunl.mvp/theme")
else:
    APP_BINARY = os.path.join(
        HERE, "../apps/desktop/src-tauri/target/release/bundle/macos/TinyTunl.app/Contents/MacOS/tinytunl"
    )
    THEME_FILE = os.path.expanduser("~/Library/Application Support/dev.tinytunl.mvp/theme")
REPORT_SCRIPT = (
    "window.__TAURI_INTERNALS__.invoke('report', {text: JSON.stringify({"
    "button: document.querySelector('.theme-toggle')?.textContent ?? null,"
    "pressed: document.querySelector('.theme-toggle')?.getAttribute('aria-pressed') ?? null,"
    "releases: document.querySelectorAll('.release-list li').length,"
    "firstRelease: document.querySelector('.release-list li')?.textContent ?? null,"
    "alert: document.querySelector('.releases [role=alert], .app > [role=alert]')?.textContent ?? null,"
    "pageIsDark: matchMedia('(prefers-color-scheme: dark)').matches,"
    "background: getComputedStyle(document.body).backgroundColor})})"
)
CLICK_TOGGLE_SCRIPT = "document.querySelector('.theme-toggle').click()"


def window_process_ids(tray_pid):
    """Gives the ids of the window processes that the tray process started."""
    found = subprocess.run(["pgrep", "-P", str(tray_pid)], capture_output=True, text=True).stdout
    return [int(pid) for pid in found.split()]


def saved_theme():
    """Gives the theme that the tray process saved last."""
    with open(THEME_FILE) as file:
        return file.read().strip()


def main():
    """Runs each check in order and stops at the first one that fails."""
    theme_before = saved_theme() if os.path.exists(THEME_FILE) else None
    os.makedirs(os.path.dirname(THEME_FILE), exist_ok=True)
    with open(THEME_FILE, "w") as file:
        file.write("dark")

    tray = subprocess.Popen(
        [APP_BINARY],
        stdin=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env={**os.environ, "TINYTUNL_AUTOMATION": "1"},
    )

    def send(line, wait_seconds=2):
        tray.stdin.write(line + "\n")
        tray.stdin.flush()
        time.sleep(wait_seconds)

    def page():
        """Asks the web page for its state and gives it as a dictionary."""
        send("eval " + REPORT_SCRIPT, 0)
        # On Linux, GTK and WebKit also write warnings to standard error. The report is the
        # first line that is a JSON object.
        while not (line := tray.stderr.readline()).startswith("{"):
            assert line, "the app ended before the page sent its report"
        return json.loads(line)

    try:
        time.sleep(8)
        state = page()
        print("page at start:", state)
        assert state["releases"] == 8, "the list must show 8 releases from the server"
        assert state["alert"] is None, state["alert"]
        assert state["pageIsDark"] and state["button"] == "Switch to light mode"
        dark_background = state["background"]

        send("eval " + CLICK_TOGGLE_SCRIPT)
        state = page()
        print("after a click on the window button:", state)
        assert not state["pageIsDark"] and state["button"] == "Switch to dark mode"
        assert state["background"] != dark_background, "the colors must change with the theme"
        assert saved_theme() == "light", "the tray process must get the theme from the window"

        send("toggle-theme")
        state = page()
        print("after the tray menu toggle:", state)
        assert state["pageIsDark"] and state["button"] == "Switch to light mode"
        assert saved_theme() == "dark"

        assert len(window_process_ids(tray.pid)) == 1
        send("close-window", 3)
        assert window_process_ids(tray.pid) == [], "the window process must end with the window"
        assert tray.poll() is None, "the tray process must stay alive"
        print("window closed: window process gone, tray process alive")

        send("open-window", 6)
        assert len(window_process_ids(tray.pid)) == 1
        assert page()["releases"] == 8
        send("open-window", 1)
        assert len(window_process_ids(tray.pid)) == 1, "a second open must reuse the window"
        print("window opened again: one window process, data loaded")

        window_pids = window_process_ids(tray.pid)
        send("quit", 3)
        assert tray.poll() == 0, "the tray process must quit"
        alive = subprocess.run(
            ["ps", "-p", ",".join(map(str, window_pids))], capture_output=True, text=True
        ).stdout.splitlines()[1:]
        assert not alive, "quit must end the window process too"
        print("quit: all processes gone")
        print("ALL CHECKS PASSED")
    finally:
        if tray.poll() is None:
            tray.kill()
        if theme_before is None:
            os.remove(THEME_FILE)
        else:
            with open(THEME_FILE, "w") as file:
                file.write(theme_before)


if __name__ == "__main__":
    main()
