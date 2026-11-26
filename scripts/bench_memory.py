#!/usr/bin/env python3
"""Measures the memory of the Warren app in each state (macOS only).

It starts the release app, drives it through its automation channel (action names on standard
input), and reads the memory of the app process and of each web view helper process that macOS
starts for it.

Example: python3 scripts/bench_memory.py --runs 5 --settle 60
"""

import argparse
import ctypes
import json
import os
import statistics
import subprocess
import sys
import tempfile
import time

APP_BUNDLE = os.path.abspath(
    os.path.join(
        os.path.dirname(__file__), "../apps/desktop/src-tauri/target/release/bundle/macos/Warren.app"
    )
)
THEME_FILE = os.path.expanduser("~/Library/Application Support/dev.warren.mvp/theme")
MEBIBYTE = 1024 * 1024
libc = ctypes.CDLL(None)


class RusageInfoV2(ctypes.Structure):
    """The first fields of the macOS `rusage_info_v2` record."""

    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [
        (name, ctypes.c_uint64)
        for name in (
            "user_time", "system_time", "pkg_idle_wkups", "interrupt_wkups", "pageins",
            "wired_size", "resident_size", "phys_footprint", "proc_start_abstime",
            "proc_exit_abstime", "child_user_time", "child_system_time",
            "child_pkg_idle_wkups", "child_interrupt_wkups", "child_pageins",
            "child_elapsed_abstime", "diskio_bytesread", "diskio_byteswritten",
        )
    ]


def footprint_mb(pid):
    """Gives the physical footprint of a process in MiB (the "Memory" value in Activity Monitor).
    On Linux it gives the proportional set size (Pss), which splits shared pages between processes."""
    if sys.platform.startswith("linux"):
        try:
            with open(f"/proc/{pid}/smaps_rollup") as rollup:
                kib = next(int(line.split()[1]) for line in rollup if line.startswith("Pss:"))
        except (OSError, StopIteration):
            return None
        return kib / 1024
    info = RusageInfoV2()
    if libc.proc_pid_rusage(pid, 2, ctypes.byref(info)) != 0:
        return None
    return info.phys_footprint / MEBIBYTE


def helper_processes(app_pid):
    """Gives {pid: name} for each process that macOS started on behalf of the app."""
    listing = subprocess.run(
        ["ps", "-axo", "pid=,comm="], capture_output=True, text=True, check=True
    ).stdout
    helpers = {}
    for line in listing.splitlines():
        pid_text, _, command = line.strip().partition(" ")
        pid = int(pid_text)
        if pid != app_pid and libc.responsibility_get_pid_responsible_for_pid(pid) == app_pid:
            helpers[pid] = os.path.basename(command.strip())
    return helpers


def measure(app_pid):
    """Gives the memory of the app and its helpers: {"app": MiB, "helpers": {name: MiB}, "total": MiB}."""
    app = footprint_mb(app_pid)
    helpers = {}
    for pid, name in helper_processes(app_pid).items():
        size = footprint_mb(pid)
        if size is not None:
            helpers[name] = helpers.get(name, 0) + size
    return {"app": app, "helpers": helpers, "total": app + sum(helpers.values())}


def sample_rows_script(count):
    """Gives a page script that shows `count` sample VPN profiles in the window.

    It sends the page a "vpn-changed" event, the same event that the tray process sends. The
    profiles exist only in the page: nothing is saved and the VPN helper does not see them.
    """
    profiles = [
        {
            "id": f"Sample-{index:03}", "status": {"kind": "off"}, "dnsServers": [],
            "skippedRoutes": [],
            "domains": [{"domain": f"s{index}.example.com", "source": "company", "enabled": True}],
        }
        for index in range(count)
    ]
    view = {"error": None, "importing": False, "profiles": profiles}
    return (
        "window.__TAURI_INTERNALS__.invoke('plugin:event|emit', "
        f"{{event: 'vpn-changed', payload: {json.dumps(view)}}})"
    )


