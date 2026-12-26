#!/usr/bin/env python3
"""Turns a square picture that has its subject in the middle into the icons of the app.

    repair-desktop --shot build/icon.png --size 1024x1024 --icon screw
    python tools/make_icon.py build/icon.png
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

RES = Path(__file__).resolve().parent.parent / "android/res"


def main():
    art = Image.open(sys.argv[1]).convert("RGB")
    # Launchers show the inner two thirds of an adaptive icon and move the rest a little.
    layer = art.resize((432, 432), Image.LANCZOS)
    edge = art.width // 6
    art = art.crop((edge, edge, art.width - edge, art.height - edge))
    out = RES / "drawable-nodpi/icon.webp"
    out.parent.mkdir(exist_ok=True)
    layer.save(out, quality=92)
    # Android 7 and older.
    for name, size in (("mdpi", 48), ("xhdpi", 96), ("xxhdpi", 144)):
        big = art.resize((size * 4, size * 4), Image.LANCZOS).convert("RGBA")
        mask = Image.new("L", big.size)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, size * 4 - 1, size * 4 - 1), size * 4 // 5, fill=255)
        big.putalpha(mask)
        file = RES / f"mipmap-{name}/ic_launcher.png"
        file.parent.mkdir(exist_ok=True)
        big.resize((size, size), Image.LANCZOS).save(file, optimize=True)


if __name__ == "__main__":
    main()
