# M4Dash — Windows 11 Hardware & Local LLM Taskbar Monitor

**M4Dash is a Windows 11 system monitor, hardware monitor, and local LLM taskbar monitor for x64 PCs.** It displays configurable CPU, GPU, memory, VRAM, temperature, disk, network, and local AI inference metrics directly in the Windows taskbar while running quietly in the system tray.

[Download the latest Windows release](https://github.com/themaltsev/M4Dash/releases/latest) · [Report a problem](https://github.com/themaltsev/M4Dash/issues)

> M4Dash currently supports Windows only. macOS and Linux builds are not available yet.

## Install

Choose either package from the [latest release](https://github.com/themaltsev/M4Dash/releases/latest):

- **Windows Setup** (`M4Dash-Setup-<version>-x64.exe`) installs the app for the current user under `%LOCALAPPDATA%\Programs\M4Dash` and creates M4Dash shortcuts.
- **Portable** (`M4Dash-Portable-v<version>-x64.zip`) can be extracted to any writable folder. Run `M4Dash.exe` and keep `settings.json` beside it when replacing or moving the app files.

The app stores its settings next to the executable. When upgrading from M4 PC Monitor, Setup copies the settings and custom fonts into the new M4Dash folder. Portable users should choose a folder where their account can write files.

## What it monitors

- CPU, memory, disks, network interfaces, GPU, and available motherboard sensors.
- GPU utilization and temperature, plus used/total VRAM and its usage percentage.
- Optional local LLM telemetry from LM Studio or RustingStrata: active model, inference phase, current speed, last Prefill/Decode speeds, API availability, and LLM VRAM usage.
- Custom sensor names and user-defined two-row taskbar groups, sensor visibility, ordering, and spacing.

CPU and motherboard readings are provided by LibreHardwareMonitor. Other device metrics are collected by M4Dash. RAM bandwidth is omitted when no reliable live provider is available.

## Screenshots

Screenshots of hardware monitoring, storage and network activity, local LLM telemetry, taskbar output, layout, sensor names, and general settings:

<p align="center">
  <img src="docs/screenshots/settings-sensors.png" alt="M4Dash hardware sensor dashboard with CPU, GPU, motherboard, and fan readings" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/dashboard-drives-network.png" alt="M4Dash dashboard cards for disk activity and network traffic" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/settings-llm.png" alt="M4Dash local LLM dashboard with model, speed, Prefill and Decode telemetry, API status, and VRAM usage" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/taskbar-metrics.png" alt="M4Dash hardware and local LLM metrics displayed in the Windows taskbar" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/settings-layout.png" alt="M4Dash taskbar layout editor with live preview and custom groups" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/settings-names.png" alt="M4Dash custom names for hardware sensors and taskbar metrics" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/settings-general.png" alt="M4Dash general settings for language, startup, theme, accent, interface sounds, and updates" width="100%">
</p>

## Configure

Open **M4Dash** from the tray menu to edit settings:

- **Sensors** — enable hardware devices and inspect live readings and sensor history.
- **Layout** — choose which values appear in each taskbar group, adjust group widths and spacing with a live preview, and have changes saved and applied automatically.
- **Names** — customize the labels used for processors, memory, storage, motherboard sensors, and fans.
- **LLM** — select automatic detection, LM Studio, or RustingStrata and configure their local API addresses. Automatic mode prefers RustingStrata, then falls back to LM Studio; live telemetry includes generation speed and recent Prefill/Decode rates when provided by the runtime.
- **General** — configure background startup with Windows, refresh interval, language, theme, and update controls.

Settings are applied to the live taskbar and saved automatically as you edit; no separate Save confirmation is needed.

The interface uses a larger Windows-style Segoe UI font. Font, text size, and color settings apply only to taskbar metrics. The theme can follow Windows (**System**) or be set to Light or Dark. English is the default; Russian, Brazilian Portuguese, Persian, Spanish, French, Italian, and Chinese are also available.

Launching M4Dash manually opens the settings window. If it is already running hidden in the tray, launching the desktop shortcut again opens the existing window without starting another instance. Enable **Start with Windows (in the background)** to start hidden in the system tray at sign-in; taskbar metrics continue refreshing, and the tray icon can open the window or exit.

## Updates

M4Dash checks GitHub Releases at startup. You can also use **Check for updates** in General: M4Dash reports when an update is found and starts downloading the installer in the background, or reports that no update is available. After the download completes, choose **Restart and update** to install it. The installer is verified using its SHA-256 sidecar when available, updates into the current app folder, and preserves `settings.json`.

## Build from source

The release workflow builds the Windows MSVC app, M4Dash Setup installer, Portable ZIP, and SHA-256 checksums on GitHub Actions. For compatibility, releases also include an old-name Setup alias so earlier M4Dash versions can update. A local build requires Rust and NSIS 3:

```powershell
cargo build --release --target x86_64-pc-windows-gnu
./scripts/package-portable.ps1 -TargetTriple x86_64-pc-windows-gnu
./scripts/build-windows-setup.ps1 -TargetTriple x86_64-pc-windows-gnu
```

The setup script calls the Portable packager and requires `makensis` to be available on `PATH` (or in the standard NSIS installation directory).
