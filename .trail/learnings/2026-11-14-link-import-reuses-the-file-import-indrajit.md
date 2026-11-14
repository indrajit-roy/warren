---
title: "Link import reuses the file import check, so links cannot bypass it"
author: Indrajit-roy-sc
date: 2026-11-14
standing: true
id: l-f4b26095
scope: repo
status: active
src: init-sessions
touches:
  - vpn-helper/src/profile.rs
  - "vpn-helper/src/profile.rs#validate"
---

## Decided
- Adding Pritunl link import meant downloading profile text from a server. The team routes that text through the same check as a local file, so a link cannot bring in a setting that a file cannot.
- In the code: Link import: change `pritunl://` to `https://`, send one GET, and read JSON of file name to .ovpn text. Pass each text to `validate` in `vpn-helper/src/profile.rs`. Do not add a second, looser path.

_From past Claude sessions here, Nov 14._
