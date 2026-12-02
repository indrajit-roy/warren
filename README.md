# Warren MVP

A tray app made with Tauri 2, Expo (React Native Web) and MobX. It connects company VPN profiles,
and it keeps memory low when only the tray is active. Teammates install it from
https://warren.naru.fyi (see "Releases and the download site").

## What it does

- **Tray menu** (native, no web view): Open Warren, Dark Mode (a check item), Quit.
- **Main window**: the VPN profiles with their domains, and a button that toggles light and dark
  mode.
- The theme setting (light, dark or system) is the same in the tray and the window. A change in
  one shows in the other.
- The red close button ends the window process. The Dock icon goes away and the tray stays.
- Quit stops the tray process and the window process.

## Architecture

One program runs as two processes.

```
tray process (lives for the whole app, about 17 MiB)
  owns: tray icon, native menu, theme, theme file
  never makes a web view
      |  pipe, one text line for each message (apps/desktop/src-tauri/src/protocol.rs)
      v
window process (lives only while the window is open, about 92 MiB with its helpers)
  owns: main window, web view, React app
  ends when the window closes
```

| File                                          | Job                                                                          |
| --------------------------------------------- | ---------------------------------------------------------------------------- |
| `apps/desktop/src-tauri/src/lib.rs`           | Picks the mode from the arguments (`--hidden`, `--window <theme>`).          |
| `apps/desktop/src-tauri/src/tray.rs`          | Tray process: menu, theme state, start and stop of the window process.       |
| `apps/desktop/src-tauri/src/window.rs`        | Window process: the window, the `get_theme` and `set_theme` commands.        |
| `apps/desktop/src-tauri/src/protocol.rs`      | The messages on the pipe: `theme <setting>`, `focus`, `close`, `eval`.       |
| `packages/core/src/theme-store.ts`            | MobX store that mirrors the theme setting of the core.                       |

App state is in the MobX stores of `packages/core`. Components keep only local display state.

### Why two processes

The first version used one process, and it destroyed the window on close. One measured run:

| State                           | One process  | Two processes |
| ------------------------------- | ------------ | ------------- |
| Tray only, window never opened  | 17.3 MiB     | 17.0 MiB      |
| Window open                     | 82.7 MiB     | 109.2 MiB     |
| Window closed, after 5 s        | 70.3 MiB     | 17.0 MiB      |
| Window closed, after 20 to 30 s | 50 to 63 MiB | 17.0 MiB      |

With one process, the system web view keeps its GPU and network helper processes after the window
is gone, and the app process itself stays at 29 MiB. With two processes, the end of the window
process gives all of that memory back at once. The cost is about 27 MiB more while the window is
open.

### Decisions

- **The tray menu is a native menu.** It needs no web view, so it costs almost nothing to open.
  A custom tray panel made with web technology would cost about as much as the main window.
- **"Theme" means the theme of this app.** The app does not change the theme of the system.
- **The theme setting is light, dark or system.** With "system", the app has the theme of the
  system and changes when the system changes. This is the setting at first launch. The app keeps
  the user's choice in `~/Library/Application Support/dev.warren.mvp/theme` (on Linux,
  `~/.config/dev.warren.mvp/theme`).
- **The app opens the window at start.** `--hidden` starts the tray only (for launch at login).

## VPN

The app runs OpenVPN profiles (for example from Pritunl) and keeps company names apart from all
other names, so it works together with Tailscale. The plan and its reasons are in `docs/vpn-plan.md`.

```
window  --pipe-->  tray process  --socket-->  root helper  -->  openvpn (one for each profile)
```

| Part                                                            | Job                                                                                                                                                                                                     |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `vpn-helper/`                                                   | Root helper `warren-vpnd`. It runs `openvpn`, and it owns the DNS rule and the routes of each tunnel. launchd (or systemd on Linux) starts it on demand, and it exits when no tunnel is up and no client is connected. |
| `apps/desktop/src-tauri/src/vpn.rs`                             | Tray process side: the company domain list (`apps/desktop/src-tauri/mock/vpn-domains.json`), the user's changes, and the link to the helper.                                                            |
| `packages/core/src/vpn-store.ts`, `apps/expo/src/features/vpn/VpnSection.tsx` | The VPN section of the window.                                                                                                                                                                          |

