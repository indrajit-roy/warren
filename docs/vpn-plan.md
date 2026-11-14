# Plan: VPN in Control Plane

## Goals

1. Replace Tunnelblick (and the Pritunl app) with a light client inside Control Plane. It must run the
   same OpenVPN profiles with the same stability.
2. Company VPNs (Staging, and Util which is prod) work together with Tailscale. Company names go to
   the company DNS server. All other names, and Tailscale names, stay as they are.

## Architecture

```
window process (only while the window is open)
  VPN screen: profiles, status, domain list editor
      |  pipe (exists today; gets two new messages)
      v
tray process (always on, about 15 MiB)
  tray menu: one on/off item for each profile
  owns the VPN settings: company domain list (mock JSON) + user changes
      |  local socket, one JSON line for each message
      v
root helper `control-plane-vpnd` (new; starts on demand, stops when no tunnel is up)
  starts and stops `openvpn`, adds and removes the DNS rule, guards the routes
      |
      v
`openvpn` 2.7.x, one process for each connected profile
```

The chain has one path. The window never talks to the root helper. The tray process is the one owner
of the settings, as it already is for the theme.

### Root helper

The helper is the trust boundary, because it runs as root.

- **Start**: launchd starts it when the tray process opens its socket. It exits when no tunnel is up
  and no client is connected. With the VPN off, it uses no memory.
- **Commands** (fixed list, nothing else is accepted): `import`, `connect`, `disconnect`,
  `set_domains`, `status`. It sends a `state` event to the tray process after each change.
