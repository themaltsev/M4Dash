# M4Dash icons

`frontend/public/logo.png` is the canonical M4Dash logo. Generated deliverables:

- `windows/M4Dash.ico`: multi-resolution 16, 24, 32, 48, 64, 128, and 256 px Windows icon.
- `macos/M4Dash.icns`: PNG-backed ICNS with 16–1024 px icon representations.
- `linux/hicolor/`: standard application PNG sizes.
- `app-64.rgba`: embedded 64×64 RGBA pixels used by the Rust window and tray icon.

Regenerate the platform icons and browser favicon from that PNG with `python3 scripts/generate-icons.py` (requires Pillow). The installer, portable shortcut, window, and tray use generated variants of the same logo.
