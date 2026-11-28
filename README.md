# AutoLumi

**English** | [简体中文](README.zh-CN.md)

An ultra-lightweight, native Windows system tray tool for automatic and manual monitor brightness control — built in pure Rust and raw Win32 APIs (no Electron, no .NET bloat).

Forked from [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control) (MIT License), enhanced with **time-based automatic brightness scheduling**, a **unified Windows 11-style Settings window**, and **Chinese localization**.

## Features

- **Ultra-Lightweight**: Single ~230 KB executable, **< 1 MB RAM** and **0% CPU** when idle (uses Windows EcoQoS and working-set trimming).
- **Universal Display Support**:
  - External monitors via hardware **DDC/CI**.
  - Laptop built-in displays via **WMI**.
  - Fallback click-through overlay dimming for unsupported screens.
- **Time-Based Auto Brightness**:
  - Set multiple 24-hour rules (e.g. `08:00 = 80`, `22:00 = 30`).
  - Smart midnight wrap-around; only triggers when entering a new time slot so it never overrides your manual adjustments.
- **Global Hotkeys**: Customize brightness up/down shortcuts and step size, with automatic popup hiding over full-screen games.
- **Native Windows 11 Look**: Follows system light/dark mode and accent color, with a clean unified Settings window and one-click auto-start.

## Download & Usage

1. Download `AutoLumi.exe` from **[Releases](https://github.com/wangxiangg1/AutoLumi/releases/latest)** (portable, no installation required).
2. Run `AutoLumi.exe` and click the sun icon in the system tray:
   - **Left-click**: Adjust brightness sliders for all monitors.
   - **Right-click**: Open **Settings** (Schedule & Hotkeys), **Start with Windows**, or **Exit**.

## License & Credits

Based on [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control) under the **MIT License** (see [LICENSE](LICENSE)).