- **Who may connect**: only the user who is logged in at the screen (checked with the socket's peer id).
- **Profiles**: `import` copies the profile to a folder that only root can read, because it contains a
  private key. Before the copy, it checks each line against a list of allowed settings (the settings
  that Pritunl profiles use). A profile cannot name a script, a plugin, a log file or a second config.
- **`openvpn` program**: the helper runs only a copy that root owns.
- **Hooks**: the helper gives `openvpn` its own hook (the helper program itself in a `hook` mode).
  `openvpn` calls it when a tunnel goes up or down, with the DNS servers and routes that the server sent.
- **DNS rule**: one entry for each connected profile in the system's temporary settings
  (`State:/Network/Service/control-plane-<profile>/DNS`), with the company DNS server and the profile's
  domain list. The helper never changes the default rule. It uses only a DNS server that is inside the
  tunnel's routes, so it ignores a public server such as `8.8.8.8`.
- **Route guard**: the helper adds the routes itself. It skips a route that overlaps Tailscale
  (`100.64.0.0/10`) or a route that another interface already owns, and reports it. It ignores
  "send all traffic through the VPN".
- **Cleanup**: on disconnect, when `openvpn` stops for any reason, and at each helper start, it removes
  the DNS entries and routes that it owns. Each of these steps is safe to run twice.

### Settings and the domain list

- **Company list (mock server)**: `src-tauri/mock/vpn-domains.json`. One function,
  `fetch_company_domains()`, reads it. In production this function calls the control plane server, and
  nothing else changes.

  ```json
  {
    "version": 1,
    "profiles": {
      "Staging-Server": { "domains": ["staging.corp.example"] },
      "Util-Server": { "domains": ["corp.example"] }
    }
  }
  ```

- **User changes**: a file in the user's settings folder. It keeps only the difference from the
  company list: `{ "<profile>": { "added": [...], "disabled": [...] } }`.
- **List in use** = company list, plus added, minus disabled. A new company list keeps the user's
  changes.
- **Rules for a domain**: lower case, valid host name, at least two labels. `*.corp.example` is
  accepted and means `corp.example`. No regex.
- A change while a profile is connected updates the DNS rule at once.

### Data shapes

```
Profile      { id, name, status, domains: DomainEntry[], dnsServers, skippedRoutes }
status       off | connecting | connected | reconnecting | failed(reason)
DomainEntry  { domain, source: "company" | "user", enabled }
```

### Tray menu (native)

```
Open Control Plane
Dark Mode
---
VPN
  [x] Staging     connected
  [ ] Util (prod) off
---
Quit Control Plane
```

Each profile is a check item. A click turns it on or off. Many profiles can be on at the same time.
Quit disconnects all tunnels, then stops all processes.

### Main window

A "VPN" section next to the releases list (two sections, no router):

- A list of profiles with status, and a Connect or Disconnect button for each.
- For each profile, the domain list: company domains (can be turned off, not deleted) and user
  domains (can be added, turned off and deleted). A "Reset to company list" button.
- An "Import profile" button (file chooser for `.ovpn`).
- Warnings from the route guard.

State is in a MobX `VpnStore` that mirrors the tray process. Components have no `useState` and no
`useEffect`.

## Steps

Each step ends with a check that must pass before the next step starts.

| Step                | Work                                                                                                            | Check                                                                                                                                                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0. Test by hand     | No app code. Run `openvpn` with Staging and Util, add the DNS rule with `scutil`.                               | Company names and Tailscale names both resolve, with Tailscale started before and after. DNS table is clean after disconnect. Memory of `openvpn` measured.                                   |
| 1. Root helper      | Program, launchd file, install script, profile check, `openvpn` control, DNS rule, route guard, cleanup.        | Unit tests: profile check, route overlap, domain rules. A script connects and disconnects two profiles through the socket. `kill -9` of `openvpn` and of the helper leaves a clean DNS table. |
| 2. Tray process     | Socket client, settings owner, mock JSON, user changes file, VPN menu items.                                    | Unit test of "list in use". The end-to-end script turns profiles on and off through the automation channel.                                                                                   |
| 3. Main window      | Pipe messages, `VpnStore`, VPN section, domain editor, import.                                                  | The end-to-end script adds a domain in the page and sees it in `scutil --dns`. Lint and build pass.                                                                                           |
| 4. Measure and soak | Memory benchmark for: VPN off, one tunnel, two tunnels, window closed. Sleep and wake, change of Wi-Fi network. | Table against Tunnelblick and Pritunl on the same Mac. Tunnels come back after wake with no action.                                                                                           |
| 5. Replace          | Our own build of `openvpn` in the app. Stop the Tunnelblick and Pritunl services.                               | One work day on the new client only. A written way back to Tunnelblick.                                                                                                                       |

### Status on 2026-11-13

- Steps 0 to 3: done and checked.
- Step 4, memory (physical footprint, two tunnels up for 46 minutes, window closed): tray 22.2 MiB,
  helper 1.4 MiB, each `openvpn` 3.0 MiB. On the same Mac: the idle Pritunl service 16.8 MiB, the
  Tunnelblick app with no tunnel 22.5 MiB.
- Step 4, reconnect: the old helper lost the routes when `openvpn` made a new tunnel interface.
  The helper now adds the routes again on each reconnect. The root check proves it for both types
  of reconnect (SIGUSR1 and SIGHUP).
- Step 4, Wi-Fi off for 90 seconds with both tunnels up: pages on both tunnels loaded again 2 to 6
  seconds after Wi-Fi came back, with no action. Staging reconnected by itself in that time.
- Step 4, not done: a real sleep and wake (the system refused the sleep command, error
  0xe00002e2), a change to another Wi-Fi network, a Tailscale exit node.
- Step 5: our own `openvpn` 2.7.9 is built by `scripts/build_openvpn.sh` and the helper uses it, so
  Tunnelblick is not necessary. The Tunnelblick and Pritunl services still run. The work day on
  the new client only is not done.

### Status on 2026-11-14

- Install: the app carries the helper and `openvpn` in its bundle. At the first VPN use it installs
  them with the macOS password dialog. `scripts/check_vpn_install.py` proves the dialog comes one
  time, and that a cancel shows the reason.
- Owner watch: the helper stops all tunnels when no client is connected for 10 seconds. So a crash
  or a force quit of the app leaves no tunnel. The root check and a `kill -9` of the real app prove it.
- The root check, the install check and the app end-to-end check all pass with these changes.
- Step 5: Tunnelblick and Pritunl are removed from the owner's Mac. The three `.ovpn` profiles are
  in `~/Library/Application Support/ControlPlane/profile-backup` (the checks need that path now).
  Way back: `brew install --cask tunnelblick` or `pritunl`, then import those files.

## Shortcuts in the POC, and when to remove them

| Shortcut                                                                           | Remove at                                                                            |
| ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| An install script with the admin password installs the helper.                     | When the app has an Apple developer signature: the system's own helper registration. |
| The helper changes DNS and routes with the `scutil` and `route` commands.          | If the benchmark or the soak test shows a problem.                                   |
| Private keys stay in root-only files, as Tunnelblick does.                         | Before use by other employees: the system keychain.                                  |

## Not in this plan

Profile sync with the Pritunl server, WireGuard mode, one-time codes, regex for domains, a
"send all DNS to the company" mode, connect at login, a block of all traffic when the VPN drops,
Windows and Linux. The helper keeps all macOS-specific code, so another system needs a new helper only.

## Risks

- **Root helper**: a fault here is a security fault. The fixed command list, the profile check and the
  peer check are the defence. This part gets a separate review before step 5.
- **Old ciphers**: the profiles use AES-128-CBC and SHA1. Step 0 confirms the `openvpn` settings they need.
- **Company rules**: IT must allow a client other than Pritunl.
- **Licence**: `openvpn` is GPL version 2. To ship it inside an internal app is normal, but check it
  before the app goes to other employees.

## Needed from the owner

1. The company's internal domain names. Until then the mock JSON holds placeholder names.
2. The admin password at step 0 and at the helper install (through a secure prompt).
