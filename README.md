<div align="center">

# AutoLumi

**English** | [简体中文](README.zh-CN.md)

**Ultra-lightweight (~280 KB) native Windows 11 tray app for automatic & manual monitor brightness control.**  
Pure Rust + Win32 APIs · Zero Electron / .NET bloat · `< 1 MB` idle RAM · `0%` idle CPU

[![Latest Release](https://img.shields.io/github/v/release/wangxiangg1/AutoLumi?style=flat-square&color=005FB8)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![License](https://img.shields.io/github/license/wangxiangg1/AutoLumi?style=flat-square)](LICENSE)

</div>

---

## Preview

| Brightness Flyout (Light / Dark) | Pure Self-Drawn Windows 11 Fluent Settings |
| :---: | :---: |
| <img src="docs/images/popup-light.png" width="320" alt="Light flyout" /><br/><br/><img src="docs/images/popup-dark.png" width="320" alt="Dark flyout" /> | <img src="docs/images/settings-en.png" width="340" alt="Settings window (English)" /> |

## Why AutoLumi?

| Feature | **AutoLumi** | Twinkle Tray | Monitorian |
| :--- | :---: | :---: | :---: |
| **Tech Stack** | Pure Rust + Win32 | Electron (Chromium) | C# / .NET |
| **Binary Size** | **~280 KB (single `.exe`)** | ~150 MB | ~10 MB + .NET |
| **Idle Memory** | **< 1 MB** (EcoQoS) | ~80–150 MB | ~25–50 MB |
| **DDC/CI + WMI + Software Dimming** | ✅ | ✅ | DDC/CI + WMI |
| **Sunrise / Sunset Auto-Schedule** | ✅ (1-click) | ✅ | Paid add-on |
| **Native Win11 Fluent UI** | ✅ (100% self-drawn) | Web UI | Classic WPF |
| **Auto Chinese / English UI** | ✅ | ✅ | ✅ |

## Features

- **Ultra-Lightweight & Eco-Friendly**: Single portable ~280 KB executable with zero runtime dependencies. Uses Windows EcoQoS and working-set trimming so idle RAM stays under 1 MB with 0% CPU.
- **Universal Display Control**:
  - **External monitors** via hardware **DDC/CI**.
  - **Laptop panels** via **WMI**.
  - **Unsupported displays** via click-through software dimming overlay (automatically excluded from screenshots & screen sharing).
- **Visual Schedule, Smooth Fade & One-Click Sunrise/Sunset**:
  - Interactive rule rows with click/scroll time editing and Fluent brightness sliders (no raw text editing).
  - Configurable **smooth fade transition** (`Instant` / `5s` / `15s` / `30s` / `60s`) so brightness changes gently without harsh jumps, and automatically yields if you adjust brightness manually.
  - Click **Sun times** to detect local sunrise & sunset via direct IP geolocation (bypassing system proxies/VPNs, with offline timezone fallback) and NOAA solar calculations.
  - Smart midnight wrap-around; only triggers when entering a new time slot so manual adjustments are preserved.
- **Global Hotkeys**: Self-drawn shortcut capture pills, 5-level step selector, and automatic popup suppression over exclusive full-screen games.
- **Native Windows 11 Integration**: Pure SDF anti-aliased rendering with `Noto Sans SC` / `Segoe UI Variable` typography, automatic Light/Dark mode, Accent color, rounded corners, Per-Monitor DPI, and auto-detected English / Chinese UI.

## Download & Usage

1. Download **`AutoLumi.exe`** from **[Releases](https://github.com/wangxiangg1/AutoLumi/releases/latest)** (portable, no installation required).
2. Run `AutoLumi.exe` and click the sun icon in the system tray:
   - **Left-click**: Open brightness sliders for all monitors.
   - **Right-click**: Open **Settings…**, toggle **Start with Windows**, or **Exit**.

> **Tip**: To preview a specific UI language manually, launch with `AUTOLUMI_LANG=en` or `AUTOLUMI_LANG=zh`.

## License & Credits

Forked from [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control) under the **MIT License** (see [LICENSE](LICENSE)), enhanced with a pure self-drawn Win11 Fluent Settings window, visual brightness scheduling, one-click local sunrise/sunset sync, and adaptive English/Chinese localization.
