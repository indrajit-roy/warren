# Architecture & Platform Internals

This document covers Warren's two-process design, VPN helper architecture, automation channel, and platform-specific details for macOS and Linux. For the original VPN design rationale, see [`vpn-plan.md`](./vpn-plan.md).

## Two-Process Desktop Model

Warren ships as a single binary that runs in two distinct modes:

```text
tray process (lives for the whole app, ~17 MiB)
  owns: tray icon, native menu, theme state, theme file, VPN helper connection
  never creates a WebView
      │  line-delimited pipe (apps/desktop/src-tauri/src/protocol.rs)
      ▼
window process (lives only while the window is open)
  owns: main window, WebView, Expo / React Native Web UI
  exits completely when the window closes
```

| File | Responsibility |
| :--- | :--- |
| `apps/desktop/src-tauri/src/lib.rs` | Selects process mode from CLI arguments (`--hidden`, `--window <theme>`). |
| `apps/desktop/src-tauri/src/tray.rs` | Tray process: native menu, theme persistence, window process lifecycle. |
| `apps/desktop/src-tauri/src/window.rs` | Window process: WebView window, `get_theme` and `set_theme` Tauri commands. |
| `apps/desktop/src-tauri/src/protocol.rs` | Pipe protocol messages: `theme <setting>`, `focus`, `close`, `eval`. |
| `packages/core/src/theme-store.ts` | MobX store mirroring the core theme setting. |

Application state lives in MobX stores under `packages/core`; UI components hold only local display state.

### Key Design Decisions

- **Native tray menu:** Uses the OS native menu with no WebView, keeping menu interaction near-zero cost.
- **App-scoped theme:** Theme (`light`, `dark`, or `system`) applies only to Warren and stays synchronized between the tray menu and main window. Defaults to `system` on first launch and is persisted to `~/Library/Application Support/dev.warren.mvp/theme` (macOS) or `~/.config/dev.warren.mvp/theme` (Linux).
- **Close vs. Quit:** Closing the window terminates the window process and hides the Dock icon while keeping the tray alive. Quitting stops both processes.
- **Startup mode:** Opens the window by default; pass `--hidden` to start tray-only (e.g., for launch at login).

## VPN Architecture

```text
window ──pipe──▶ tray process ──socket──▶ root helper (warren-vpnd) ──▶ openvpn (one per profile)
```

| Component | Responsibility |
| :--- | :--- |
| `vpn-helper/` | Root daemon `warren-vpnd`. Spawns `openvpn`, manages split-DNS rules and tunnel routes. Socket-activated via `launchd` (macOS) or `systemd` (Linux); exits when no tunnels are active and no clients are connected. |
| `apps/desktop/src-tauri/src/vpn.rs` | Tray-side VPN manager: company domain list (`apps/desktop/src-tauri/mock/vpn-domains.json`), user edits, and IPC with `warren-vpnd`. |
| `packages/core/src/vpn-store.ts`, `apps/expo/src/features/vpn/VpnSection.tsx` | VPN state store and UI section. |

### How Tunnels Work

- **Pritunl links:** The tray process fetches temporary `pritunl://host/ku/...` links via system `curl` (verifying TLS certificates), extracts the server name from the Pritunl header, and runs the same validation as imported `.ovpn` files.
- **Split DNS:** For each connected profile, `warren-vpnd` installs a scoped DNS rule routing only that profile's domains to the tunnel's DNS server. Default system DNS is never modified. Inspect active rules with `scutil --dns` (macOS) or `resolvectl domain` (Linux).
- **Split routing:** Routes are added explicitly by the helper. Any route overlapping Tailscale (`100.64.0.0/10`) is skipped, and default-gateway traffic is never redirected into the VPN.
- **Security model:** `warren-vpnd` accepts only a fixed set of commands from the active console/seat user. Every line of an `.ovpn` profile is checked against an allowlist of safe directives so profiles cannot execute arbitrary scripts or binaries.

### Local Helper Commands (macOS)

```sh
cargo build --release --manifest-path vpn-helper/Cargo.toml
sudo scripts/install_vpn_helper.sh
sudo python3 scripts/check_vpn_helper.py --profile NAME FILE.ovpn DOMAIN TEST_HOST [--profile ...]
python3 scripts/check_vpn_app.py --profile NAME FILE.ovpn DOMAIN TEST_HOST --profile ...
sudo scripts/uninstall_vpn_helper.sh   # removes helper, tunnels, DNS rules, and saved profiles
```

## macOS vs. Linux Comparison

The tray process, window process, IPC pipe, UI, and VPN logic are shared across macOS and Linux. Only the OS-specific backend in `vpn-helper/src/system/` (`macos.rs` and `linux.rs`) differs.

