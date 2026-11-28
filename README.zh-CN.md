<div align="center">

# AutoLumi（微光定时）

[English](README.md) | **简体中文**

**超轻量级（仅约 280 KB）Windows 11 原生托盘显示器亮度自动调节工具。**  
纯 Rust + Win32 API · 零 Electron / .NET 依赖 · 待机内存 `< 1 MB` · 空闲 CPU `0%`

[![Latest Release](https://img.shields.io/github/v/release/wangxiangg1/AutoLumi?style=flat-square&color=005FB8)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![License](https://img.shields.io/github/license/wangxiangg1/AutoLumi?style=flat-square)](LICENSE)

</div>

---

## 界面预览

| 亮度调节浮窗（浅色 / 深色） | 纯自绘 Windows 11 Fluent 设置界面 |
| :---: | :---: |
| <img src="docs/images/popup-light.png" width="320" alt="浅色亮度浮窗" /><br/><br/><img src="docs/images/popup-dark.png" width="320" alt="深色亮度浮窗" /> | <img src="docs/images/settings-zh.png" width="340" alt="中文设置窗口" /> |

## 与同类工具对比

| 特性 | **AutoLumi** | Twinkle Tray | Monitorian |
| :--- | :---: | :---: | :---: |
| **技术栈** | 纯 Rust + Win32 | Electron (Chromium) | C# / .NET |
| **体积** | **约 280 KB（单文件）** | 约 150 MB | 约 10 MB + .NET |
| **待机内存** | **< 1 MB**（EcoQoS） | 约 80 - 150 MB | 约 25 - 50 MB |
| **DDC/CI + WMI + 软调光** | ✅ | ✅ | DDC/CI + WMI |
| **当地日出日落自动定时** | ✅（一键同步） | ✅ | 付费插件 |
| **原生 Win11 Fluent 风格** | ✅（100% 纯自绘） | Web 界面 | 传统 WPF |
| **中英文自适应** | ✅ | ✅ | ✅ |

## 核心特性

- **极致轻量省电**：单文件便携 exe 仅约 280 KB，零运行时依赖；空闲时自动启用 Windows EcoQoS 并压缩工作集，常驻内存不到 1 MB、CPU 0%。
- **全显示器兼容**：
  - **外接显示器**：通过原生 **DDC/CI** 协议直接调节硬件背光。
  - **笔记本内屏**：通过 **WMI** 调节硬件背光。
  - **不支持硬件调光的屏幕**：自动降级为防误触透明遮罩软调光（已排除截屏与录屏影响）。
- **可视化定时调节、平滑过渡 & 一键日出日落**：
  - 直观的规则列表，支持点击或滚轮微调时间，拖动同款 Fluent 滑块设定亮度，告别手写规则文本。
  - 支持可调节的 **平滑渐变过渡**（`即时` / `5秒` / `15秒` / `30秒` / `60秒`），到点柔和渐变不刺眼；过渡中途手动调光自动让权。
  - 点击 **「☀ 日出日落」** 优先直连获取本机真实城市坐标（自动绕过代理/VPN，离线按时区兜底），按 NOAA 天文公式计算当日日出与日落时间并一键填入。
  - 支持跨午夜自动匹配，仅在进入新时段时触发，不打断平时手动调节。
- **全局快捷键**：自绘快捷键录入胶囊（点击录入、一键清除）、5 档调节幅度分段切换，支持全屏游戏时自动隐藏弹窗。
- **原生 Win11 体验与中英自适应**：全自绘 SDF 抗锯齿渲染，优先使用 `Noto Sans SC` / `Segoe UI Variable` 字体，自动跟随系统深/浅色主题、强调色与多屏 DPI，并按 Windows 系统语言自动切换中文或英文界面。

## 下载与使用

1. 前往 **[Releases（发行版）](https://github.com/wangxiangg1/AutoLumi/releases/latest)** 下载 **`AutoLumi.exe`**（绿色免安装，双击即用）。
2. 启动后在右下角系统托盘点击太阳图标：
   - **左键单击**：弹出所有显示器的亮度调节滑块。
   - **右键单击**：打开 **设置…**、开启/关闭 **开机自启** 或 **退出**。

> **提示**：如需手动强制指定界面语言，可通过环境变量 `AUTOLUMI_LANG=zh` 或 `AUTOLUMI_LANG=en` 启动。

## 开源协议与致谢

本项目基于 [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control)（**MIT License**）二次开发，重构了纯自绘 Win11 Fluent 设置界面，新增可视化定时亮度调节、一键当地日出日落同步与中英文自适应支持。
