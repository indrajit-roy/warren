---
title: "Switches are flat, and a connecting VPN shows as a knob that moves to and fro"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 20, tokens: 152758 }
id: l-943a28f5
scope: repo
status: active
src: agent
touches:
  - README.md
  - apps/desktop/package.json
  - apps/desktop/src-tauri/.gitignore
  - apps/desktop/src-tauri/Cargo.lock
  - apps/desktop/src-tauri/Cargo.toml
  - apps/desktop/src-tauri/Info.plist
  - apps/desktop/src-tauri/build.rs
  - apps/desktop/src-tauri/capabilities/default.json
  - apps/desktop/src-tauri/icons/128x128.png
  - "apps/desktop/src-tauri/icons/128x128@2x.png"
---

## Decided
The switches in both pages are flat: no 3D shading, no blue pressed track. The only response to the pointer is a knob that grows a little on hover and becomes a short pill on press. While a VPN connects, the knob moves left and right on an amber track, because a knob that has not chosen a side shows "not decided yet". On failure the knob goes back to "off", the switch shakes one time, and the track is red for about one second. The user chose this from three prototypes on 2026-11-14 and asked for "simpler, premium, minimalistic".

## Tried and ruled out
- The physical-looking switch (squash, stretch, inset shadows, blue track on press): the user found it too complex.
- A spinner ring inside the knob: the knob sits on the "on" side before the VPN is connected, so a quick look reads as connected.
- A pill that waits in the centre: the movement is too small to see.

## Watch out
When the wait ends, the knob must start from the place where it is, or it jumps. The web page reads the current position before it stops the loop. Keep amber as the only colour for "connecting".

In the code: apps/web/src/vpn.css.ts (connectSwitch, switchKnob), apps/web/src/VpnProfileCard.tsx (useKnobMotion), apps/expo/App.tsx (AnimatedSwitch, prop phase).
