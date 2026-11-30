<div align="center">

# AutoLumi

**English** | [简体中文](README.zh-CN.md)

**Ultra-lightweight (~165 KB) native Windows 10/11 tray app for automatic monitor brightness & native Auto Dark Mode.**  
Pure Rust + Win32 APIs · Zero Electron / .NET bloat · `< 1 MB` idle RAM · `0%` idle CPU

[![Latest Release](https://img.shields.io/github/v/release/wangxiangg1/AutoLumi?style=flat-square&color=005FB8)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![License](https://img.shields.io/github/license/wangxiangg1/AutoLumi?style=flat-square)](LICENSE)

</div>

---

## Preview

| Brightness Flyout (Light / Dark) | Scheduled Brightness (3-Tab Fluent UI) | Automatic Dark Mode |
| :---: | :---: | :---: |
| <img src="docs/images/popup-light.png" width="260" alt="Light flyout" /><br/><br/><img src="docs/images/popup-dark.png" width="260" alt="Dark flyout" /> | <img src="docs/images/settings-en.png" width="300" alt="Settings window (English)" /> | <img src="docs/images/darkmode-en.png" width="300" alt="Automatic Dark Mode (English)" /> |

## Why AutoLumi?

| Feature | **AutoLumi** | Twinkle Tray | Auto Dark Mode |
| :--- | :---: | :---: | :---: |
| **Tech Stack** | Pure Rust + Win32 | Electron (Chromium) | C# / .NET |
| **Binary Size** | **~165 KB (single `.exe`)** | ~150 MB | ~15 MB + .NET |
| **Idle Memory** | **< 1 MB** (EcoQoS) | ~80–150 MB | ~30–60 MB |
| **DDC/CI + WMI + Software Dimming** | ✅ | ✅ | ❌ |
| **Native Auto Dark Mode** | ✅ (Apps / System independent) | ❌ | ✅ |
| **Sunrise / Sunset Auto-Schedule** | ✅ (Offline local recalc) | ✅ | ✅ |
| **Native Win11 Fluent UI** | ✅ (100% self-drawn, 3 tabs) | Web UI | WPF |
| **Auto Chinese / English UI** | ✅ | ✅ | ✅ |

## Features

- **Ultra-Lightweight & Eco-Friendly**: Single portable ~165 KB executable with zero runtime dependencies. Uses Windows EcoQoS and working-set trimming so idle RAM stays under 1 MB with 0% CPU.
- **Universal Display Control**:
  - **External monitors** via hardware **DDC/CI**.
  - **Laptop panels** via **WMI**.
  - **Unsupported displays** via click-through software dimming overlay (automatically excluded from screenshots & screen sharing).
- **Native Automatic Dark Mode**:
  - **Dual Schedule Modes**: Switch Windows Light/Dark theme on a fixed schedule or follow local **sunrise / sunset** with customizable `±120 min` offsets and midnight wrap-around.
  - **Granular Scope & Win11 Protection**: Independently toggle **Apps** (`AppsUseLightTheme`) and **System / Taskbar** (`SystemUsesLightTheme`), with automatic Win11 `ColorPrevalence` preservation so the taskbar never gets stuck half-light/half-dark.
  - **Non-Intrusive & Smart Deferral**: Delays theme switching during exclusive full-screen D3D games, waits 4 seconds after cold startup for Explorer readiness, and respects manual overrides until the next time slot.
- **Visual Brightness Schedule & Smooth Fade**:
  - Interactive rule rows with click/scroll time editing and Fluent brightness sliders (no raw text editing).
  - Configurable **smooth fade transition** (`Instant` / `5s` / `15s` / `30s` / `60s`) that automatically yields if you adjust brightness manually.
- **Persisted Sunrise/Sunset & Sleep-Resume Sync**:
  - Detects coordinates once via direct IP geolocation (bypassing proxies/VPNs, with timezone fallback) and persists them locally so daily startup, midnight rollover, and sleep-resume recalculate with **zero network requests**.
  - Automatically refreshes monitor handles and catches up both brightness and Light/Dark theme immediately upon waking from sleep (`WM_POWERBROADCAST`).
- **3-Tab Native Win11 Settings & Global Hotkeys**:
  - Clean 3-tab Fluent interface (**Brightness** / **Dark Mode** / **General**), self-drawn shortcut capture pills, 5-level step selector, full-screen game popup suppression, and quick manual theme toggle in the tray menu.

## Download & Usage

1. Download **`AutoLumi.exe`** from **[Releases](https://github.com/wangxiangg1/AutoLumi/releases/latest)** (portable, no installation required).
2. Run `AutoLumi.exe` and click the sun icon in the system tray:
   - **Left-click**: Open brightness sliders for all monitors.
   - **Right-click**: **Switch to Light/Dark Mode** immediately, open **Settings…**, toggle **Start with Windows**, or **Exit**.

> **Tip**: To preview a specific UI language manually, launch with `AUTOLUMI_LANG=en` or `AUTOLUMI_LANG=zh`.

## License & Credits

Forked from [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control) under the **MIT License** (see [LICENSE](LICENSE)), rebuilt with a modular 3-tab Win11 Fluent Settings window, visual brightness scheduling, native Auto Dark Mode, persisted local sunrise/sunset calculations, and adaptive English/Chinese localization.
