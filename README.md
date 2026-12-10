<div align="center">
  <img src="brand/png/app-icon-1024.png" alt="Warren" width="112" height="112" />
  <h1>Warren</h1>
  <p><strong>The VPN client that stays out of your way.</strong></p>
  <p>
    A lightweight menu bar and system tray OpenVPN client for macOS and Linux.<br />
    Routes only your company domains, plays nicely with Tailscale, and uses under 20 MiB in the background.
  </p>
  <p>
    <a href="https://warren.naru.fyi">Download</a> ·
    <a href="#install">Install</a> ·
    <a href="#features">Features</a> ·
    <a href="#footprint">Footprint</a> ·
    <a href="#development">Development</a> ·
    <a href="docs/architecture.md">Architecture</a>
  </p>
</div>

---

## Install

Install or update Warren with a single command from [warren.naru.fyi](https://warren.naru.fyi):

```sh
curl -fsSL https://warren.naru.fyi | sh
```

*(On Linux without `curl`, `wget -qO- https://warren.naru.fyi | sh` works too.)*

**Supported systems**

- **macOS** — Apple Silicon (M1 or newer)
- **Linux (`x86_64`)** — Ubuntu 24.04+, Debian 13, Fedora 43+, and Silverblue / Bazzite *(requires `systemd-resolved`)*

### Getting Started

1. **Find the rabbit.** Warren lives quietly in your macOS menu bar or Linux top bar—no Dock icon when the window is closed.
2. **Add a profile.** Open Warren from the tray and import an `.ovpn` file or paste a Pritunl profile link (`pritunl://...`).
3. **Connect.** Toggle any profile right from the tray menu. On macOS, your first connect prompts once for your password to install the lightweight VPN helper.

> **Updating:** Re-run the install command above at any time.  
> **Uninstalling:** On Linux, run `sudo apt remove warren` or `sudo dnf remove warren` (`purge` also removes saved profiles).

---

## Features

- **Featherweight in the background** — Uses ~17 MiB when only the tray is active. Closing the window shuts down the UI process completely, returning WebView and GPU memory to your system immediately.
- **Per-domain split DNS** — Sends only your configured company domains to each tunnel's DNS server. Your default DNS is never overwritten.
- **Tailscale-friendly routing** — Adds only the routes each tunnel needs, skips anything overlapping Tailscale (`100.64.0.0/10`), and never forces all internet traffic through the VPN.
- **Multiple tunnels at once** — Keep several OpenVPN or Pritunl profiles connected simultaneously, switch them from the native tray menu, and customize domains per profile.
- **Native feel** — Zero-overhead native tray menu with synced Light, Dark, and System themes.
- **Locked-down privilege model** — The small root helper (`warren-vpnd`) starts on demand via `launchd` / `systemd`, exits when idle, accepts only fixed commands from the active desktop user, and validates every OpenVPN directive so profiles cannot run arbitrary scripts.

---

## Footprint

Warren splits its tray and window into two processes so closing the window reclaims UI memory right away:

| State | Memory (macOS) |
| :--- | :--- |
| Tray only (window closed) | **~17 MiB** |
| Two active VPN tunnels (window closed) | **~22 MiB** *(tray + helper + 2 × OpenVPN)* |
| Main window open | **~109 MiB** |

With all tunnels disconnected, `warren-vpnd` exits completely (0 MiB).  
See [**docs/benchmarks.md**](docs/benchmarks.md) for full methodology, one- vs. two-process comparisons, Linux measurements, and raw data ([`docs/memory-runs.json`](docs/memory-runs.json)).

---

## How It Works

Warren is built with **Tauri 2**, **Rust**, **Expo (React Native Web)**, and **MobX**. One binary runs as two processes, backed by an on-demand root helper:

```text
Window UI (Expo / WebView)  ──pipe──▶  Tray Process (native menu)  ──socket──▶  warren-vpnd  ──▶  openvpn
   exits on close                          ~17 MiB resident                      on-demand         1 per profile
```

Read [**docs/architecture.md**](docs/architecture.md) for the process protocol, split-DNS internals, automation channel, and Linux platform details, or [**docs/vpn-plan.md**](docs/vpn-plan.md) for the VPN design rationale.

---

## Development

### Repository Layout

| Path | Description |
| :--- | :--- |
| `apps/desktop/` | Tauri 2 shell: tray process, window process, IPC pipe, and bundle config. |
| `apps/expo/` | Main window UI built with Expo (React Native Web). |
| `apps/web/` | Download site ([warren.naru.fyi](https://warren.naru.fyi)): Svelte frontend + Cloudflare Worker. |
| `packages/core/` | Shared MobX stores, validation, and design tokens. |
| `vpn-helper/` | Root daemon (`warren-vpnd`) managing OpenVPN, split DNS, and routes. |
| `brand/` | Logos, app icons, color palette, and brand guidelines. |

### Common Commands

```sh
vp install               # Install workspace dependencies
vp run app:dev           # Run Warren in development mode
vp run app:build         # Build release app (macOS .app or Linux .deb/.rpm)
vp run app:install       # Build, install locally, and launch
vp run app:check         # Run headless end-to-end checks
vp run app:bench         # Run memory benchmark
vp run typecheck         # Type-check Expo UI and web download site
vp run web:dev           # Run the download site locally
```

To run the Rust IPC protocol tests:

```sh
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
```

For packaging, Linux container tests, and publishing to `warren.naru.fyi`, see [**docs/releasing.md**](docs/releasing.md).

---

## Documentation

- [**Architecture & Platform Internals**](docs/architecture.md) — Two-process design, VPN helper security model, macOS vs. Linux differences, and Linux build setup.
- [**Memory & Footprint Benchmarks**](docs/benchmarks.md) — Full benchmark tables, methodology, and Linux PSS numbers.
- [**Releases & Download Site**](docs/releasing.md) — Packaging macOS/Linux builds, container tunnel checks, and publishing to R2/Cloudflare.
- [**VPN Design Plan**](docs/vpn-plan.md) — Original design decisions for split DNS and routing.
- [**Brand Assets & Guidelines**](brand/README.md) — SVG/PNG logos, color palette, typography, and icon generation.
