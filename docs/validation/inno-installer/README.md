# Inno Setup 7 品牌化安装程序验证记录

> 日期：2026-12-15
> 范围：Windows V1 安装包（Inno Setup 路线）
> 设计：[inno-setup-branded-installer-design.md](../../plans/2026-12-15-inno-setup-branded-installer-design.md)

## 环境

- Windows 桌面，系统 DPI 96（100% 缩放）
- Inno Setup 7.2.0-preview-1（`C:\Program Files\Inno Setup 7\ISCC.exe`）
- Node.js v26.15.0、pnpm 12.26.0、rustc 1.100.1、tauri-cli 2.13.0

## 构建结果

```powershell
pnpm installer
```

- Tauri：`pnpm tauri build --no-bundle` 成功，生成 `src-tauri/target/release/ripple.exe`（20,499,456 字节，即 19.55 MiB，文件版本 1.0.0）。
- Inno Setup：编译 `src-tauri/installer/Ripple.iss` 成功，生成 `build/installer/Ripple_1.0.0_x64-setup.exe`（10,478,060 字节，即 9.99 MiB，文件版本 1.0.0）。
- 仅重编安装包：`node scripts/build-installer.mjs --skip-build` 成功。

## 界面走查（96 DPI / 100%）

通过 Win32 消息驱动真实安装程序逐页截图检查：

| 页面 | 截图 | 检查结果 |
| --- | --- | --- |
| 欢迎页 | [welcome.jpg](welcome.jpg) | 全屏水墨背景、大 logo、标题“Ripple 观澜”、标语与“安装 Ripple 观澜 1.0.0”文案可读 |
| 许可协议 | [license.jpg](license.jpg) | 协议正文可滚动；单选按钮文字通过脚本设为白色，可读 |
| 选择目标位置 | [select-dir.jpg](select-dir.jpg) | 默认目录为 `%LOCALAPPDATA%\Programs\Ripple`；原生目录输入框与浏览按钮可用 |
| 选择附加任务 | [tasks.jpg](tasks.jpg) | 桌面快捷方式选项可勾选，文案在深色背景上可读 |
| 准备安装 | [ready.jpg](ready.jpg) | 摘要框设为深色底白字，与背景一致 |
| 安装完成 | [finished.jpg](finished.jpg) | 大 logo 与“Ripple 观澜 1.0.0 已安装完成”文案正常显示，“运行 Ripple 观澜”可勾选 |

未取得安装进度页截图：测试机磁盘上安装耗时不足 80 ms，截图时已进入完成页；进度页使用 Inno Setup 原生进度控件，需在较慢环境或干净虚拟机补看。

## 安装与卸载验证

1. 界面走查：使用 `/DIR=D:\mycodeHub\Ripple\build\inno-test-install /NOICONS /CLOSEAPPLICATIONS` 走完界面并点击“安装”，确认安装成功后取消“运行 Ripple 观澜”并关闭安装程序。
2. 最终安装包静默安装：`Ripple_1.0.0_x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=<testDir> /CLOSEAPPLICATIONS`，退出码 0。
   - 安装目录内出现：`ripple.exe`（20,499,456 字节，即 19.55 MiB）、`LICENSE.txt`（35,149 字节）、`THIRD_PARTY_NOTICES.md`（4,123 字节）、`unins000.exe`、`unins000.dat`。
   - 开始菜单 `Ripple 观澜` 文件夹与 `Ripple 观澜.lnk` 快捷方式已创建（未勾选桌面快捷方式任务，因此未创建桌面快捷方式）。
   - 卸载注册表项显示版本 `1.0.0`，安装位置为测试目录。
3. 静默卸载：`unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART`，退出码 0；测试安装目录、开始菜单分组与卸载注册表项均已清理。
4. 测试目录 `build/inno-test-install` 为临时验证目录，结束后已清理。

## 尚未验证

- 干净 Windows 虚拟机或干净用户环境下的安装、覆盖升级、卸载。
- 桌面快捷方式任务勾选后的创建与清理。
- WebView2 缺失时的提示与下载页面流程。
- 100% 以外缩放（125% / 150% / 175% / 200%）下的视觉检查。
- 安装完成页勾选“运行 Ripple 观澜”后的首次启动与数据目录创建。
- 代码签名、SmartScreen 与正式分发前检查。
