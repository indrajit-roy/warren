---
title: "The add-profile block opens with a slide, and it uses the same label column as the details of a profile"
author: Indrajit-roy-sc
date: 2026-11-14
branch: main
cost: { minutes: 2, tokens: 24811 }
id: l-bb6ff970
scope: repo
status: active
src: agent
touches:
  - apps/web/src/vpn.css.ts
  - apps/web/src/VpnSection.tsx
  - apps/expo/src/features/vpn/AddProfile.tsx
  - apps/expo/src/common/Collapsible.tsx
---

## Decided
- The block has one line for each way to add: "Pritunl link" (field, button, hint below) and ".ovpn file" (one button). The labels are in the same column as "Domains" and "Profile" in the details, so the page has one layout rule.
- The block slides and fades open and closed. The link field gets the keyboard when the block opens.

## Tried and ruled out
- All parts in one line with the word "or" between them: it was crowded, and the hint had no clear owner.
- On the web page, to remove the block from the page when closed: then it cannot animate out. It stays in the page and gets `inert` when closed, so the keyboard cannot go into it.

## Watch out
- The web page animates `grid-template-rows` from `0fr` to `1fr`. The content must keep `min-height: 0` and `overflow: hidden`, or the block does not close.

In the code: `reveal` and `addBar` in `apps/web/src/vpn.css.ts`, `apps/web/src/VpnSection.tsx`, `apps/expo/src/features/vpn/AddProfile.tsx`, `Collapsible` in `apps/expo/src/common/Collapsible.tsx`.
