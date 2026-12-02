#!/usr/bin/env python3
"""Generate M4Dash application icons from the frontend's canonical logo PNG.
Requires Pillow (`python -m pip install Pillow`).
"""
from pathlib import Path
import io
import struct
from PIL import Image

PROJECT = Path(__file__).resolve().parents[1]
ROOT = PROJECT / "assets" / "icons"
SOURCE = PROJECT / "frontend" / "public" / "logo.png"
(ROOT / "windows").mkdir(parents=True, exist_ok=True)
SIZES = [16, 24, 32, 48, 64, 128, 256, 512, 1024]
source = Image.open(SOURCE).convert("RGBA")
images = {}
for size in SIZES:
    output = ROOT / "linux" / "hicolor" / f"{size}x{size}" / "apps" / "m4dash.png"
    output.parent.mkdir(parents=True, exist_ok=True)
    images[size] = source.resize((size, size), Image.Resampling.LANCZOS)
    images[size].save(output, format="PNG")

images[256].save(ROOT / "windows" / "M4Dash.ico", format="ICO", sizes=[(n, n) for n in [16, 24, 32, 48, 64, 128, 256]])
(ROOT.parent / "M4Dash.ico").write_bytes((ROOT / "windows" / "M4Dash.ico").read_bytes())
(ROOT / "app-64.rgba").write_bytes(images[64].tobytes())
images[256].save(PROJECT / "frontend" / "public" / "favicon.ico", format="ICO", sizes=[(n, n) for n in [16, 24, 32, 48, 64, 128, 256]])

# macOS ICNS using PNG-backed icon family chunks.
entries = [(16, b"icp4"), (32, b"icp5"), (64, b"icp6"), (128, b"ic07"), (256, b"ic08"), (512, b"ic09"), (1024, b"ic10")]
chunks = []
for size, kind in entries:
    encoded = io.BytesIO()
    images[size].save(encoded, format="PNG")
    payload = encoded.getvalue()
    chunks.append(kind + struct.pack(">I", len(payload) + 8) + payload)
contents = b"icns" + struct.pack(">I", 8 + sum(map(len, chunks))) + b"".join(chunks)
(ROOT / "macos" / "M4Dash.icns").write_bytes(contents)
print("Generated Windows ICO, macOS ICNS, Linux hicolor icons, and embedded 64x64 RGBA.")
