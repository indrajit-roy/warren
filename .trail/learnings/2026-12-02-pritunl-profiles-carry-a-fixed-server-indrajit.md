---
title: "Pritunl profiles carry a fixed server ID that can key the company domain list, and Pritunl temporary links work only once"
author: Indrajit-roy-sc
date: 2026-12-02
branch: main
cost: { minutes: 1, tokens: 2130 }
id: l-3f680f71
scope: repo
status: active
src: agent
touches:
  - apps/desktop/src-tauri/src/vpn.rs
---

## Decided
The stable key for a shared company domain list is the Pritunl `server_id`, and the profile name is only a label. Every Pritunl profile starts with `#` lines that hold one JSON header with `server` (the name Warren uses as the profile ID), `server_id`, `organization_id` and `user_id`. `server_id` is a database ID that Pritunl sets when the server is made. It is the same for each user of that server, and an admin rename does not change it.

## Tried and ruled out
- The profile name as the key: a server rename, a renamed .ovpn file or a different case silently breaks the match.
- `setenv UV_ID` in the profile body: unknown if it stays the same across downloads, and `server_id` is enough.
- `user_id`: different for each user, so a shared list cannot use it.

## Watch out
- A Pritunl temporary link (`/ku/...`) works for ONE download. The second request gives 404. Do not download a user's link to inspect it, or they cannot import it.
- The header also holds secrets (token, sync_token, sync_secret, password_mode, public keys). Show only the fields above.
- After the JSON, the header has more `#` text. Read only the first JSON object (raw_decode), as Warren does with the leading `#` lines.
- The profiles have no `dhcp-option` lines. The DNS server, and any search domain, comes from the server at connect.

In the code: Warren reads the header in `linked_profile_name` (apps/desktop/src-tauri/src/vpn.rs). Saved profiles are root-only in /Library/Application Support/Warren/profiles/.
