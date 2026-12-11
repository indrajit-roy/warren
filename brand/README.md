# Warren brand files

The mark is the round way out of a burrow, seen from inside, with a rabbit that looks in.

## Files

| File | Use it for |
|---|---|
| `mark.svg` | The mark in one colour. Inline, it takes the text colour. |
| `logo.svg` | Mark and name, for light backgrounds. |
| `logo-white.svg` | Mark and name, for dark backgrounds. |
| `png/app-icon-1024.png` | The app icon, where an SVG is not accepted. |
| `png/mark-512.png`, `png/mark-white-512.png` | The mark as PNG. |
| `png/logo.png`, `png/logo-white.png` | The logo as PNG, 240 px high. |

The app icon and tray sources are with the desktop app, in `apps/desktop/src-tauri/icons/`:

| File | Use |
|---|---|
| `icon.svg` | App icon, 48 px and larger. |
| `icon-small.svg` | App icon, 16 to 32 px. Larger opening and thicker ears. |
| `tray.svg` | macOS menu bar glyph. Black. macOS colours it. |
| `tray-linux.svg` | Linux top bar glyph. White. The script also makes a black copy for light panels, and a copy of each with a green rabbit for a connected VPN. |

The tray glyph has thicker ears than the mark. Use the tray glyph only below 24 px.

## Colours

| Name | Value | Use |
|---|---|---|
| Night | `#0C1D5E` | Logo on light backgrounds. Middle of the icon tile. |
| Twilight | `#16308A` | Top of the icon tile. |
| Deep | `#050B26` | Bottom of the icon tile. |
| Light | `#FFFFFF` to `#D3E1FF` | The opening. Logo on dark backgrounds is `#FFFFFF`. |
| Glow | `#5B8CFF` | The soft light around the opening. |

The app window uses the same paper, Night and soft Light as the download site, and has a dark
theme on a deep blue-black (`#0B0F1F`). Its colours are in `packages/core/src/tokens.ts`.

The download site (`apps/web`) is light: warm paper `#FAF8F3`, Night for the headings, and a
softer Light (`#DCE5F9`) for the large mark. One brighter blue (`#2F5FE3`) marks the key facts below
the heading, and nothing else. Its colours are in `apps/web/src/app.css`.

## Type

The name is set in Figtree SemiBold (SIL Open Font License). In the logo files it is outlines, so
no font is necessary.

## Rules

- Keep clear space around the logo: half the height of the mark on each side.
- Do not make the logo smaller than 20 px high. Below that, use the mark alone.
- Do not change the colours, turn, stretch or add effects.

## Make the files again

Change an SVG source, then run:

```sh
python3 scripts/make_icons.py
```

The script makes all PNG, `.icns` and `.ico` files. It needs `rsvg-convert`. The `.icns` file is
made only on macOS.