| Area | macOS | Linux |
| :--- | :--- | :--- |
| Helper activation | `launchd` socket | `systemd` socket (`warren-vpnd.socket`) |
| Active desktop user check | Owner of `/dev/console` | Active session user on `seat0` (`logind`) |
| Split DNS | `scutil` (one rule per profile) | `systemd-resolved` (`~domain` rules on tunnel interface) |
| Routes | `route add` | `ip route add ... dev tunN` |
| OpenVPN binary | Bundled custom build (OpenSSL, LZO, LZ4) | System package (2.6+, with DCO disabled) |
| Helper installation | Admin password prompt (`osascript`) on first connect | Installed by `.deb`/`.rpm` (`/usr/libexec/warren/`, `/usr/lib/systemd/system/`) |
| Distribution package | `.zip` containing `Warren.app` | `.deb` and `.rpm` (built on Ubuntu 24.04 / glibc 2.39; static musl helper) |
| Tray icon | Black template icon (OS-tinted) | White icon (`icons/tray-linux.png`); black (`icons/tray-linux-black.png`) when the desktop is light, except on GNOME, whose top bar is always dark. The rabbit turns green while a tunnel is connected |

### Linux Implementation Notes

- **Tested targets:** Built and verified on Ubuntu 26.04 (GNOME on Wayland). Packages install cleanly on Ubuntu 24.04/26.04, Debian 13, and Fedora 43/45 via `scripts/check_install_linux.sh` (tunnels & DNS verified on all except Fedora 45 under Rosetta due to systemd 262).
- **`systemd-resolved` requirement:** Split DNS requires `/etc/resolv.conf` to point to the `systemd-resolved` stub (`127.0.0.53`). Ubuntu and Fedora enable this by default; Debian, Arch, and openSUSE do not. Both the installer and helper check this and print exact enablement commands rather than mutating system DNS silently. If a DNS rule fails to apply, the tunnel is torn down so "Connected" always guarantees company domain resolution works.
- **OpenVPN DCO disabled:** OpenVPN 2.6+ on Linux can use kernel Data Channel Offload (DCO), which leaves stale interfaces/routes if killed and does not support AES-128-CBC used by company profiles. The helper passes `--disable-dco`.
- **OpenVPN 2.6 vs. 2.7:** OpenVPN 2.7 introduces a built-in DNS script that overwrites global DNS; the helper passes `--dns-updown disable` when running on 2.7+ (omitted on 2.6 where the flag is unsupported).
- **Theme on Linux:** WebKitGTK treats any GTK theme ending in `-dark` (e.g., `Yaru-dark`) as dark regardless of Tauri's prefer-dark flag. In light mode, the window process overrides its own GTK theme to the light variant.
- **Fonts & icons:** Expo text styles use `uiFont` (`apps/expo/src/common/styles.ts`) starting with `system-ui` so Linux renders GNOME's system font instead of falling back to Nimbus Sans. The theme toggle icon (`ThemeIcon.tsx`) is custom-drawn to avoid clipped fallback glyphs.
- **GNOME tray icon:** Requires the AppIndicator extension (preinstalled on Ubuntu; bundled and enabled by the `.rpm`/installer on Fedora, requiring one logout/login).
- **Immutable distros (Silverblue / Bazzite):** The installer uses `rpm-ostree install --apply-live` so initial installation works immediately; updates take effect on the next reboot. (Not yet tested on bare metal.)
- **Uninstall:** `sudo apt remove warren` or `sudo dnf remove warren` stops and removes the helper. `sudo apt purge warren` also deletes saved profiles and private keys in `/var/lib/warren`.

### Building & Checking on Linux

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev musl-tools openvpn
rustup target add x86_64-unknown-linux-musl

vp install
vp run app:build   # outputs .deb and .rpm in apps/desktop/src-tauri/target/release/bundle/

# Optional: test a locally built helper without installing the package
sudo bash scripts/install_vpn_helper_linux.sh
python3 scripts/check_app.py
python3 scripts/check_vpn_app.py --profile NAME FILE.ovpn DOMAIN TEST_HOST --profile ...
sudo python3 scripts/check_vpn_helper.py --profile NAME FILE.ovpn DOMAIN TEST_HOST [--profile ...]
sudo bash scripts/uninstall_vpn_helper_linux.sh
```

Run UI checks inside an active desktop session. Over SSH, export the session environment variables:

```sh
WAYLAND_DISPLAY=wayland-0 DISPLAY=:0 XDG_RUNTIME_DIR=/run/user/$UID DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$UID/bus
```

## Automation Channel

When `WARREN_AUTOMATION` is set in the environment, the tray process accepts newline-delimited commands on `stdin`:

- `open-window`
- `close-window`
- `theme:<light|dark|system>`
- `quit`
- `eval <script>` (evaluates JS in the window WebView)

End-to-end checks (`vp run app:check`) and memory benchmarks (`vp run app:bench`) drive the app through this channel. When `WARREN_AUTOMATION` is unset, `stdin` is ignored.
