# -*- coding: utf-8 -*-
"""Capture a window (or full screen) and downscale with box filtering. No deps."""
import ctypes
import struct
import sys
import zlib
from ctypes import wintypes

u = ctypes.windll.user32
g = ctypes.windll.gdi32
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))

out = sys.argv[1]
hwnd = int(sys.argv[2]) if len(sys.argv) > 2 else 0
scale = int(sys.argv[3]) if len(sys.argv) > 3 else 2

if hwnd:
    r = wintypes.RECT()
    u.GetWindowRect(wintypes.HWND(hwnd), ctypes.byref(r))
    x, y = max(0, r.left), max(0, r.top)
    w, h = r.right - x, r.bottom - y
else:
    x = y = 0
    w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)

hdc = u.GetDC(0)
mdc = g.CreateCompatibleDC(hdc)
bmp = g.CreateCompatibleBitmap(hdc, w, h)
old = g.SelectObject(mdc, bmp)
g.BitBlt(mdc, 0, 0, w, h, hdc, x, y, 0x00CC0020)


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
bi.bmiHeader.biHeight = -h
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

ow, oh = w // scale, h // scale
rows = []
for oy in range(oh):
    row = bytearray([0])
    for ox in range(ow):
        acc = [0, 0, 0]
        for dy in range(scale):
            line = data[((oy * scale + dy) * w + ox * scale) * 4:((oy * scale + dy) * w + (ox + 1) * scale) * 4]
            for dx in range(scale):
                p = dx * 4
                acc[0] += line[p + 2]
                acc[1] += line[p + 1]
                acc[2] += line[p]
        n = scale * scale
        row.extend((acc[0] // n, acc[1] // n, acc[2] // n))
    rows.append(bytes(row))
raw = b"".join(rows)


def chunk(tag, payload):
    return (struct.pack(">I", len(payload)) + tag + payload
            + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF))


with open(out, "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", ow, oh, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 6))
            + chunk(b"IEND", b""))
print("saved", out, f"{ow}x{oh}", "from", f"{w}x{h}")
