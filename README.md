# Control Plane MVP

A tray app made with Tauri 2, React, MobX and TanStack Query. It shows how to keep memory low
when only the tray is active.

## What it does

- **Tray menu** (native, no web view): Open Control Plane, Dark Mode (a check item), Quit.
- **Main window**: a button that toggles light and dark mode, and a list of data from a public
  server (the latest Tauri releases from the GitHub API).
- The theme is the same in the tray and the window. A change in one shows in the other.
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
| `apps/desktop/src-tauri/src/window.rs`        | Window process: the window, the `get_theme` and `toggle_theme` commands.     |
| `apps/desktop/src-tauri/src/protocol.rs`      | The messages on the pipe: `theme <light or dark>`, `focus`, `close`, `eval`. |
| `packages/core/src/theme-store.ts`            | MobX store that mirrors the theme of the core.                               |
| `apps/web/src/releases.ts`, `ReleaseList.tsx` | Server data with TanStack Query and zod.                                     |

Components have no `useState` and no `useEffect`. State is in the MobX store, and server data is
in TanStack Query.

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
- **"Theme" means the theme of this app.** The app does not change the theme of macOS.
- **The first theme is the theme of the system.** After that the app keeps the user's choice in
  `~/Library/Application Support/dev.controlplane.mvp/theme`.
- **The app opens the window at start.** `--hidden` starts the tray only (for launch at login).

## VPN

The app runs OpenVPN profiles (for example from Pritunl) and keeps company names apart from all
other names, so it works together with Tailscale. The plan and its reasons are in `docs/vpn-plan.md`.

```
window  --pipe-->  tray process  --socket-->  root helper  -->  openvpn (one for each profile)
```

| Part                                                            | Job                                                                                                                                                                                                     |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `vpn-helper/`                                                   | Root helper `control-plane-vpnd`. It runs `openvpn`, and it owns the DNS rule and the routes of each tunnel. launchd starts it on demand, and it exits when no tunnel is up and no client is connected. |
| `apps/desktop/src-tauri/src/vpn.rs`                             | Tray process side: the company domain list (`apps/desktop/src-tauri/mock/vpn-domains.json`), the user's changes, and the link to the helper.                                                            |
| `packages/core/src/vpn-store.ts`, `apps/web/src/VpnSection.tsx` | The VPN section of the window.                                                                                                                                                                          |

- **Tray menu**: one check item for each profile. Many profiles can be on together.
- **Window**: connect and disconnect, add a profile (from a Pritunl link or an `.ovpn` file), remove a
  profile, and edit the domain list of each profile.
- **Pritunl link**: the tray process downloads the profiles of a temporary link
  (`pritunl://host/ku/...`) with the `curl` of macOS, which checks the server's certificate. Each
  profile gets the server name from its Pritunl header, and passes the same check as a file.
- **Split DNS**: for each connected profile, the helper adds one rule to the temporary system
  settings: "names that end in these domains go to the DNS server of this tunnel". It never changes
  the default DNS. See the rules with `scutil --dns`.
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
- macOS on Apple silicon only. Windows and Linux were not built or measured.
- The page is small. A real app with more screens uses more memory in the WebContent process.

## Commands

| Command                                  | What it does                                                                   |
| ---------------------------------------- | ------------------------------------------------------------------------------ |
| `vp install`                             | Installs the packages.                                                         |
| `vp run app:dev`                         | Runs the app in development mode.                                              |
| `vp run app:build`                       | Builds `apps/desktop/src-tauri/target/release/bundle/macos/Control Plane.app`. |
| `vp run app:check`                       | End-to-end check of the built app. It needs no screen.                         |
| `vp run app:bench`                       | Memory benchmark of the built app.                                             |
| `cargo test` in `apps/desktop/src-tauri` | Test of the pipe messages.                                                     |

### Layout of the repository

| Folder           | What it holds                                                                |
| ---------------- | ---------------------------------------------------------------------------- |
| `apps/desktop/`  | The Tauri shell: the tray process, the window process and the bundle config. |
| `apps/web/`      | The Vite page: plain React with vanilla-extract styles.                      |
| `apps/expo/`     | The Expo app: React Native parts. It can also build for iOS and Android.     |
| `packages/core/` | Shared by both pages: the stores, the data checks and the colour tokens.     |
| `vpn-helper/`    | The root helper.                                                             |

### Two pages for the window

The window can load the Vite page or the Expo page. The Rust code, the tray and the VPN helper are
the same. Both pages stay for now, so that their memory use can be compared (`--app` and `--rows`
of `scripts/bench_memory.py`).

| Command                 | What it does                                         |
| ----------------------- | ---------------------------------------------------- |
| `vp run app:dev`        | Runs the app in development mode with the Vite page. |
| `vp run app:dev:expo`   | Runs the app in development mode with the Expo page. |
| `vp run app:build`      | Builds the app with the Vite page.                   |
| `vp run app:build:expo` | Builds the app with the Expo page.                   |
| `vp run typecheck`      | Type check of both pages.                            |

`apps/desktop/src-tauri/tauri.expo.conf.json` holds the difference. The check scripts test the Vite
page only.

### Automation channel

When the environment variable `CONTROL_PLANE_AUTOMATION` is set, the tray process reads action
names from standard input: `open-window`, `close-window`, `toggle-theme`, `quit`, and
`eval <script>` (runs a script in the web page). The check and the benchmark use this. Without the
variable, the app ignores standard input.
