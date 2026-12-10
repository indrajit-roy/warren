#!/usr/bin/env python3
# Measures the memory of the Warren app and its web view helpers in each state (macOS only).
# Example: python3 scripts/bench_memory.py --runs 5 --settle 60
import argparse, json, os, statistics, subprocess, tempfile, time
from _common import CONFIG_DIR, LIBC, RELEASE, footprint_mb, run

THEME_FILE = f"{CONFIG_DIR}/theme"

# Gives {pid: name} for each process that macOS started on behalf of the app.
def helper_processes(app_pid):
    rows = (line.split(None, 1) for line in run("ps", "-axo", "pid=,comm=").splitlines())
    return {int(pid): os.path.basename(command.strip()) for pid, command in rows
            if int(pid) != app_pid and LIBC.responsibility_get_pid_responsible_for_pid(int(pid)) == app_pid}

def measure(app_pid):
    app, helpers = footprint_mb(app_pid), {}
    for pid, name in helper_processes(app_pid).items():
        if (size := footprint_mb(pid)) is not None:
            helpers[name] = helpers.get(name, 0) + size
    return {"app": app, "helpers": helpers, "total": app + sum(helpers.values())}

# A page script that shows `count` sample profiles, only in the page (the tray's "vpn-changed" event).
def sample_rows_script(count):
    profiles = [{"id": f"Sample-{index:03}", "status": {"kind": "off"}, "dnsServers": [], "skippedRoutes": [],
                 "domains": [{"domain": f"s{index}.example.com", "source": "company", "enabled": True}]}
                for index in range(count)]
    view = json.dumps({"error": None, "importing": False, "profiles": profiles})
    return f"window.__TAURI_INTERNALS__.invoke('plugin:event|emit', {{event: 'vpn-changed', payload: {view}}})"

# Runs the app through all states one time and gives {state name: measurement}.
def one_run(settle, app_bundle, sample_rows):
    # Not AppSession: `open -n -g` starts the app as Finder does, so macOS makes the app (not this terminal) responsible for its helpers.
    pipe_path = os.path.join(tempfile.mkdtemp(), "actions")
    os.mkfifo(pipe_path)
    subprocess.Popen(["open", "-n", "-g", "--stdin", pipe_path, "--env", "WARREN_AUTOMATION=1", "-a", app_bundle, "--args", "--hidden"])
    actions = open(pipe_path, "w")
    app_pid = int(run("pgrep", "-n", "-f", app_bundle))
    states = {}

    def step(state, action=None, wait=0):
        if action:
            actions.write(action + "\n")
            actions.flush()
        time.sleep(wait)
        if state:
            states[state] = measure(app_pid)

    try:
        step("1 tray only, window never opened", wait=8)
        step("2 window open, data loaded", "open-window", 10)
        assert states["2 window open, data loaded"]["helpers"], "the web view did not start"
        if sample_rows:
            step(f"2b window open, {sample_rows} sample rows", "eval " + sample_rows_script(sample_rows), 10)
        # The app saves each theme change, so give the user's setting back after.
        theme_before = open(THEME_FILE).read().strip() if os.path.exists(THEME_FILE) else "system"
        step(None, "theme:dark", 2)
        step("3 window open, after two theme toggles", "theme:light", 2)
        step(None, f"theme:{theme_before}", 1)
        step("4 window closed, after 5 s", "close-window", 5)
        step(f"5 window closed, after {settle} s", wait=settle - 5)
        step("6 window opened again", "open-window", 10)
        step(f"7 window closed again, after {settle} s", "close-window", settle)
        helper_pids = list(helper_processes(app_pid))
        step(None, "quit", 3)
        assert footprint_mb(app_pid) is None, "the app did not quit"
        alive = [pid for pid in helper_pids if footprint_mb(pid) is not None]
        assert not alive, f"helper processes are still alive after quit: {alive}"
    finally:
        if footprint_mb(app_pid) is not None:
            os.kill(app_pid, 9)
    return states

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--settle", type=int, default=60, help="seconds to wait after a close")
    parser.add_argument("--json", help="file to write the raw measurements to")
    parser.add_argument("--app", default=f"{RELEASE}/bundle/macos/Warren.app", help="the app bundle to measure")
    parser.add_argument("--rows", type=int, default=0, help="also measure with this many sample rows")
    arguments = parser.parse_args()
    runs = []
    for index in range(arguments.runs):
        runs.append(one_run(arguments.settle, os.path.abspath(arguments.app), arguments.rows))
        print(f"run {index + 1} done", flush=True)
    if arguments.json:
        with open(arguments.json, "w") as file:
            json.dump(runs, file, indent=1)

    print("\n| State | Total MiB, median (range) | Tray process | Window process and web view helpers (median MiB) |\n|---|---|---|---|")
    for state in runs[0]:
        totals = [result[state]["total"] for result in runs]
        names = sorted({name for result in runs for name in result[state]["helpers"]})
        helpers = ", ".join(f"{name.replace('com.apple.WebKit.', '').replace('warren', 'window process')} "
                            f"{statistics.median(result[state]['helpers'].get(name, 0) for result in runs):.1f}" for name in names)
        print(f"| {state} | {statistics.median(totals):.1f} ({min(totals):.1f} to {max(totals):.1f}) "
              f"| {statistics.median(result[state]['app'] for result in runs):.1f} | {helpers or 'none'} |")

if __name__ == "__main__":
    main()
