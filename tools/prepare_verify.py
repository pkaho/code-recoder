# -*- coding: utf-8 -*-
"""Prepare an isolated folder with the built exe + a COPY of the real DB."""
import os
import shutil

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VERIFY = os.path.join(ROOT, "verify")
EXE_SRC = os.path.join(ROOT, "src-tauri", "target", "release", "movie-code-recorder.exe")
REAL_DB = r"C:\Users\panjh\Desktop\movie_code_recoder\works.db"

os.makedirs(VERIFY, exist_ok=True)
shutil.copy2(EXE_SRC, os.path.join(VERIFY, "MovieCodeRecorder.exe"))
shutil.copy2(REAL_DB, os.path.join(VERIFY, "works.db"))
with open(os.path.join(VERIFY, "config.txt"), "w", encoding="utf-8") as f:
    f.write(os.path.join(VERIFY, "works.db") + "\n夏乃向日葵\ngruvbox-light\n")
print("verify dir:", VERIFY)
print("exe size:", os.path.getsize(os.path.join(VERIFY, "MovieCodeRecorder.exe")))
