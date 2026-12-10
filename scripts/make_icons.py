#!/usr/bin/env python3
# Makes every icon file of the app from the SVG sources (edit these, never the PNG files): in
# apps/desktop/src-tauri/icons/ icon.svg (48 px and up), icon-small.svg (16 to 32 px), tray.svg (macOS
# menu bar, template image), tray-linux.svg (white); and brand/mark.svg, logo.svg, logo-white.svg.
# Needs `rsvg-convert` (librsvg). `icon.icns` needs macOS `iconutil`; elsewhere the old file stays.
# Example: python3 scripts/make_icons.py
import pathlib, shutil, struct, subprocess, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICONS, EXPO, BRAND = ROOT / "apps/desktop/src-tauri/icons", ROOT / "apps/expo/assets", ROOT / "brand"
FULL_CANVAS, TIGHT, NIGHT = 'viewBox="0 0 1024 1024"', 'viewBox="60 60 904 904"', "#0C1D5E"
# macOS wants a wide empty margin around the tile, but Linux launchers show icons edge to edge, so "tight" files cut most of it.

# Draws SVG text into a square PNG and checks its size.
def render(svg_text: str, out: pathlib.Path, size: int) -> pathlib.Path:
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out)], input=svg_text.encode(), check=True)
    width, height = struct.unpack(">II", out.read_bytes()[16:24])  # Bytes 16 to 24 of a PNG hold its width and height.
    assert (width, height) == (size, size), f"{out.name} is {width}x{height}, expected {size}"
    return out

# Draws the app icon at one size; the small drawing is for 32 px and less.
def app_icon(out: pathlib.Path, size: int, tight: bool = False) -> pathlib.Path:
    source = ICONS / ("icon-small.svg" if size <= 32 else "icon.svg")
    text = source.read_text()
    assert FULL_CANVAS in text, f"{source.name} must keep {FULL_CANVAS}"
    return render(text.replace(FULL_CANVAS, TIGHT, 1) if tight else text, out, size)

# Writes a Windows .ico file that holds one PNG for each size.
def write_ico(out: pathlib.Path, sizes: list[int]) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        images = [app_icon(pathlib.Path(tmp) / f"{size}.png", size, tight=True).read_bytes() for size in sizes]
    offset, entries = 6 + 16 * len(sizes), b""
    for size, image in zip(sizes, images):
        # In an .ico entry, 0 means 256 px.
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    out.write_bytes(struct.pack("<HHH", 0, 1, len(sizes)) + entries + b"".join(images))

def write_icns(out: pathlib.Path) -> None:
    if shutil.which("iconutil") is None:
        return print(f"skipped {out.name}: iconutil is macOS only, the old file stays")
    with tempfile.TemporaryDirectory() as tmp:
        iconset = pathlib.Path(tmp) / "icon.iconset"
        for points in (16, 32, 128, 256, 512):
            app_icon(iconset / f"icon_{points}x{points}.png", points)
            app_icon(iconset / f"icon_{points}x{points}@2x.png", points * 2)
        subprocess.run(["iconutil", "--convert", "icns", "--output", str(out), str(iconset)], check=True)

def main() -> None:
    # Desktop app. The PNG files go into the Linux package (hicolor icon theme), so they are tight.
    pngs = [(f"{size}x{size}.png", size, True) for size in (16, 24, 32, 48, 64, 128, 256, 512)]
    pngs += [(f"Square{size}x{size}Logo.png", size, False) for size in (30, 44, 71, 89, 107, 142, 150, 284, 310)]
    for name, size, tight in pngs + [("128x128@2x.png", 256, True), ("icon.png", 512, False), ("StoreLogo.png", 50, False)]:
        app_icon(ICONS / name, size, tight)
    write_icns(ICONS / "icon.icns")
    write_ico(ICONS / "icon.ico", [16, 24, 32, 48, 64, 256])
    # Tray. macOS shows 18 pt, so 36 px covers a Retina screen.
    for name, size in (("tray", 36), ("tray-linux", 64)):
        render((ICONS / f"{name}.svg").read_text(), ICONS / f"{name}.png", size)

    # Expo page (the window build of the installed app).
    placed = lambda color, canvas, size: (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {canvas} {canvas}">'
        + (BRAND / "mark.svg").read_text().replace("currentColor", color).replace(
            'width="100" height="100"', f'x="{(canvas - size) / 2}" y="{(canvas - size) / 2}" width="{size}" height="{size}"', 1)
        + "</svg>")
    for name, size, tight in (("icon.png", 512, False), ("splash-icon.png", 1024, False), ("favicon.png", 48, True)):
        app_icon(EXPO / name, size, tight)
    render(placed("#EDF3FF", 512, 256), EXPO / "android-icon-foreground.png", 512)
    render(placed("#FFFFFF", 432, 216), EXPO / "android-icon-monochrome.png", 432)
    render(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><rect width="8" height="8" fill="{NIGHT}"/></svg>', EXPO / "android-icon-background.png", 512)

    # Brand folder: PNG copies for places that do not take SVG (chat, documents, slides).
    app_icon(BRAND / "png/app-icon-1024.png", 1024)
    for suffix, color in (("", NIGHT), ("-white", "#FFFFFF")):
        render((BRAND / "mark.svg").read_text().replace("currentColor", color), BRAND / f"png/mark{suffix}-512.png", 512)
    for name in ("logo", "logo-white"):
        subprocess.run(["rsvg-convert", "-h", "240", "-o", str(BRAND / f"png/{name}.png"), str(BRAND / f"{name}.svg")], check=True)
    # Download site: the page draws these sources as they are.
    for source in (BRAND / "logo.svg", ICONS / "tray.svg"):
        shutil.copy(source, ROOT / "apps/web/public" / source.name)
    print("icons made")

if __name__ == "__main__":
    main()
