<div align="center">

# AutoLumi（微光定时）

[English](README.md) | **简体中文**

**超轻量级（仅约 165 KB）Windows 10/11 原生托盘自动亮度与自动深色模式工具。**  
纯 Rust + Win32 API · 零 Electron / .NET 依赖 · 待机内存 `< 1 MB` · 空闲 CPU `0%`

[![Latest Release](https://img.shields.io/github/v/release/wangxiangg1/AutoLumi?style=flat-square&color=005FB8)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square)](https://github.com/wangxiangg1/AutoLumi/releases/latest)
[![License](https://img.shields.io/github/license/wangxiangg1/AutoLumi?style=flat-square)](LICENSE)

</div>

---

## 界面预览

| 亮度调节浮窗（浅色 / 深色） | 定时亮度（3 页签 Fluent 设置） | 原生自动深色模式 |
| :---: | :---: | :---: |
| <img src="docs/images/popup-light.png" width="260" alt="浅色亮度浮窗" /><br/><br/><img src="docs/images/popup-dark.png" width="260" alt="深色亮度浮窗" /> | <img src="docs/images/settings-zh.png" width="300" alt="中文设置窗口" /> | <img src="docs/images/darkmode-zh.png" width="300" alt="自动深色模式设置" /> |

## 与同类工具对比

| 特性 | **AutoLumi** | Twinkle Tray | Auto Dark Mode |
| :--- | :---: | :---: | :---: |
| **技术栈** | 纯 Rust + Win32 | Electron (Chromium) | C# / .NET |
| **体积** | **约 165 KB（单文件）** | 约 150 MB | 约 15 MB + .NET |
| **待机内存** | **< 1 MB**（EcoQoS） | 约 80 - 150 MB | 约 30 - 60 MB |
| **DDC/CI + WMI + 软调光** | ✅ | ✅ | ❌ |
| **原生自动深色模式** | ✅（应用 / 任务栏独立切换） | ❌ | ✅ |
| **当地日出日落自动定时** | ✅（本地持久化，每日零联网重算） | ✅ | ✅ |
| **原生 Win11 Fluent 风格** | ✅（100% 纯自绘 3 页签） | Web 界面 | 传统 WPF |
| **中英文自适应** | ✅ | ✅ | ✅ |

## 核心特性

- **极致轻量省电**：单文件便携 exe 仅约 165 KB，零运行时依赖；空闲时自动启用 Windows EcoQoS 并压缩工作集，常驻内存不到 1 MB、CPU 0%。
- **全显示器兼容**：
  - **外接显示器**：通过原生 **DDC/CI** 协议直接调节硬件背光。
  - **笔记本内屏**：通过 **WMI** 调节硬件背光。
  - **不支持硬件调光的屏幕**：自动降级为防误触透明遮罩软调光（已排除截屏与录屏影响）。
- **原生自动深色模式（Auto Dark Mode）**：
  - **双模式定时**：支持「固定时间」与「跟随日出日落（支持 `±120 分钟` 偏移）」自动切换 Windows 浅色/深色主题，支持跨午夜回环。
  - **细粒度作用域与 Win11 避坑保护**：支持独立控制 **应用主题（Apps）** 与 **系统/任务栏主题（System）**，并自动备份与恢复 Win11 `ColorPrevalence` 强调色状态，防止任务栏卡在半深半浅。
  - **防打断与手动让权**：全屏独占 D3D 游戏期间延迟切换（退出后自动补切）、冷启动延迟 4 秒避开桌面未就绪、托盘手切或系统手切后自动让权直至下一时段。
- **可视化定时亮度 & 平滑过渡**：
  - 直观的规则列表，支持点击或滚轮微调时间与 Fluent 滑块设定亮度；支持 `即时` / `5秒` / `15秒` / `30秒` / `60秒` 平滑渐变，过渡中途手动调光自动让权。
- **坐标持久化 & 休眠唤醒补齐**：
  - 仅在首次启用或手动点击「重新定位」时通过 IP 探测经纬度并写入注册表（离线按时区兜底），日常启动、跨午夜和唤醒均**零联网**纯本地 NOAA 重算。
  - 监听系统电源唤醒事件（`WM_POWERBROADCAST`），从睡眠唤醒时自动校准显示器并补齐亮度与深浅色状态。
- **3 页签 Fluent 设置与全局快捷键**：
  - 模块化 3 页签设置窗口（**定时亮度** / **自动深色** / **快捷键与通用**），支持全局快捷键录入、5 档步进、全屏游戏隐藏弹窗与托盘右键一键切换深浅色。

## 下载与使用

1. 前往 **[Releases（发行版）](https://github.com/wangxiangg1/AutoLumi/releases/latest)** 下载 **`AutoLumi.exe`**（绿色免安装，双击即用）。
2. 启动后在右下角系统托盘点击太阳图标：
   - **左键单击**：弹出所有显示器的亮度调节滑块。
   - **右键单击**：一键 **切换到深色/浅色模式**、打开 **设置…**、开启/关闭 **开机自启** 或 **退出**。

> **提示**：如需手动强制指定界面语言，可通过环境变量 `AUTOLUMI_LANG=zh` 或 `AUTOLUMI_LANG=en` 启动。

## 开源协议与致谢

本项目基于 [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control)（**MIT License**）二次开发，重构为纯自绘 3 页签 Win11 Fluent 设置界面，新增可视化定时亮度调节、原生自动深色模式、坐标持久化日出日落计算、休眠唤醒补齐与中英文自适应支持。
