#!/usr/bin/env python3
"""Draws the macOS menu bar icon: the kiln from the app icon as a black template image.

    python3 scripts/make-tray-icon.py   # writes src-tauri/icons/tray-template.rgba (36×36 RGBA)

macOS tints template images to match the menu bar, so only the alpha channel matters.
The raw RGBA file keeps the app free of an image decoder.
"""
import math
import pathlib

SIZE, SS = 36, 8  # pixels (18 pt at 2×) and supersamples per axis
# the arch of the app icon spans x 16–84, y 13.8–84.2 in its 100-unit drawing
X0, Y0, H = 16.0, 13.8, 70.4
SCALE = (SIZE - 1) / H
OFF_X = (SIZE - 68 * SCALE) / 2


def rrect(x, y, rx, ry, w, h, r):
    cx, cy = min(max(x, rx + r), rx + w - r), min(max(y, ry + r), ry + h - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def inside(x, y):
    outer = (16 <= x <= 84 and 47.8 <= y <= 84.2) or (y < 47.8 and math.hypot(x - 50, y - 47.8) <= 34)
    if not outer:
        return False
    door = (31.8 <= x <= 68.2 and 58.7 <= y <= 84.2) or (y < 58.7 and math.hypot(x - 50, y - 58.7) <= 18.2)
    bars = any(rrect(x, y, *b, 2.4) for b in [(36.6, 75.5, 26.8, 4.9), (39.7, 68, 20.6, 4.9), (42.7, 60.4, 14.6, 4.9)])
    return not door or bars


out = bytearray()
for py in range(SIZE):
    for px in range(SIZE):
        hits = 0
        for sy in range(SS):
            for sx in range(SS):
                x = X0 + (px - OFF_X + (sx + 0.5) / SS) / SCALE
                y = Y0 + (py - 0.5 + (sy + 0.5) / SS) / SCALE
                hits += inside(x, y)
        out += bytes([0, 0, 0, round(255 * hits / (SS * SS))])
path = pathlib.Path(__file__).resolve().parent.parent / "src-tauri" / "icons" / "tray-template.rgba"
path.write_bytes(bytes(out))
print(f"wrote {path} ({len(out)} bytes)")
