# Memory & Footprint Benchmarks

Warren uses a two-process desktop architecture so that closing the window releases WebView and GPU memory immediately, keeping the background footprint minimal.

## Summary (macOS, Apple Silicon)

| State | Physical Footprint | Notes |
| :--- | :--- | :--- |
| Tray only (window closed) | **~17 MiB** | Tray process + macOS system helper |
| Window open | **~109 MiB** | Includes WebContent, GPU, Networking, and audio helpers |
| Two active VPN tunnels (window closed) | **~22 MiB** | Tray 14.2 MiB + `warren-vpnd` 1.7 MiB + 2 × `openvpn` (3.1 MiB each) |

When all VPN profiles are disconnected, `warren-vpnd` exits automatically and uses 0 MiB.

## One-Process vs. Two-Process Comparison

The initial prototype ran in a single process and destroyed the window on close. On macOS, the system WebView retains its GPU and network helper processes even after the window closes, and the main process stays elevated. Splitting the window into a separate child process reclaims all of that memory immediately on close, at the cost of ~27 MiB while the window is open.

| State | One process | Two processes |
| :--- | :--- | :--- |
| Tray only, window never opened | 17.3 MiB | 17.0 MiB |
| Window open | 82.7 MiB | 109.2 MiB |
| Window closed, after 5 s | 70.3 MiB | 17.0 MiB |
| Window closed, after 20–30 s | 50–63 MiB | 17.0 MiB |

## Detailed Lifecycle Breakdown (macOS)

Measured with `vp run app:bench` (5 runs, release build, launched via `open`). Values represent physical footprint (the "Memory" column in Activity Monitor) summed across the tray process, window process, and macOS helper processes.

> **Note:** These values were recorded with the initial Vite React window before migrating to the Expo (React Native Web) UI. Re-run `vp run app:bench` for up-to-date numbers. Raw data is stored in [`memory-runs.json`](./memory-runs.json).

| State | Total MiB, median (range) | Tray process | Window process & helpers (median MiB) |
| :--- | :--- | :--- | :--- |
| 1. Tray only, window never opened | 17.0 (17.0–17.5) | 15.1 | system helper 2.0 |
| 2. Window open, data loaded | 109.2 (107.6–109.6) | 15.0 | window 27.1, WebContent 26.3, GPU 26.1, Networking 5.9, audio 5.1, system 4.0 |
| 3. Window open, after two theme toggles | 113.7 (101.2–117.6) | 15.0 | window 28.0, WebContent 25.2, GPU 30.2, Networking 5.9, audio 5.1, system 4.0 |
| 4. Window closed, after 5 s | 17.0 (16.6–17.2) | 15.0 | system helper 2.0 |
| 5. Window closed, after 30 s | 17.0 (16.6–17.2) | 15.0 | system helper 2.0 |
| 6. Window opened again | 109.6 (97.8–110.2) | 15.0 | same as state 2 |
| 7. Window closed again, after 30 s | 17.0 (16.6–17.1) | 15.0 | system helper 2.0 |

### Measurement Caveats

- Runs were executed with the screen locked; the GPU helper may use more memory when actively rendering to an awake display.
- The open tray menu was not measured (automation cannot open native menus without screen clicks), though it is a native OS menu with no WebView.
- Measured on Apple Silicon macOS only. Windows has not been built or measured.
- The UI is intentionally small; additional screens will increase WebContent memory while the window is open.

## Linux Measurements

Measured on a Linux laptop using PSS (Proportional Set Size, splitting shared memory across processes):

| Component | Memory (PSS) |
| :--- | :--- |
| `warren-vpnd` helper | 0.7 MiB |
| Each `openvpn` tunnel | 3.7 MiB |
| Tray process (with Expo window open) | 19 MiB |
| Window process | 69 MiB |
| WebKit web process | 137 MiB |
| WebKit network process | 16 MiB |

## Running the Benchmark

```sh
vp run app:build
vp run app:bench
```
