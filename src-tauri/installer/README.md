# Ripple 观澜 Windows 安装程序

本目录存放 Inno Setup 7 的安装脚本与品牌资源，作为 Tauri 自带 MSI / NSIS 之外的 Windows 打包路线。

## 文件

- `Ripple.iss`：Inno Setup 7 安装脚本。使用 `WizardStyle=modern stellar excludelightcontrols hidebevels`、`WizardBackImageFile` 全屏水墨背景、`WizardImageFile` / `WizardSmallImageFile` 展示 logo。
- `assets/wizard-back.png`：1491×1080 全窗背景，由用户提供的 `assets/installer-background-source.webp`（1100×512）居中裁切为 497:360 后叠加墨色渐变遮罩合成，确保白色文字对比度。
- `assets/wizard-small.png`：232×232 透明 PNG，由 `docs/images/app-icon.png` 缩放生成，用于内页右上角 logo。
- `assets/wizard-side.png`：480×920 透明 PNG，由同一 logo 生成，用于欢迎页与完成页左侧主视觉。
- `assets/installer-background-source.webp`：安装背景原图（用户提供素材，随安装包分发需确认授权）。

## 构建

需要 Windows 与 Inno Setup 7.2+（验证环境为 Inno Setup 7.2.0-preview-1，`ISCC.exe` 位于 `C:\Program Files\Inno Setup 7\`，也可用环境变量 `INNO_SETUP_ISCC` 指定）。

```powershell
pnpm installer
# 或复用已有 src-tauri/target/release/ripple.exe，仅重新编译安装包：
node scripts/build-installer.mjs --skip-build
```

产物输出到 `build/installer/Ripple_<version>_x64-setup.exe`（`build/` 与 `dist/` 均在 `.gitignore` 中；Vite 构建会清空 `dist/`，因此安装包放在 `build/installer/`）。

## 行为约定

- 当前用户安装，默认目录 `%LOCALAPPDATA%\Programs\Ripple`，无需管理员权限。
- 安装 `ripple.exe`、`LICENSE.txt`、`THIRD_PARTY_NOTICES.md`；创建开始菜单快捷方式、可选桌面快捷方式与卸载入口。
- 安装前检测 WebView2，缺失时提示并打开微软官方下载页。
- 卸载不删除用户资料库数据。