- **Tray menu**: one check item for each profile. Many profiles can be on together.
- **Window**: connect and disconnect, add a profile (from a Pritunl link or an `.ovpn` file), remove a
  profile, and edit the domain list of each profile.
- **Pritunl link**: the tray process downloads the profiles of a temporary link
  (`pritunl://host/ku/...`) with the `curl` of the system, which checks the server's certificate. Each
  profile gets the server name from its Pritunl header, and passes the same check as a file.
- **Split DNS**: for each connected profile, the helper adds one rule to the temporary system
  settings: "names that end in these domains go to the DNS server of this tunnel". It never changes
  the default DNS. See the rules with `scutil --dns` (on Linux, `resolvectl domain`).
- **Routes**: the helper adds the routes itself. It skips a route that overlaps Tailscale
  (`100.64.0.0/10`), and it never sends all traffic through the VPN.
- **Safety**: the helper accepts a fixed list of commands, only from the user at the screen. It
  checks each line of a profile against a list of allowed settings, so a profile cannot run a program.

Install and check (macOS):

```
cargo build --release --manifest-path vpn-helper/Cargo.toml
sudo scripts/install_vpn_helper.sh
sudo python3 scripts/check_vpn_helper.py --profile NAME FILE.ovpn DOMAIN TEST_HOST [--profile ...]
python3 scripts/check_vpn_app.py --profile NAME FILE.ovpn DOMAIN TEST_HOST --profile ...
sudo scripts/uninstall_vpn_helper.sh    # removes the helper, its tunnels, rules and saved profiles
```

Measured on one Mac, with two tunnels up and the window closed: tray process 14.2 MiB, helper
1.7 MiB, each `openvpn` 3.1 MiB (physical footprint). With the VPN off, the helper does not run.

## Memory benchmark

These values were measured with the first window page (React with Vite), which was removed when
the Expo page became the only window page. Run the benchmark again for current values.

`vp run app:bench` (5 runs, release build, started with `open` as the Finder does). The value is
the physical footprint, which is the "Memory" value in Activity Monitor. It is the sum of the tray
process, the window process, and each helper process that macOS starts for them.

| State                                  | Total MiB, median (range) | Tray process | Window process and helpers (median MiB)                                                             |
| -------------------------------------- | ------------------------- | ------------ | --------------------------------------------------------------------------------------------------- |
| 1 Tray only, window never opened       | 17.0 (17.0 to 17.5)       | 15.1         | system helper 2.0                                                                                   |
| 2 Window open, data loaded             | 109.2 (107.6 to 109.6)    | 15.0         | window process 27.1, WebContent 26.3, GPU 26.1, Networking 5.9, audio helper 5.1, system helper 4.0 |
| 3 Window open, after two theme toggles | 113.7 (101.2 to 117.6)    | 15.0         | window process 28.0, WebContent 25.2, GPU 30.2, Networking 5.9, audio helper 5.1, system helper 4.0 |
| 4 Window closed, after 5 s             | 17.0 (16.6 to 17.2)       | 15.0         | system helper 2.0                                                                                   |
| 5 Window closed, after 30 s            | 17.0 (16.6 to 17.2)       | 15.0         | system helper 2.0                                                                                   |
| 6 Window opened again                  | 109.6 (97.8 to 110.2)     | 15.0         | as state 2                                                                                          |
| 7 Window closed again, after 30 s      | 17.0 (16.6 to 17.1)       | 15.0         | system helper 2.0                                                                                   |

Raw values: `docs/memory-runs.json`.

Limits of these numbers:

