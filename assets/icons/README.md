# M4Dash icons

`M4Dash.svg` is the canonical supplied vector. Generated deliverables:

- `windows/M4Dash.ico`: multi-resolution 16, 24, 32, 48, 64, 128, and 256 px Windows icon.
- `macos/M4Dash.icns`: PNG-backed ICNS with 16–1024 px icon representations.
- `linux/hicolor/`: standard application PNG sizes and `linux/scalable/apps/m4dash.svg`.
- `app-64.rgba`: embedded 64×64 RGBA pixels used by the Rust window and tray icon.

Regenerate all raster and container formats from the SVG with `python3 scripts/generate-icons.py` (requires ImageMagick `convert` and Pillow). The existing portable EXE and shortcut use the same Windows ICO.
