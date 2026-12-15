# 伴读窗增强（P2.1）验证

## 范围

- 全局快捷键 `Ctrl+Alt+R` 打开 / 关闭伴读窗；关闭时先保存阅读进度再销毁窗口，不保留隐藏的 WebView2。
- 没有伴读窗时：当前在主窗口阅读某本书则打开该书；否则打开最近阅读书籍。
- 伴读窗「更多」新增：
  - `窗口置顶 / 取消置顶`
  - `显示任务栏图标 / 隐藏任务栏图标`
  - `开启 / 关闭离开弱化`
- 置顶与任务栏状态保存在 `localStorage`，重开伴读窗恢复。
- 鼠标离开伴读窗时用画布色遮罩弱化，移入立即恢复。

## 实现要点

- 引入 `tauri-plugin-global-shortcut`：
  - Rust 注册插件；
  - 主窗口 capability 开放 `allow-register`、`allow-unregister`、`allow-is-registered`。
- `App.vue` 在主窗口挂载时注册 `CommandOrControl+Alt+R`，卸载时注销。
- 快捷键行为：
  - 已有伴读窗：向伴读窗发送 `reader-companion-close-request`，伴读窗等待进度落盘后自行 `close()` 销毁；超时未响应则主窗口调用 `close()` 兜底，不再 `hide()` 保留隐藏窗口；
  - 无伴读窗：取当前阅读书籍或 `reader_get_recent` 最近一本，调用 `openCompanionWindow`。
- 伴读窗设置键：
  - `ripple.reader.companion.alwaysOnTop`
  - `ripple.reader.companion.skipTaskbar`
  - `ripple.reader.companion.dimOnLeave`
- 置顶 / 任务栏切换调用 `getCurrentWindow().setAlwaysOnTop()` 与 `setSkipTaskbar()`。
- 离开弱化用 `data-companion-dim` 遮罩：`bg-canvas/75`、`pointer-events-none`、`opacity` 过渡；不改变窗口原生透明度。
- 主窗口 capability 保留 `core:window:allow-show` 供收回主窗时显示主窗口；移除不再使用的 `core:window:allow-hide`、`core:window:allow-is-visible`。伴读窗自身使用 `core:window:allow-close` 完成销毁。

## 验证

### 菜单

伴读窗「更多」包含：
`取消置顶`、`显示任务栏图标`、`关闭离开弱化`、`收回主窗`。
截图：`companion-menu.png`。

### 置顶与持久化

- 点击「取消置顶」：`is_always_on_top` 为 `false`。
- 重载伴读窗：仍为 `false`，说明设置已恢复。
- 点击「窗口置顶」：恢复为 `true`。

### 任务栏

- 点击「显示任务栏图标」后，菜单项变为「隐藏任务栏图标」。
- 再点击可恢复隐藏。

### 离开弱化

- 关闭：`[data-companion-dim]` 不存在。
- 开启：遮罩存在，默认 `opacity-0`。
- 派发 `pointerleave`：遮罩变为 `opacity-100`，正文被弱化。
- 派发 `pointerenter`：恢复 `opacity-0`。
- 截图：`companion-dim.png`。

### 全局快捷键

- 2026-12-15 起改为关闭即销毁（历史验证记录中“第二次隐藏、第三次显示”的方式已废弃）：
  - 第一次 `Ctrl+Alt+R`：创建并显示伴读窗。
  - 第二次：伴读窗保存进度后关闭并销毁，`WebviewWindow.getByLabel('reader-float')` 返回 `null`，进程列表中不再保留伴读窗的 WebView2。
  - 第三次：重新创建伴读窗，并恢复上次书籍与阅读位置。
  - 关闭即销毁后的真机冒烟与内存对比待补。
- 验证后通过「收回」关闭伴读窗。

## 边界

- 快捷键固定为 `Ctrl+Alt+R`，暂未提供自定义 UI。
- 离开弱化是 CSS 画布色遮罩，不是原生窗口透明度。
- 任务栏图标是否实际出现未做截图验证，只验证了菜单状态切换与 API 调用。
- 全局快捷键在主窗口进程内注册；主窗口退出后热键随之释放。
