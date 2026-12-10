#!/bin/sh
# Installs or updates Warren: macOS on Apple silicon; Linux (amd64) with Ubuntu 24.04+ or Debian 13 (.deb), Fedora 43+
# (.rpm), Silverblue or Bazzite (rpm-ostree). Example: curl -fsSL https://warren.naru.fyi | sh (or wget -qO- ... | sh).
# macOS does not open an unsigned app that a browser downloads; curl does not mark it. All work is in functions and the
# last line starts it, so a cut download runs nothing.
set -eu
BASE="${WARREN_BASE:-https://warren.naru.fyi}"

say() { printf '%s\n' "$@"; } # One line for each argument.
fail() { printf 'Warren: %s\n' "$*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }
# Runs a command as root: with sudo, or as it is when this script already runs as root.
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }

# Downloads the newest package ("mac", "linux-deb" or "linux-rpm") to a file and checks its SHA-256: download mac "$WORK/a.zip"
download() {
  say "Downloading Warren..."
  if has curl; then get="curl -fsSL" save="curl -fSL --progress-bar -o"; else get="wget -qO-" save="wget -q --show-progress -O"; fi
  $save "$2" "$BASE/download/$1" || fail "the download failed."
  expected="$($get "$BASE/download/$1.sha256")" || fail "could not get the checksum."
  if has sha256sum; then found="$(sha256sum "$2" | cut -d' ' -f1)"; else found="$(shasum -a 256 "$2" | cut -d' ' -f1)"; fi
  [ "$found" = "$expected" ] || fail "the download is damaged (checksum does not match). Try again."
}

# Installs Warren.app in /Applications and opens it. TinyTunl is the old name: remove it when no teammate has it.
install_mac() {
  [ "$(uname -m)" = arm64 ] || fail "Warren needs a Mac with Apple silicon (M1 or newer)."
  [ -w /Applications ] || fail "this user cannot write to /Applications. Use an admin account."
  download mac "$WORK/warren.zip"
  ditto -x -k "$WORK/warren.zip" "$WORK/app"
  [ -d "$WORK/app/Warren.app" ] || fail "the download has no Warren.app."
  codesign --verify --strict "$WORK/app/Warren.app" 2>/dev/null || fail "the app in the download is damaged."
  pkill -x 'warren|tinytunl' 2>/dev/null || true # pkill fails when neither app runs.
  rm -rf /Applications/TinyTunl.app /Applications/Warren.app
  mv "$WORK/app/Warren.app" /Applications/
  xattr -dr com.apple.quarantine /Applications/Warren.app 2>/dev/null || true # Only for safety.
  open /Applications/Warren.app
  say "Warren is installed and runs. Find its icon (a rabbit in a circle) in the menu bar." \
    "The first time you connect a VPN, the system asks for your password. This installs the VPN helper."
}

# Stops when systemd-resolved does not answer the names of this system: Warren gives each VPN its company
# domains through it. The script does not turn it on, because that changes how the whole system finds names.
check_dns() {
  systemctl is-active --quiet systemd-resolved 2>/dev/null &&
    grep -Eq '^nameserver[[:space:]]+127\.0\.0\.5[34]([[:space:]]|$)' /etc/resolv.conf 2>/dev/null && return
  say "Warren needs systemd-resolved for company names, and this system does not use it yet." \
    "Ubuntu and Fedora use it from the start. To turn it on (this changes how the whole system" \
    "finds names), run these commands, then run the install command again:" ""
  if [ "$1" = deb ]; then say "  sudo apt-get install systemd-resolved"; fi
  say "  sudo systemctl enable --now systemd-resolved" "  sudo ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf"
  exit 1
}

