#!/bin/sh
# Installs Warren, or updates it to the newest version.
# macOS: a Mac with Apple silicon. Linux: Ubuntu 26.04 or newer (amd64).
# Example: curl -fsSL https://warren.naru.fyi | sh
#
# macOS marks files that browsers and Slack download, and it does not open an unsigned app with
# that mark. curl does not add the mark, so the app opens with no extra step.
#
# All work is in functions, and the last line starts it. So the shell reads the whole script from
# curl before it runs anything, and a cut download does nothing.
set -eu

BASE="${WARREN_BASE:-https://warren.naru.fyi}"

# Writes a line for the person.
say() {
  printf '%s\n' "$*"
}

# Writes an error and stops.
fail() {
  printf 'Warren: %s\n' "$*" >&2
  exit 1
}

# Downloads the newest package for one system ("mac" or "linux") to a file and checks its SHA-256.
# Example: download mac "$WORK/warren.zip"
download() {
  say "Downloading Warren..."
  curl -fSL --progress-bar -o "$2" "$BASE/download/$1" || fail "the download failed."
  expected="$(curl -fsSL "$BASE/download/$1.sha256")" || fail "could not get the checksum."
  if command -v sha256sum >/dev/null 2>&1; then
    found="$(sha256sum "$2" | cut -d' ' -f1)"
  else
    found="$(shasum -a 256 "$2" | cut -d' ' -f1)"
  fi
  [ "$found" = "$expected" ] || fail "the download is damaged (checksum does not match). Try again."
}

# Installs Warren.app in /Applications and opens it.
install_mac() {
  [ "$(uname -m)" = arm64 ] || fail "Warren needs a Mac with Apple silicon (M1 or newer)."
  [ -w /Applications ] || fail "this user cannot write to /Applications. Use an admin account."
  download mac "$WORK/warren.zip"
  ditto -x -k "$WORK/warren.zip" "$WORK/app"
  [ -d "$WORK/app/Warren.app" ] || fail "the download has no Warren.app."
  codesign --verify --strict "$WORK/app/Warren.app" 2>/dev/null || fail "the app in the download is damaged."
  # pkill gives an error when the app does not run. That is not a failure here.
  pkill -x warren 2>/dev/null || true
  # TinyTunl is the old name of the app. Remove these lines when no teammate has it.
  pkill -x tinytunl 2>/dev/null || true
  rm -rf /Applications/TinyTunl.app
  rm -rf /Applications/Warren.app
  mv "$WORK/app/Warren.app" /Applications/
  # Only for safety: curl does not add the mark.
  xattr -dr com.apple.quarantine /Applications/Warren.app 2>/dev/null || true
  open /Applications/Warren.app
  say "Warren is installed and runs. Find its icon (a rabbit in a circle) in the menu bar."
}

# Installs the .deb with apt (which also installs OpenVPN 2.7) and starts Warren.
install_linux() {
  command -v apt-get >/dev/null 2>&1 || fail "this system has no apt. Warren for Linux is a .deb for Ubuntu 26.04 or newer."
  arch="$(dpkg --print-architecture)"
  [ "$arch" = amd64 ] || fail "Warren for Linux is made for amd64 only. This machine is $arch."
  # apt reads the package as its own user (_apt), so that user must be able to open the folder.
  chmod 755 "$WORK"
  download linux "$WORK/warren.deb"
  chmod 644 "$WORK/warren.deb"
  pkill -x warren 2>/dev/null || true
  say "Installing. sudo asks for your password."
  # TinyTunl is the old name of the app. Remove these lines when no teammate has it.
  pkill -x tinytunl 2>/dev/null || true
  old="$(dpkg -S /usr/bin/tinytunl 2>/dev/null | cut -d: -f1)" || old=""
  if [ -n "$old" ]; then
    sudo env DEBIAN_FRONTEND=noninteractive apt-get remove -q -y "$old" </dev/null
  fi
  # noninteractive: apt asks no questions, because the terminal is busy with this script.
  sudo env DEBIAN_FRONTEND=noninteractive apt-get install -q -y "$WORK/warren.deb" </dev/null ||
    fail "apt could not install Warren. Warren needs OpenVPN 2.7 or newer, which comes with Ubuntu 26.04 and newer."
  if [ -n "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ]; then
    # setsid lets Warren live on after this terminal closes.
    setsid warren >/dev/null 2>&1 &
    say "Warren is installed and runs. Find its icon (a rabbit in a circle) in the top bar."
  else
    say "Warren is installed. Start it from the app list on your desktop."
  fi
}

main() {
  WORK="$(mktemp -d)"
  trap 'rm -rf "$WORK"' EXIT
  case "$(uname -s)" in
    Darwin) install_mac ;;
    Linux) install_linux ;;
    *) fail "Warren runs on macOS and Linux only." ;;
  esac
  say "The first time you connect a VPN, the system asks for your password. This installs the VPN helper."
}

main "$@"
