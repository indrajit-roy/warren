#!/usr/bin/env python3
# Checks the app from end to end with no screen (macOS and Linux): the page loads, the theme changes both
# ways, the window process ends with the window, and Quit works. Example: python3 scripts/check_app.py
import pathlib, time
from _common import CONFIG_DIR, AppSession, pgrep, run

THEME_FILE = pathlib.Path(CONFIG_DIR, "theme")
# The theme button is off until the page has the theme from the tray process.
THEME_BUTTON = "document.querySelector('[data-testid=theme-menu]')"
PAGE_STATE = (f"{{loaded: !!{THEME_BUTTON} && {THEME_BUTTON}.getAttribute('aria-disabled') !== 'true', header: document.querySelector('[role=heading]')?.textContent ?? null,"
              "pageIsDark: matchMedia('(prefers-color-scheme: dark)').matches, background: getComputedStyle(document.querySelector('[data-testid=app-page]')).backgroundColor}")

def saved_theme():
    return THEME_FILE.read_text().strip()

def main():
    theme_before = saved_theme() if THEME_FILE.exists() else None
    THEME_FILE.parent.mkdir(parents=True, exist_ok=True)
    THEME_FILE.write_text("dark")
    try:
        with AppSession() as app:
            tray = app.process
            windows = lambda: pgrep(str(tray.pid), "-P")
            time.sleep(8)
            print("page at start:", dark := app.report(PAGE_STATE))
            assert dark["loaded"] and dark["header"] == "Warren", "the page must load"
            assert dark["pageIsDark"]

            app.click(THEME_BUTTON, 2)
            app.click("document.querySelector('[data-testid=\"theme-option:light\"]')", 2)
            print("after a choice of Light in the theme menu of the window:", light := app.report(PAGE_STATE))
            assert not light["pageIsDark"]
            assert light["background"] != dark["background"], "the colors must change with the theme"
            assert saved_theme() == "light", "the tray process must get the theme from the window"

            app.send("theme:dark", 2)
            print("after a choice of Dark in the tray menu:", state := app.report(PAGE_STATE))
            assert state["pageIsDark"] and saved_theme() == "dark"

            assert len(windows()) == 1
            app.send("close-window", 3)
            assert windows() == [], "the window process must end with the window"
            assert tray.poll() is None, "the tray process must stay alive"
            print("window closed: window process gone, tray process alive")

            app.send("open-window", 6)
            assert len(windows()) == 1 and app.report(PAGE_STATE)["loaded"]
            app.send("open-window", 1)
            assert len(windows()) == 1, "a second open must reuse the window"
            print("window opened again: one window process, page loaded")

            window_pids = windows()
            app.send("quit", 3)
            assert tray.poll() == 0, "the tray process must quit"
            assert not run("ps", "-p", ",".join(map(str, window_pids))).splitlines()[1:], "quit must end the window process too"
            print("quit: all processes gone")
            print("ALL CHECKS PASSED")
    finally:
        if theme_before is None:
            THEME_FILE.unlink()
        else:
            THEME_FILE.write_text(theme_before)

if __name__ == "__main__":
    main()