# Installs the .deb with apt, which also installs OpenVPN and the other parts Warren needs.
# apt reads the package as its own user (_apt). noninteractive: the terminal is busy with this script.
install_deb() {
  chmod 755 "$WORK"
  download linux-deb "$WORK/warren.deb"
  chmod 644 "$WORK/warren.deb"
  pkill -x tinytunl 2>/dev/null || true
  old="$(dpkg -S /usr/bin/tinytunl 2>/dev/null | cut -d: -f1)" || old=""
  if [ -n "$old" ]; then as_root env DEBIAN_FRONTEND=noninteractive apt-get remove -q -y "$old" </dev/null; fi
  # A list that is too old can name OpenVPN versions that are no longer on the server.
  as_root apt-get update -q </dev/null >/dev/null || say "apt could not update its package lists. Warren tries to install anyway."
  as_root env DEBIAN_FRONTEND=noninteractive apt-get install -q -y "$WORK/warren.deb" </dev/null ||
    fail "apt could not install Warren. Warren needs Ubuntu 24.04 or newer, or Debian 13."
}

# Installs the .rpm with dnf, which also installs OpenVPN and the other parts Warren needs.
install_rpm() {
  download linux-rpm "$WORK/warren.rpm"
  as_root dnf install -y "$WORK/warren.rpm" </dev/null || fail "dnf could not install Warren. Warren needs Fedora 43 or newer."
}

# Adds the .rpm to the image of Silverblue, Bazzite and other rpm-ostree systems. A new install goes live
# at once. An update replaces the package in the next image, so it needs a restart.
install_ostree() {
  download linux-rpm "$WORK/warren.rpm"
  if rpm -q warren >/dev/null 2>&1; then
    as_root rpm-ostree uninstall warren --install "$WORK/warren.rpm" </dev/null || fail "rpm-ostree could not update Warren."
    say "Restart the computer to finish the update of Warren."
    exit 0
  fi
  as_root rpm-ostree install --apply-live "$WORK/warren.rpm" </dev/null || fail "rpm-ostree could not install Warren."
  as_root systemctl enable --now warren-vpnd.socket # rpm-ostree does not run the package setup live.
}

# GNOME shows tray icons only with the AppIndicator extension. Ubuntu has it on. On other systems
# (Fedora), the package brings the extension, and this turns it on for the user.
enable_tray() {
  case "${XDG_CURRENT_DESKTOP:-}" in *GNOME*) ;; *) return ;; esac
  # /etc/os-release is shell code, so the command substitution reads it in a subshell.
  [ "$(. /etc/os-release 2>/dev/null && printf '%s' "${ID:-}")" = ubuntu ] && return
  if has gnome-extensions && gnome-extensions enable appindicatorsupport@rgcjonas.gmail.com 2>/dev/null; then
    say "If you do not see the Warren icon in the top bar, log out and in once."
  else
    say "To see the Warren icon in the top bar, install the GNOME extension" "\"AppIndicator and KStatusNotifierItem Support\"."
  fi
}

# Installs Warren with the package type of this system and starts it.
install_linux() {
  [ "$(uname -m)" = x86_64 ] || fail "Warren for Linux is made for amd64 (x86_64) only. This machine is $(uname -m)."
  if [ "$(id -u)" != 0 ] && ! has sudo; then fail "this system has no sudo. Run the command as root."; fi
  if [ -e /run/ostree-booted ]; then kind=ostree
  elif has apt-get; then kind=deb
  elif has dnf; then kind=rpm
  else fail "this system has neither apt nor dnf. Warren for Linux is for Ubuntu, Debian and Fedora."
  fi
  check_dns "$kind"
  pkill -x warren 2>/dev/null || true
  if [ "$(id -u)" != 0 ]; then say "Installing. sudo asks for your password."; fi
  "install_$kind"
  if [ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ]; then say "Warren is installed. Start it from the app list on your desktop."; return; fi
  enable_tray
  setsid warren >/dev/null 2>&1 & # setsid lets Warren live on after this terminal closes.
  say "Warren is installed and runs. Find its icon (a rabbit in a circle) in the top bar."
}

main() {
  WORK="$(mktemp -d)"
  trap 'rm -rf "$WORK"' EXIT
  case "$(uname -s)" in Darwin) install_mac ;; Linux) install_linux ;; *) fail "Warren runs on macOS and Linux only." ;; esac
}

main "$@"
