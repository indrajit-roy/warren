#!/usr/bin/env python3
"""Makes every icon file of the app from the SVG sources. Run it again after you change a source.

Sources (edit these, never the PNG files):
  apps/desktop/src-tauri/icons/icon.svg        app icon, 48 px and larger
  apps/desktop/src-tauri/icons/icon-small.svg  app icon, 16 to 32 px (fewer details)
  apps/desktop/src-tauri/icons/tray.svg        menu bar glyph for macOS (black, template image)
  apps/desktop/src-tauri/icons/tray-linux.svg  top bar glyph for Linux (white, and a black copy
                                               for light panels)
  brand/mark.svg, brand/logo.svg, brand/logo-white.svg

The download site (apps/web/public) gets copies of logo.svg and tray.svg. The page draws the large
mark itself (apps/web/src/App.svelte), with the shapes of brand/mark.svg, so that the ears can move.

Needs `rsvg-convert` (brew install librsvg, or apt install librsvg2-bin). `icon.icns` needs
`iconutil`, which only macOS has. On Linux the script keeps the old `icon.icns` and says so.

Example: python3 scripts/make_icons.py
"""
import pathlib
import re
import shutil
import struct
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICONS = ROOT / "apps/desktop/src-tauri/icons"
EXPO = ROOT / "apps/expo/assets"
BRAND = ROOT / "brand"
WEB = ROOT / "apps/web/public"

FULL_CANVAS = 'viewBox="0 0 1024 1024"'
# macOS wants a wide empty margin around the tile. Linux launchers show icons edge to edge, so the
# same file looks small there. The Linux files cut most of that margin away.
TIGHT = 'viewBox="60 60 904 904"'
# The small drawing is used up to this size.
SMALL_MAX = 32
NIGHT = "#0C1D5E"


def app_icon_svg(size: int, tight: bool) -> str:
    """Returns the app icon SVG text for one size. Example: app_icon_svg(16, tight=True)."""
    source = ICONS / ("icon-small.svg" if size <= SMALL_MAX else "icon.svg")
    text = source.read_text()
    assert FULL_CANVAS in text, f"{source.name} must keep {FULL_CANVAS}"
    return text.replace(FULL_CANVAS, TIGHT, 1) if tight else text



def lit_rabbit(glyph: str, green: str) -> str:
    """Fills the rabbit opening of a tray glyph with `green`, inside the disc.
    Example: lit_rabbit(svg, "#1a9a5d")."""
    shapes = re.search(r'<g fill="#000">(.*?)</g></mask>', glyph)
    assert shapes, "the tray glyph no longer draws its rabbit in a mask"
    fill = (
        '<clipPath id="disc"><circle cx="50" cy="50" r="46"/></clipPath>'
        f'<g clip-path="url(#disc)" fill="{green}">{shapes.group(1)}</g>'
    )
    return glyph.replace("</svg>", fill + "\n</svg>")

def render(svg_text: str, out: pathlib.Path, size: int) -> pathlib.Path:
    """Draws SVG text into a square PNG and checks its size. Example: render(text, path, 128)."""
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out)],
        input=svg_text.encode(),
        check=True,
    )
    # Bytes 16 to 24 of a PNG hold its width and height.
    width, height = struct.unpack(">II", out.read_bytes()[16:24])
    assert (width, height) == (size, size), f"{out.name} is {width}x{height}, expected {size}"
    return out


def app_icon(out: pathlib.Path, size: int, tight: bool = False) -> pathlib.Path:
    """Draws the app icon at one size. Example: app_icon(ICONS / "32x32.png", 32, tight=True)."""
    return render(app_icon_svg(size, tight), out, size)


def write_ico(out: pathlib.Path, sizes: list[int]) -> None:
    """Writes a Windows .ico file that holds one PNG for each size. Example: write_ico(path, [16, 32])."""
    with tempfile.TemporaryDirectory() as tmp:
        images = [app_icon(pathlib.Path(tmp) / f"{size}.png", size, tight=True).read_bytes() for size in sizes]
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = len(header) + 16 * len(sizes)
    entries = b""
    for size, image in zip(sizes, images):
        # In an .ico entry, 0 means 256 px.
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    out.write_bytes(header + entries + b"".join(images))


