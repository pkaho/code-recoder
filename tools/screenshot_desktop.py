# -*- coding: utf-8 -*-
"""Capture the primary desktop screen to PNG using Win32 GDI (no dependencies)."""
import ctypes
import struct
import sys
import zlib
from ctypes import wintypes

u = ctypes.windll.user32
g = ctypes.windll.gdi32
u.SetProcessDPIAware()
w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
hdc = u.GetDC(0)
mdc = g.CreateCompatibleDC(hdc)
bmp = g.CreateCompatibleBitmap(hdc, w, h)
old = g.SelectObject(mdc, bmp)
g.BitBlt(mdc, 0, 0, w, h, hdc, 0, 0, 0x00CC0020)


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG),
        ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
        ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
        ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD),
    ]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [("bmiHeader", BITMAPINFOHEADER), ("bmiColors", wintypes.DWORD * 3)]


bi = BITMAPINFO()
bi.bmiHeader.biSize = ctypes.sizeof(BITMAPINFOHEADER)
bi.bmiHeader.biWidth = w
bi.bmiHeader.biHeight = -h  # top-down
bi.bmiHeader.biPlanes = 1
bi.bmiHeader.biBitCount = 32
bi.bmiHeader.biCompression = 0
buf = ctypes.create_string_buffer(w * h * 4)
g.GetDIBits(mdc, bmp, 0, h, buf, ctypes.byref(bi), 0)
data = buf.raw
g.SelectObject(mdc, old)
g.DeleteObject(bmp)
g.DeleteDC(mdc)
u.ReleaseDC(0, hdc)

rows = []
for y in range(h):
    line = data[y * w * 4:(y + 1) * w * 4]
    row = bytearray([0])
    for x in range(w):
        b, gg, r = line[x * 4], line[x * 4 + 1], line[x * 4 + 2]
        row.extend((r, gg, b))
    rows.append(bytes(row))
raw = b"".join(rows)


def chunk(tag, payload):
    return (struct.pack(">I", len(payload)) + tag + payload
            + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF))


out = sys.argv[1] if len(sys.argv) > 1 else "real_app.png"
with open(out, "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 6))
            + chunk(b"IEND", b""))
print("saved", out, w, h)
