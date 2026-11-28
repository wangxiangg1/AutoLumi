# AutoLumi（微光定时）

超轻量级 Windows 系统托盘显示器自动亮度调节工具（纯 Rust + 原生 Win32 API，无 Electron 臃肿框架）。

基于开源项目 [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control)（MIT 协议）二次开发，新增 **定时亮度调节** 与 **全中文界面**。

## 核心特性

- **极致轻量**：单文件约 300-400 KB，空闲时自动启用 EcoQoS 并压缩工作集，内存占用不到 1 MB、CPU 0%。
- **全显示器支持**：
  - 外接显示器：通过原生 DDC/CI 协议直接调节硬件背光。
  - 笔记本内屏：通过 WMI 调节硬件背光。
  - 不支持硬件调光的屏幕：自动降级为防误触透明遮罩软调光。
- **定时亮度调节（新增）**：
  - 托盘右键 → `定时亮度调节…` 开启并配置规则。
  - 支持多条 24 小时制规则（每行一条，格式 `HH:MM = 0-100`，例如 `08:00 = 80`、`22:00 = 30`）。
  - 支持跨午夜自动匹配，且仅在进入新时段时触发，不会覆盖你平时手动调节的亮度。
- **全局快捷键**：托盘右键 → `快捷键设置…` 自定义增减亮度热键与步进幅度，支持全屏游戏时自动隐藏弹窗。
- **系统集成**：自动跟随 Windows 深色/浅色主题与强调色，支持开机自启。

## 使用方法

1. 从本仓库的 **Actions** 最新构建记录中下载 `AutoLumi` 压缩包并解压得到 `AutoLumi.exe`。
2. 双击运行即可在右下角系统托盘看到太阳图标：
   - **左键单击**：弹出所有显示器的亮度滑块。
   - **右键单击**：打开菜单（快捷键设置、定时亮度调节、开机自启、退出）。

## 编译构建

本仓库已配置 GitHub Actions（`.github/workflows/ci.yml`），推送到 `main` 分支或手动触发工作流即可自动编译 Windows 发布版 `AutoLumi.exe`。

本地编译（需安装 Rust 工具链）：

```powershell
cargo build --release --locked
```

## 开源协议与致谢

本项目基于 [PriyanshuGeTRekT/Universal-Monitor-Brightness-control](https://github.com/PriyanshuGeTRekT/Universal-Monitor-Brightness-control) 修改，遵循原项目的 **MIT License**（详见 [LICENSE](LICENSE)）。
