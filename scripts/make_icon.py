#!/usr/bin/env python3
"""Genera le icone di Dropall a partire dagli SVG in assets/.

Uso:  python3 scripts/make_icon.py
Richiede Pillow e Playwright con Chromium (serve solo per rendere gli SVG).

Sorgenti: icon (programma), torrent (file .torrent), partial (download incompleti .dropall).
Ognuna ha una variante «-small», semplificata, usata fino a 24 pixel.
Output: assets/icon.png  assets/icon.icns  assets/<nome>.ico  assets/hicolor/ (Linux)
"""
import io
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

OUT = Path(__file__).resolve().parent.parent / "assets"
SMALL_UP_TO = 24
ICO_SIZES = [16, 20, 24, 32, 48, 64, 128, 256]
LINUX_SIZES = [16, 24, 256]
# nome del sorgente -> posizione nel tema di icone di Linux
ICONS = {
    "icon": "apps/dropall.png",
    "torrent": "mimetypes/application-x-bittorrent.png",
    "partial": "mimetypes/application-x-dropall-partial.png",
}


def render(page, name):
    svg = (OUT / f"{name}.svg").read_text(encoding="utf-8")
    svg = svg.replace("<svg ", '<svg width="1024" height="1024" style="display:block" ', 1)
    page.set_content(f'<!doctype html><body style="margin:0;background:transparent">{svg}</body>')
    png = page.screenshot(omit_background=True, clip={"x": 0, "y": 0, "width": 1024, "height": 1024})
    return Image.open(io.BytesIO(png)).convert("RGBA")


with sync_playwright() as p:
    browser = p.chromium.launch()
    page = browser.new_page(viewport={"width": 1024, "height": 1024})
    art = {n: (render(page, n), render(page, f"{n}-small")) for n in ICONS}
    browser.close()


def sized(name, size):
    big, small = art[name]
    return (small if size <= SMALL_UP_TO else big).resize((size, size), Image.LANCZOS)


for name, linux in ICONS.items():
    images = [sized(name, s) for s in ICO_SIZES]
    images[-1].save(OUT / f"{name}.ico", sizes=[(s, s) for s in ICO_SIZES], append_images=images[:-1])
    for s in LINUX_SIZES:
        dest = OUT / "hicolor" / f"{s}x{s}" / linux
        dest.parent.mkdir(parents=True, exist_ok=True)
        sized(name, s).save(dest, optimize=True)

sized("icon", 512).save(OUT / "icon.png", optimize=True)
art["icon"][0].save(OUT / "icon.icns")
print("Icone create in", OUT)
