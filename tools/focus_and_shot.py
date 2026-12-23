# -*- coding: utf-8 -*-
"""Temporarily minimize covering windows, bring target app forward, screenshot, restore."""
import ctypes
import subprocess
import sys
from ctypes import wintypes

u = ctypes.windll.user32
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
u.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
u.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int,
                           ctypes.c_int, ctypes.c_int, wintypes.UINT]

target_title = sys.argv[1]
out = sys.argv[2]
scale = sys.argv[3] if len(sys.argv) > 3 else "2"

CB = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
windows = []


def cb(h, lp):
    if u.IsWindowVisible(h):
        n = u.GetWindowTextLengthW(h)
        if n:
            b = ctypes.create_unicode_buffer(n + 1)
            u.GetWindowTextW(h, b, n + 1)
            r = wintypes.RECT()
            u.GetWindowRect(h, ctypes.byref(r))
            if (r.right - r.left) > 600 and (r.bottom - r.top) > 400:
                windows.append((h, b.value))
    return True


u.EnumWindows(CB(cb), 0)
target = None
minimized = []
for h, title in windows:
    if target_title in title:
        target = h
    else:
        u.ShowWindow(h, 6)  # SW_MINIMIZE
        minimized.append((h, title))

if target is None:
    print("TARGET NOT FOUND", [t for _, t in windows])
    sys.exit(1)

u.ShowWindow(target, 9)
u.SetWindowPos(target, wintypes.HWND(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040)
try:
    subprocess.check_call([sys.executable, "D:/myProjects/code-recoder/tools/screenshot_scaled.py", out, str(target), scale])
finally:
    for h, _ in minimized:
        u.ShowWindow(h, 9)
