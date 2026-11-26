#!/usr/bin/env python3
"""Checks the whole app from end to end with no screen (macOS and Linux).

It starts the release app in automation mode, reads and clicks the web page through the
`eval` channel, and checks that the page loads, the theme in both directions, the window process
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
    APP_BINARY = os.path.join(HERE, "../apps/desktop/src-tauri/target/release/warren")
    THEME_FILE = os.path.expanduser("~/.config/dev.warren.mvp/theme")
else:
    APP_BINARY = os.path.join(
        HERE, "../apps/desktop/src-tauri/target/release/bundle/macos/Warren.app/Contents/MacOS/warren"
    )
    THEME_FILE = os.path.expanduser("~/Library/Application Support/dev.warren.mvp/theme")
# The Expo page marks the parts that the checks use with `testID`, which React Native Web gives
# as `data-testid`.
THEME_BUTTON = "document.querySelector('[data-testid=theme-toggle]')"
REPORT_SCRIPT = (
    "window.__TAURI_INTERNALS__.invoke('report', {text: JSON.stringify({"
    f"button: {THEME_BUTTON}?.getAttribute('aria-label') ?? null,"
    # The button is off until the page has the theme from the tray process.
    f"loaded: !!{THEME_BUTTON} && {THEME_BUTTON}.getAttribute('aria-disabled') !== 'true',"
    "header: document.querySelector('[role=heading]')?.textContent ?? null,"
    "pageIsDark: matchMedia('(prefers-color-scheme: dark)').matches,"
    "background: getComputedStyle(document.querySelector('[data-testid=app-page]')).backgroundColor})})"
)
CLICK_TOGGLE_SCRIPT = f"{THEME_BUTTON}.click()"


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
        env={**os.environ, "WARREN_AUTOMATION": "1"},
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
        assert state["loaded"] and state["header"] == "Warren", "the page must load"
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
        assert page()["loaded"]
        send("open-window", 1)
        assert len(window_process_ids(tray.pid)) == 1, "a second open must reuse the window"
        print("window opened again: one window process, page loaded")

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
