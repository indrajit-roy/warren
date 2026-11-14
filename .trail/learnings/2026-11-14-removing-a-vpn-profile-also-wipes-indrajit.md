---
title: "Removing a VPN profile also wipes its keys and domain rules, and is blocked while connected"
author: Indrajit-roy-sc
date: 2026-11-14
standing: true
id: l-db01309b
scope: repo
status: active
src: init-sessions
---

## Decided
- Delete was added with a one-time confirmation. It removes saved keys and the per-profile domain changes, and the button is off while that profile is connected.
- In the code: Remove is done in the privileged helper (`vpn-helper`) and called from the tray and window. Keep the disabled state while connected. Delete has not been tested against the root helper, and a new helper needs an admin password to install.

_From past Claude sessions here, Nov 14._