def one_run(settle_seconds, app_bundle, sample_rows):
    """Runs the app through all states one time and gives {state name: measurement}."""
    # `open` starts the app as the Finder does. Then macOS makes the app responsible for its own
    # helper processes, and not the terminal that runs this script.
    pipe_path = os.path.join(tempfile.mkdtemp(), "actions")
    os.mkfifo(pipe_path)
    subprocess.Popen(
        ["open", "-n", "-g", "--stdin", pipe_path, "--env", "WARREN_AUTOMATION=1",
         "-a", app_bundle, "--args", "--hidden"]
    )
    actions = open(pipe_path, "w")
    app_pid = int(
        subprocess.run(
            ["pgrep", "-n", "-f", app_bundle], capture_output=True, text=True, check=True
        ).stdout
    )

    def send(action, wait_seconds):
        actions.write(action + "\n")
        actions.flush()
        time.sleep(wait_seconds)

    states = {}
    try:
        time.sleep(8)
        states["1 tray only, window never opened"] = measure(app_pid)

        send("open-window", 10)
        states["2 window open, data loaded"] = measure(app_pid)
        assert states["2 window open, data loaded"]["helpers"], "the web view did not start"

        if sample_rows:
            send("eval " + sample_rows_script(sample_rows), 10)
            states[f"2b window open, {sample_rows} sample rows"] = measure(app_pid)

        # The app saves each theme change, so read the user's setting first and give it back.
        theme_before = open(THEME_FILE).read().strip() if os.path.exists(THEME_FILE) else "system"
        send("theme:dark", 2)
        send("theme:light", 2)
        states["3 window open, after two theme toggles"] = measure(app_pid)
        send(f"theme:{theme_before}", 1)

        send("close-window", 5)
        states["4 window closed, after 5 s"] = measure(app_pid)
        time.sleep(settle_seconds - 5)
        states[f"5 window closed, after {settle_seconds} s"] = measure(app_pid)

        send("open-window", 10)
        states["6 window opened again"] = measure(app_pid)
        send("close-window", settle_seconds)
        states[f"7 window closed again, after {settle_seconds} s"] = measure(app_pid)

        helper_pids = list(helper_processes(app_pid))
        send("quit", 3)
        assert footprint_mb(app_pid) is None, "the app did not quit"
        alive = [pid for pid in helper_pids if footprint_mb(pid) is not None]
        assert not alive, f"helper processes are still alive after quit: {alive}"
    finally:
        if footprint_mb(app_pid) is not None:
            os.kill(app_pid, 9)
    return states


def main():
    """Runs the benchmark some times and prints the median and range for each state."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--settle", type=int, default=60, help="seconds to wait after a close")
    parser.add_argument("--json", help="file to write the raw measurements to")
    parser.add_argument("--app", default=APP_BUNDLE, help="the app bundle to measure")
    parser.add_argument("--rows", type=int, default=0, help="also measure with this many sample rows")
    arguments = parser.parse_args()

    runs = []
    for index in range(arguments.runs):
        runs.append(one_run(arguments.settle, os.path.abspath(arguments.app), arguments.rows))
        print(f"run {index + 1} done", flush=True)
    if arguments.json:
        with open(arguments.json, "w") as file:
            json.dump(runs, file, indent=1)

    print("\n| State | Total MiB, median (range) | Tray process | Window process and web view helpers (median MiB) |")
    print("|---|---|---|---|")
    for state in runs[0]:
        totals = [run[state]["total"] for run in runs]
        apps = [run[state]["app"] for run in runs]
        names = sorted({name for run in runs for name in run[state]["helpers"]})
        helpers = ", ".join(
            f"{name.replace('com.apple.WebKit.', '').replace('warren', 'window process')} "
            f"{statistics.median(run[state]['helpers'].get(name, 0) for run in runs):.1f}"
            for name in names
        )
        print(
            f"| {state} | {statistics.median(totals):.1f} ({min(totals):.1f} to {max(totals):.1f}) "
            f"| {statistics.median(apps):.1f} | {helpers or 'none'} |"
        )


if __name__ == "__main__":
    main()
