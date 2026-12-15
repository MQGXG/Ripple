# Inno Setup 品牌化 Windows 安装程序设计

> 状态：已确认
> 日期：2026-12-15
> 上游：[RELEASE.md](../RELEASE.md)、[BRAND.md](../BRAND.md)

## 目标

为 Ripple 观澜提供一套基于 Inno Setup 6 的 Windows 安装程序。安装向导使用全屏水墨沉浸风格：用户提供的水墨背景图、项目 R 形丝带 logo、宣白卡片、墨色文字与澜青主操作，同时保持原生可访问性与安装可靠性。

## 决策

- 采用 Inno Setup 6，不引入第三方皮肤 DLL；通过原生 Pascal Script 与预合成的位图资源实现界面。
- 安装范围为当前用户，默认目录 `%LOCALAPPDATA%\Programs\Ripple`，无需管理员权限。
- 仅支持 Windows 10 / 11 64 位桌面；不改变 Tauri 现有 MSI / NSIS 配置，Inno 作为并行的 Windows 打包路线。
- 图标与 logo 复用现有资源：`docs/images/app-icon.png`、`src-tauri/icons/icon.ico`；不修改应用图标目录。
- 背景图来自用户提供文件（WebP，1100×512），由用户确认可随安装包分发；转换后的资源放在 `src-tauri/installer/assets/`。

## 界面结构

- 安装向导固定约 860×560。
- 背景铺满整个窗口：水墨图按窗口比例覆盖裁切，结合浅色遮罩保证对比度。
- 左侧展示 logo、“Ripple 观澜”与主标语“观其澜，起于微。”。
- 右侧 / 中部使用宣白卡片承载当前页内容与操作控件。
- 页面覆盖欢迎、选择安装目录、确认安装、安装进度、完成。
- 色彩使用品牌 token：宣白 `#F7F4EC`、墨 `#1F2328`、澜青 `#4A6572`、雾灰 `#E6E2D8`、石 `#D2CEC5`。
- 主操作尽量使用澜青强调；不稳定的自定义位图按钮不替代原生按钮，保证键盘操作和高 DPI 缩放。

## 安装行为

- 生成 `build/installer/Ripple_<version>_x64-setup.exe`，当前版本为 `Ripple_1.0.0_x64-setup.exe`（Vite 构建会清空 `dist/`，安装包不放在 `dist/`）。
- 安装 `ripple.exe`、`LICENSE`、`THIRD_PARTY_NOTICES.md`。
- 创建开始菜单快捷方式、可选桌面快捷方式、卸载入口。
- 检测 WebView2，缺失时提示并引导安装。
- 检测应用运行状态，提示关闭后继续。
- 卸载保留用户资料库数据。

## 构建方式

- `src-tauri/installer/Ripple.iss`：Inno Setup 脚本。
- `scripts/build-installer.mjs`：读取版本，运行 `pnpm tauri build --no-bundle`，调用 `ISCC.exe` 编译安装包；支持跳过应用构建参数。
- `package.json` 增加 `installer` 脚本。
- 更新 `docs/RELEASE.md`。

## 验证

- 实际编译 `.iss`，确认无错误。
- 检查安装包大小、内嵌文件、版本信息。
- 截图检查欢迎页、目录页、进度页、完成页布局（DPI 100% 与 125%/150% 至少抽查）。
- 安装、覆盖升级、卸载、桌面/开始菜单快捷方式、WebView2 缺失流程需要人工真机验证。
