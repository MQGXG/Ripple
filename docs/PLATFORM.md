# 平台支持边界

> 状态：现行约束
> 更新时间：2026-12-07
> 上游：[PRD.md](PRD.md)、[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[CURRENT_STATE.md](CURRENT_STATE.md)、[ROADMAP.md](ROADMAP.md)

本文档明确 Ripple 当前支持什么、不支持什么，以及未来跨平台扩展必须遵守的边界。

## 1. 当前支持

- Windows 10 / 11 桌面。
- Tauri 2 桌面壳 + WebView2。
- 本地 SQLite 与应用托管文件。

V1 的产品目标是先把 Windows 桌面单机工作流做稳定，不是多端同时交付。

## 2. 当前明确不支持

- macOS
- Linux
- Web 应用
- iOS / Android
- 多用户服务端 / 云同步

不要在 README、专题文档、提交说明、回答或界面文案中声称“已支持多端”。
需要表达时使用：

> 当前仅支持 Windows 桌面；其他平台尚未支持。

## 3. 桌面专属能力

以下能力按桌面场景设计，不能写进核心业务假设：

| 能力 | 当前位置 | 跨平台影响 |
|---|---|---|
| 多窗口 / 独立阅读窗 | `src-tauri/src/commands/reader_window.rs`、`readerWindows.ts` | 移动端没有对应多窗口模型，需要降级为单窗口页面 |
| 伴读窗 | `reader_window.rs` 的 `reader-float` | 置顶、无边框、跳过任务栏是桌面能力 |
| 全局快捷键 | `src/app/composables/useGlobalHotkeys.ts` | `tauri-plugin-global-shortcut` 是桌面能力 |
| 自绘窗口标题栏 | `src/app/components/WindowTitleBar.vue`、`tauri.conf.json` 的 `decorations: false` | 无边框窗口与自定义窗口控件是桌面能力；移动端使用系统标题栏 |
| 窗口置顶 / 跳过任务栏 | capabilities 与伴读窗构建参数 | 移动端不可用 |
| 本地任意文件路径访问 | 文件导入、封面、背景图 | 浏览器与移动端文件权限模型不同 |
| `http://asset.localhost` 资源协议 | `src/services/ipc/assets.ts` | macOS / Linux 通常使用 `asset://localhost`，必须改用 `convertFileSrc` 或平台适配函数 |
| 固定桌面布局 | `App.vue`、`tauri.conf.json` 最小 960×640 | Web / 移动端需要响应式或独立导航 |

## 4. 当前平台耦合点

- `src/services/ipc/assets.ts` 写死 Windows / Android 形式的 asset URL。
- `src-tauri/src/commands/reader_window.rs` 使用 `WebviewWindowBuilder`、多窗口、`tauri::Wry`、WebView2 参数。
- `src-tauri/capabilities/*.json` 使用 `desktop-schema.json`，包含桌面窗口与全局快捷键权限。
- 主窗口 `decorations: false`，标题栏由前端自绘：拖动、双击最大化、最小化 / 最大化 / 关闭走 Tauri 窗口 API；Windows 11 悬停最大化按钮的贴靠布局不可用，拖拽贴边仍可用。
- `src-tauri/gen/` 只有 `schemas`，没有 `apple/`、`android/` 或平台专用 Tauri 配置。
- 前端 Tauri 能力已集中到 `src/platform/`（window / events / dialog / shortcuts）；当前仍是桌面实现的再导出，跨平台时替换该层即可。

## 5. 跨平台改造原则

- 不提前实现多端；Windows V1 功能优先。
- 保持 Domain / Application 不依赖 Tauri，这是未来复用的核心。
- 前端平台能力统一从 `src/platform/` 进入，IPC 统一走 `src/services/ipc/`；页面和 feature service 不直接依赖 `@tauri-apps/*`。
- 资源 URL 使用 `convertFileSrc` 或平台适配函数，不写死 `http://asset.localhost`。
- 多窗口、伴读窗、全局快捷键做能力检测；不支持时降级，不阻塞核心阅读。
- 跨平台方案先讨论并写 ADR，不直接改代码。
- 新增平台支持前，先补该平台的构建、测试、打包与发布流程。

## 6. 未来顺序建议

1. Windows V1 完成并稳定。
2. macOS / Linux：优先处理资源协议、WebView 引擎回归、打包签名。
3. Web 轻量版：先做只读 / 伴读 / 摘录查看，再考虑完整资料库。
4. iOS / Android 轻量版：先做阅读与同步，不追求桌面功能对等。
5. 服务端同步 / 多用户：只有明确需要账号、同步或协作时再做。

服务端不是“第五个客户端”，而是产品形态变化，涉及账号、权限、同步冲突、对象存储与运维，必须单独立项。

## 7. 禁止表述

以下表述容易误导用户和后续 AI：

- “一套代码支持全平台。”
- “架构已经跨平台，只差打包。”
- “Web / 移动端可以直接复用桌面窗口逻辑。”
- “服务端加一个 API 就能同步。”

准确说法应说明：核心业务可复用，但窗口、文件、存储、交互和发布需要平台适配。