- The screen was locked during the runs. The GPU helper can use more memory when the window is
  drawn on a screen that is on.
- The open tray menu was not measured, because the script cannot open it without clicks on the
  screen. It is a native menu and makes no web view.
- macOS on Apple silicon only. For Linux, see [Linux](#linux). Windows was not built or measured.
- The page is small. A real app with more screens uses more memory in the WebContent process.

## Commands

| Command                                  | What it does                                                                   |
| ---------------------------------------- | ------------------------------------------------------------------------------ |
| `vp install`                             | Installs the packages.                                                         |
| `vp run app:dev`                         | Runs the app in development mode.                                              |
| `vp run app:build`                       | Builds `apps/desktop/src-tauri/target/release/bundle/macos/Warren.app`. |
| `vp run app:install`                     | Builds the app, installs it on this machine and starts it (macOS and Linux).  |
| `vp run app:package`                     | Builds the app and puts the zip (macOS) in `dist/`. |
| `vp run app:package:linux`               | Builds the `.deb` and `.rpm` in an Ubuntu 24.04 container and puts them in `dist/`. |
| `bash scripts/check_install_linux.sh`    | Checks the install command with the Linux packages on fresh Ubuntu, Debian and Fedora containers (macOS). With `--tunnel`, also real tunnels and DNS rules against a test VPN server. With `--live`, the published site in place of a local copy. |
| `vp run app:publish`                     | Publishes `dist/` on https://warren.naru.fyi. |
| `vp run web:dev`                         | Runs the download page. |
| `vp run app:check`                       | End-to-end check of the built app. It needs no screen.                         |
| `vp run app:bench`                       | Memory benchmark of the built app.                                             |
| `cargo test` in `apps/desktop/src-tauri` | Test of the pipe messages.                                                     |

### Layout of the repository

| Folder           | What it holds                                                                |
| ---------------- | ---------------------------------------------------------------------------- |
| `apps/desktop/`  | The Tauri shell: the tray process, the window process and the bundle config. |
| `apps/web/`      | The download site https://warren.naru.fyi: a Svelte page and a Cloudflare Worker. |
| `apps/expo/`     | The Expo app: React Native parts. It can also build for iOS and Android.     |
| `packages/core/` | Shared code of the window page: the stores, the data checks and the colour tokens. |
| `vpn-helper/`    | The root helper.                                                             |

### The window page

The window loads the Expo page (`apps/expo`, React Native Web). `vp run app:dev` runs it with the
Expo dev server, and `vp run app:build` builds it into the app. `vp run typecheck` checks the Expo
page and the download site.

### Releases and the download site

Teammates install Warren from https://warren.naru.fyi with one line:

```
curl -fsSL https://warren.naru.fyi | sh
```

The site is `apps/web`: a Svelte page, and a Cloudflare Worker that serves the page and the
packages. The packages are in the R2 bucket `warren-releases`.

| Path                            | What it gives                                                                  |
| ------------------------------- | ------------------------------------------------------------------------------ |
| `/`                             | The page. When `curl` or `wget` asks, the install script (`apps/web/public/install.sh`). |
| `/latest.json`                  | The newest package for each system, with size and SHA-256, and the notices.     |
| `/download/mac`, `/download/linux`, `/download/linux-rpm` | Goes to the newest zip, `.deb` or `.rpm`. Add `.sha256` for its checksum. |
| `/releases/<version>/...`       | The packages. A published version never changes.                               |
| `/sources/...`                  | The OpenVPN and LZO sources and the license texts (GPLv2 asks for them).        |

The install script works on macOS and Linux. On macOS it downloads with `curl`, which does not add
the "downloaded from the internet" mark, so the unsigned app opens with no extra step. On Linux it
reads the system and installs the `.deb` with apt (Ubuntu 24.04 and newer, Debian 13), the `.rpm`
with dnf (Fedora 43 and newer), or the `.rpm` with rpm-ostree (Silverblue, Bazzite). Before that,
it checks that systemd-resolved answers the names of the system (see [Linux](#linux)). On a Linux
system with no `curl`, `wget -qO- https://warren.naru.fyi | sh` works too. To update, run the same
line again.

To make a release:

1. Raise `version` in `apps/desktop/src-tauri/tauri.conf.json`.
2. On the Mac: `vp run app:package` makes `dist/Warren-<version>-mac-arm64.zip`.
3. On the Mac: `vp run app:package:linux` makes `dist/Warren-<version>-linux-amd64.deb` and
   `dist/Warren-<version>-linux-x86_64.rpm` in an Ubuntu 24.04 container (Apple's `container`
   tool; Docker or Podman on Linux). Then `bash scripts/check_install_linux.sh --tunnel` installs
   them on fresh systems and connects tunnels to a test VPN server. The first run builds a test
   kernel with tun (about 10 minutes).
4. `vp run app:publish` uploads the packages in `dist/`, writes `latest.json`, deploys the site and
   prints the Slack message. It needs a Cloudflare login (`pnpm --filter @warren/web exec wrangler login`) or
   `CLOUDFLARE_API_TOKEN`.

`vp run web:dev` runs the page alone. `pnpm --filter @warren/web run preview` runs the page and the
Worker with a local copy of the bucket.

Release builds (`scripts/build.sh`) replace the home folder in Rust's source paths with `~`, so the
app does not show who built it. `scripts/package.sh` stops when a path is left.

The macOS app includes our OpenVPN build, with OpenSSL, LZO and LZ4 linked into it.
`scripts/openvpn_notices.sh` (run by `build_openvpn.sh`) makes `vendor/openvpn/LICENSES.txt`, which
the app includes, and the source copies that `publish.sh` uploads.

### Automation channel

When the environment variable `WARREN_AUTOMATION` is set, the tray process reads action
names from standard input: `open-window`, `close-window`, `theme:<light|dark|system>`, `quit`, and
`eval <script>` (runs a script in the web page). The check and the benchmark use this. Without the
variable, the app ignores standard input.

## Linux

The same app runs on Linux. It was built and checked on Ubuntu 26.04 with GNOME on Wayland, and
its packages install on fresh Ubuntu 24.04 and 26.04, Debian 13, and Fedora 43 and 45
(`scripts/check_install_linux.sh`). On all of them except Fedora 45, tunnels and DNS rules work
with a test VPN server (`--tunnel`; systemd 262 of Fedora 45 does not start under Rosetta). The
tray process, the window process, the pipe, the pages and the VPN logic are the same as on macOS.
Only the system parts of the helper are different. They are in `vpn-helper/src/system/`
(`macos.rs` and `linux.rs`).

| Part                  | macOS                                     | Linux                                                         |
| --------------------- | ----------------------------------------- | ------------------------------------------------------------- |
| Start of the helper   | launchd socket                            | systemd socket `warren-vpnd.socket`                         |
| User at the screen    | owner of `/dev/console`                   | user of the active session on `seat0` (logind)                |
| Split DNS             | `scutil`, one rule for each profile       | systemd-resolved, `~domain` rules on the tunnel interface     |
| Routes                | `route add`                               | `ip route add ... dev tunN`                                   |
| OpenVPN               | our build, inside the app                 | the system package, version 2.6 or newer, with DCO turned off |
| Install of the helper | admin password dialog (`osascript`) at the first connect | the package: `/usr/libexec/warren/`, units in `/usr/lib/systemd/system/` (`packaging/linux/`) |
| Package               | zip of `Warren.app`                     | `.deb` and `.rpm`, built on Ubuntu 24.04 (glibc 2.39); the helper is a static musl program |
| Tray icon             | black template icon                       | white icon (`icons/tray-linux.png`), for the dark GNOME top bar |

Notes:

- **The theme on Linux.** Tauri only sets the GTK "prefer dark" flag. WebKitGTK also takes a GTK
  theme whose name ends in `-dark` (such as `Yaru-dark`) as dark. So for light mode, the window
  process uses the light variant of the system theme. This changes the window process only.
- **No DCO.** OpenVPN 2.6 and newer on Linux can use the kernel's OpenVPN driver (DCO). When such
  an OpenVPN process is killed, its interface and routes stay behind. The helper starts OpenVPN
  with `--disable-dco`, so the interface goes away with the process, as on macOS. Company profiles
  use AES-128-CBC, which DCO does not support.
- **OpenVPN 2.6 and 2.7.** OpenVPN 2.7 has its own DNS script, which would change the DNS of the
  whole system, so the helper turns it off with `--dns-updown disable`. OpenVPN 2.6 (Ubuntu 24.04,
  Debian 13, Fedora 43) has no such script and does not know the setting, so it does not get it.
- **systemd-resolved is a must.** Company names work only when programs ask systemd-resolved, that
  is, when `/etc/resolv.conf` names its stub (`127.0.0.53`). Ubuntu and Fedora do this from the
  start. Debian, Arch and openSUSE do not. The install command and the helper check it, and they
  stop with the commands that turn it on. They do not turn it on by themselves, because that
  changes how the whole system finds names. When systemd-resolved does not take the DNS rule of a
  tunnel, the helper stops the tunnel and shows why, so "Connected" always means that company
  names work.
- **Fonts in the Expo page.** React Native Web's own font list starts with Mac and Windows fonts, so
  Linux fell back to Nimbus Sans, and labels sat too high in their buttons. The Expo text styles
  use `uiFont` (`apps/expo/src/common/styles.ts`), which starts with `system-ui`: San Francisco on
  macOS, the GNOME font on Linux. The theme icon is drawn (`ThemeIcon.tsx`), because the "◐"
  character came from a fallback font on Linux and was cut in half.
- **Tray icon on GNOME.** GNOME shows tray icons only with the AppIndicator extension. Ubuntu has it
  on by default. On Fedora, the `.rpm` brings the extension when GNOME is installed, and the
  install command turns it on (the user logs out and in once). On other GNOME systems, install
  "AppIndicator and KStatusNotifierItem Support".
- **Silverblue and Bazzite.** The install command adds the `.rpm` with `rpm-ostree install
  --apply-live`, so the first install works at once. An update replaces the package in the next
  system image and needs a restart. This path was not checked on a real system.
- **Removal.** `sudo apt remove warren` or `sudo dnf remove warren` stops the helper and removes it.
  `sudo apt purge warren` also deletes the saved profiles (they have private keys) in
  `/var/lib/warren`.

Build, install and check (Linux):

```
sudo apt install libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev musl-tools openvpn
rustup target add x86_64-unknown-linux-musl   # the helper is a static program
vp install
vp run app:build                        # the .deb and .rpm are in apps/desktop/src-tauri/target/release/bundle/
sudo bash scripts/install_vpn_helper_linux.sh    # only for checks of a helper you built, without the package
python3 scripts/check_app.py            # needs the build: vp run app:build
python3 scripts/check_vpn_app.py --profile NAME FILE.ovpn DOMAIN TEST_HOST --profile ...
sudo python3 scripts/check_vpn_helper.py --profile NAME FILE.ovpn DOMAIN TEST_HOST [--profile ...]
sudo bash scripts/uninstall_vpn_helper_linux.sh  # removes the helper, its tunnels and saved profiles
```

Run the checks inside the desktop session (they open the window). Over SSH, give them the session
variables: `WAYLAND_DISPLAY=wayland-0 DISPLAY=:0 XDG_RUNTIME_DIR=/run/user/$UID
DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$UID/bus`.

Measured on one Linux laptop (Pss, which splits shared memory between processes): helper 0.7 MiB,
each `openvpn` 3.7 MiB. With the Expo window open: tray process 19 MiB, window process 69 MiB,
WebKit web process 137 MiB, WebKit network process 16 MiB.
