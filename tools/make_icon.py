# -*- coding: utf-8 -*-
"""Generate a modern app icon (PNG 512 + ICO) without third-party deps."""
import math
import os
import struct
import zlib

SIZE = 512
SS = 2  # supersampling
W = SIZE * SS


def px(x, y):
    """Return RGBA for logical coordinate (0..SIZE)."""
    x, y = x / SS, y / SS
    # rounded rect background (radius 112)
    r = 112.0
    cx = min(max(x, r), SIZE - r)
    cy = min(max(y, r), SIZE - r)
    d = math.hypot(x - cx, y - cy)
    aa = 2.0
    alpha = max(0.0, min(1.0, (r - d) / aa + 0.5))
    if alpha <= 0:
        return (0, 0, 0, 0)
    # diagonal gradient indigo -> violet blue
    t = min(1.0, max(0.0, (x + y) / (SIZE * 2)))
    bg = (int(79 + 20 * t), int(91 + 34 * t), int(221 + 20 * t), 255)

    # White rounded "C" bracket + check mark
    fg = None
    # Left chevron "<" (two thick strokes)
    def seg_dist(px_, py_, ax, ay, bx, by):
        vx, vy = bx - ax, by - ay
        wx, wy = px_ - ax, py_ - ay
        u = max(0.0, min(1.0, (wx * vx + wy * vy) / (vx * vx + vy * vy)))
        return math.hypot(px_ - (ax + u * vx), py_ - (ay + u * vy))

    strokes = [
        (196, 168, 150, 256),
        (150, 256, 196, 344),
        (316, 168, 362, 256),
        (362, 256, 316, 344),
        (232, 258, 272, 298),
        (272, 298, 342, 220),
    ]
    half = 18.0
    best = min(seg_dist(x, y, *s) for s in strokes)
    ink = max(0.0, min(1.0, (half - best) / aa + 0.5))
    if ink > 0:
        fg = (255, 255, 255, int(255 * ink))
    if fg is None:
        return bg
    a = fg[3] / 255.0
    ba = alpha
    out_a = a + ba * (1 - a)
    if out_a == 0:
        return (0, 0, 0, 0)
    rgb = tuple(int((fg[i] * a + bg[i] * ba * (1 - a)) / out_a) for i in range(3))
    return (*rgb, int(out_a * 255))


def make_png(size):
    rows = []
    scale = size / SIZE
    for j in range(size):
        row = bytearray([0])
        for i in range(size):
            r, g, b, a = px((i + 0.5) / scale, (j + 0.5) / scale)
            row.extend((r, g, b, a))
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def make_ico(png):
    # ICO with PNG payload (supported on Windows Vista+)
    header = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(png), 22)
    return header + entry + png


def main():
    out = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "src-tauri", "icons")
    os.makedirs(out, exist_ok=True)
    big = make_png(SIZE)
    for name, data in [
        ("icon.png", big),
        ("icon_128.png", make_png(128)),
        ("icon_256.png", make_png(256)),
        ("icon.ico", make_ico(make_png(256))),
    ]:
        with open(os.path.join(out, name), "wb") as f:
            f.write(data)
        print("wrote", name, len(data))


if __name__ == "__main__":
    main()