def write_icns(out: pathlib.Path) -> None:
    """Writes the macOS icon file with all ten sizes that macOS asks for."""
    if shutil.which("iconutil") is None:
        print(f"skipped {out.name}: iconutil is macOS only, the old file stays")
        return
    with tempfile.TemporaryDirectory() as tmp:
        iconset = pathlib.Path(tmp) / "icon.iconset"
        for points in (16, 32, 128, 256, 512):
            app_icon(iconset / f"icon_{points}x{points}.png", points)
            app_icon(iconset / f"icon_{points}x{points}@2x.png", points * 2)
        subprocess.run(["iconutil", "--convert", "icns", "--output", str(out), str(iconset)], check=True)


def placed_mark(color: str, canvas: int, mark_size: int) -> str:
    """Returns an SVG with the one-colour mark in the middle of a clear square canvas."""
    mark = (BRAND / "mark.svg").read_text().replace("currentColor", color)
    inner = mark.replace('width="100" height="100"', f'x="{(canvas - mark_size) / 2}" y="{(canvas - mark_size) / 2}" width="{mark_size}" height="{mark_size}"', 1)
    assert inner != mark, "mark.svg must keep width=\"100\" height=\"100\""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {canvas} {canvas}">{inner}</svg>'


def main() -> None:
    # Desktop app. The PNG files go into the Linux package (hicolor icon theme), so they are tight.
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        app_icon(ICONS / f"{size}x{size}.png", size, tight=True)
    app_icon(ICONS / "128x128@2x.png", 256, tight=True)
    app_icon(ICONS / "icon.png", 512)
    write_icns(ICONS / "icon.icns")
    write_ico(ICONS / "icon.ico", [16, 24, 32, 48, 64, 256])
    for size in (30, 44, 71, 89, 107, 142, 150, 284, 310):
        app_icon(ICONS / f"Square{size}x{size}Logo.png", size)
    app_icon(ICONS / "StoreLogo.png", 50)

    # Tray. macOS shows 18 pt, so 36 px covers a Retina screen.
    render((ICONS / "tray.svg").read_text(), ICONS / "tray.png", 36)
    linux_glyph = (ICONS / "tray-linux.svg").read_text()
    render(linux_glyph, ICONS / "tray-linux.png", 64)
    # The same glyph in black, for light panels such as KDE Plasma's light theme.
    black = linux_glyph.replace('viewBox="4 4 92 92" fill="#fff"', 'viewBox="4 4 92 92" fill="#000"')
    assert black != linux_glyph, "tray-linux.svg no longer sets fill on its root"
    render(black, ICONS / "tray-linux-black.png", 64)
    # While a VPN tunnel is connected, the rabbit opening fills with the "up" green of the app
    # window (packages/core/src/tokens.ts): the light theme's on the white disc, the dark
    # theme's on the black disc.
    render(lit_rabbit(linux_glyph, "#1a9a5d"), ICONS / "tray-linux-connected.png", 64)
    render(lit_rabbit(black, "#46cf90"), ICONS / "tray-linux-black-connected.png", 64)

    # Expo page (the window build of the installed app).
    app_icon(EXPO / "icon.png", 512)
    app_icon(EXPO / "splash-icon.png", 1024)
    app_icon(EXPO / "favicon.png", 48, tight=True)
    render(placed_mark("#EDF3FF", 512, 256), EXPO / "android-icon-foreground.png", 512)
    render(placed_mark("#FFFFFF", 432, 216), EXPO / "android-icon-monochrome.png", 432)
    render(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><rect width="8" height="8" fill="{NIGHT}"/></svg>', EXPO / "android-icon-background.png", 512)

    # Brand folder: PNG copies for places that do not take SVG (chat, documents, slides).
    app_icon(BRAND / "png/app-icon-1024.png", 1024)
    render(placed_mark(NIGHT, 100, 100), BRAND / "png/mark-512.png", 512)
    render(placed_mark("#FFFFFF", 100, 100), BRAND / "png/mark-white-512.png", 512)
    for name in ("logo", "logo-white"):
        subprocess.run(["rsvg-convert", "-h", "240", "-o", str(BRAND / f"png/{name}.png"), str(BRAND / f"{name}.svg")], check=True)
    # Download site: the page draws these sources as they are.
    for source in (BRAND / "logo.svg", ICONS / "tray.svg"):
        shutil.copy(source, WEB / source.name)
    print("icons made")


if __name__ == "__main__":
    main()
