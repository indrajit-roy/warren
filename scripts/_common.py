# Shared parts of the Warren check scripts: paths, the app automation session and system lookups.
import argparse, ctypes, json, os, pathlib, subprocess, sys, time

IS_LINUX = sys.platform.startswith("linux")
IS_ROOT = os.geteuid() == 0
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
RELEASE = os.path.join(ROOT, "apps/desktop/src-tauri/target/release")
LIBC = ctypes.CDLL(None)
# The system OpenVPN can also run for other VPNs, so on Linux OpenVPN is matched by the folder of our profiles.
APP_BINARY, CONFIG_DIR, SOCKET_PATH, HELPER_PATTERN, OPENVPN_PATTERN, TUNNEL_PREFIX = (
    f"{RELEASE}/warren", os.path.expanduser("~/.config/dev.warren.mvp"), "/run/warren-vpn.sock",
    "libexec/(warren/)?warren-vpnd$", "openvpn --config /var/lib/warren/profiles/", "tun",
) if IS_LINUX else (
    f"{RELEASE}/bundle/macos/Warren.app/Contents/MacOS/warren", os.path.expanduser("~/Library/Application Support/dev.warren.mvp"),
    "/var/run/warren-vpn.sock", "PrivilegedHelperTools/dev.warren.vpnd$", "Warren/bin/openvpn", "utun",
)

def run(*command, input=None):
    return subprocess.run(command, input=input, capture_output=True, text=True).stdout

# Runs the release app in automation mode. Example: with AppSession() as app: app.send("quit")
class AppSession:
    def __enter__(self):
        env = {**os.environ, "WARREN_AUTOMATION": "1"}
        self.process = subprocess.Popen([APP_BINARY], stdin=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
        return self

    def __exit__(self, *_):
        if self.process.poll() is None:
            self.process.kill()

    # Sends one automation line (an action name, or "eval <script>"), then waits.
    def send(self, line, wait=1.5):
        self.process.stdin.write(line + "\n")
        self.process.stdin.flush()
        time.sleep(wait)

    def click(self, element, wait=1.5):
        self.send(f"eval {element}.click()", wait)

    # Gives the value of a script expression in the page. Example: app.report("[1, 2]")
    def report(self, expression):
        self.send(f"eval window.__TAURI_INTERNALS__.invoke('report', {{text: JSON.stringify({expression})}})", 0)
        # On Linux, GTK and WebKit also write warnings to standard error. The report is the first JSON line.
        while not (line := self.process.stderr.readline()).startswith(("{", "[")):
            assert line, "the app ended before the page sent its report"
        return json.loads(line)

def pgrep(pattern, option="-f"):
    return [int(pid) for pid in run("pgrep", option, pattern).split()]

def wait_until(condition, what, timeout=45):
    deadline = time.time() + timeout
    while not condition():
        if time.time() > deadline:
            raise AssertionError(what)
        time.sleep(1)

# True when the system resolver finds the host. `flush` (needs root) empties the DNS cache first.
def resolves(host, flush=IS_ROOT):
    if IS_LINUX:
        if flush:
            run("resolvectl", "flush-caches")
        return subprocess.run(["getent", "ahostsv4", host], capture_output=True).returncode == 0
    if flush:
        run("dscacheutil", "-flushcache")
        run("killall", "-HUP", "mDNSResponder")
        time.sleep(1.5)
    return "ip_address" in run("dscacheutil", "-q", "host", "-a", "name", host)

# Reads the repeated `--profile NAME OVPN_FILE DOMAIN TEST_HOST` option, as a list of 4-item lists.
def parse_profiles():
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", nargs=4, action="append", required=True, metavar=("NAME", "OVPN_FILE", "DOMAIN", "TEST_HOST"))
    return parser.parse_args().profile

def read_profile(path):
    return pathlib.Path(path).expanduser().read_text()

# Memory of a process in MiB, or None when it is gone: macOS physical footprint (Activity Monitor), Linux Pss.
def footprint_mb(pid):
    if IS_LINUX:
        try:
            with open(f"/proc/{pid}/smaps_rollup") as rollup:
                return next(int(line.split()[1]) for line in rollup if line.startswith("Pss:")) / 1024
        except (OSError, StopIteration):
            return None
    # rusage_info_v2 is a 16-byte uuid and 18 counters; counter 8, phys_footprint, is item 9 here.
    info = (ctypes.c_uint64 * 20)()
    return info[9] / (1024 * 1024) if LIBC.proc_pid_rusage(pid, 2, info) == 0 else None
