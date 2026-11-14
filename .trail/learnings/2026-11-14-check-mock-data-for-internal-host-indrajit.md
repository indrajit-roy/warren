---
title: Check mock data for internal host names before making the repository public
author: Indrajit-roy-sc
date: 2026-11-14
standing: true
id: l-db49481a
scope: repo
status: active
src: init-sessions
touches:
  - src-tauri/mock/vpn-domains.json
---

## Watch out
- The first commit included mock domain data with real internal host names of the company. A secret scan found no secrets, but these names would leak if the repo goes public.
- In the code: Look at `src-tauri/mock/vpn-domains.json` (contains `stag.smallcase.com` and `util.smallcase.com`). Replace them with example domains before any public push.

_From past Claude sessions here, Nov 14._
