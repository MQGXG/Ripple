# 原生标题栏与 WebView 菜单 验证记录

> 2026-12-09 更新：主窗口已改为自绘标题栏（`decorations: false`）。本记录描述的是当时原生标题栏的验证过程；自绘方案尚未做真机冒烟。

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 现象

1. 应用内容为浅色时，Windows 原生标题栏仍然是深色。
2. 鼠标右键会弹出 WebView2 默认菜单：返回、刷新、另存为、打印、更多工具、检查。
3. 开发模式下 F12 可以打开开发者工具。

## 原因

- 顶部黑条是 **Windows 原生标题栏**，由窗口主题 / 系统主题控制，不读取页面 CSS。
- 右键菜单与 F12 是 **WebView2 开发模式默认行为**，不是应用自己绘制的界面。
- 此前应用主题只写了 `html[data-theme]`，没有同步 Tauri 窗口主题。

## 修复

- `useAppearance` 在主题变化时调用 `getCurrentWindow().setTheme('light' | 'dark')`。
- capability 增加 `core:window:allow-set-theme`。
- `main.ts` 阻止默认 `contextmenu`，应用页面不再弹出 WebView2 菜单。
- `EpubReaderAdapter` 在 iframe 的 `rendered` 事件里同样阻止 `contextmenu`。
- F12 保留在开发模式；生产构建默认不启用 devtools（除非显式开启 `devtools` feature）。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| 浅色标题栏 | `RGB 246, 241, 246` | `titlebar-light.png` |
| 深色标题栏 | `RGB 33, 31, 33` | `titlebar-dark.png` |
| 页面主题 | `light` / `dark` 正常切换 | 截图 |
| 右键菜单 | `defaultPrevented = true` | 验证输出 |
| 控制台错误 | 0 | 验证输出 |
| Rust 测试 | 66 passed | `cargo test` |
| 前端测试 | 24 passed | `pnpm test` |
| `pnpm build` / `check:theme` | 通过 | 命令输出 |

## 说明

- 右键菜单被禁用后，仍可用 `Ctrl+C` 复制文本；后续如需右键复制，应实现应用自己的菜单，而不是恢复 WebView2 默认菜单。
- 开发模式下 F12 仍可用，这是调试需要；生产包默认关闭 devtools。
- 标题栏颜色现在跟随应用主题；如果系统切换主题，选择「跟随系统」时应用会重新同步。

## 未验证项

- 生产安装包中 F12 / Ctrl+Shift+I 的实际拦截效果（本轮为 `pnpm tauri dev`）。
- Windows 高对比度模式下的标题栏颜色。
- 自定义标题栏（`decorations: false`）方案。
- 右键自定义菜单。

## 产出

- `src/theme/useAppearance.ts` 窗口主题同步
- `src/main.ts` 默认右键菜单拦截
- `src/features/reader/services/readerAdapter.ts` iframe 右键拦截
- `src-tauri/capabilities/default.json` 增加 `core:window:allow-set-theme`

截图位于本目录。
