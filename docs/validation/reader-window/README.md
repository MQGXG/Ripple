# 独立阅读窗 P1 验证

## 范围

- 从阅读页「更多 → 独立阅读窗」把当前书打开为独立窗口。
- 同一本书只允许一个独立窗；重复打开时聚焦已有窗口。
- 全局最多 3 个独立阅读窗。
- 独立窗隐藏应用主侧栏，保留阅读器工具栏。
- 「收回主窗」把阅读位置带回主窗口，并关闭独立窗。
- 记住独立窗的位置与尺寸，下次打开恢复。

## 实现要点

- 窗口由 Rust 命令 `reader_window_open` 创建：
  - 校验书籍 ID 与书籍存在性；
  - label 固定 `reader-<bookId>`；
  - 已存在则 `show + set_focus`；
  - `webview_windows()` 统计 `reader-*` 数量并限制为 3；
  - 复用主窗口的 `additionalBrowserArgs`，避免同一 WebView2 数据目录参数不一致导致创建失败。
- 独立窗路由：`index.html#/read/<bookId>?detached=1&locator=<encoded>`。
- capability 新增 `reader-window.json`，只给 `reader-*` 窗口必要的窗口与对话框权限。
- 前端 `readerWindows.ts`：
  - `readerWindowLabel` 校验书籍 ID；
  - `openReaderWindow` 调后端命令；
  - `dockReaderWindow` 向 `main` 发送 `reader-window-docked` 后关闭自身；
  - `restoreReaderWindowBounds` / `trackReaderWindowBounds` 用 `outerPosition + innerSize` 保存与恢复。
- `App.vue` 在独立窗中隐藏应用主侧栏，并只在主窗口监听 `reader-window-docked`。
- 主窗口收到 `reader-window-docked` 后 `unminimize + show + setFocus`，再按 locator 跳回同一本书。

## 验证

- 独立窗 URL：
  `http://localhost:1420/index.html#/read/d4dc0a3f-27b0-48e4-b439-79390f9e6382?detached=1&locator={"type":"text","chapter":1,"offset":1432}`
- 独立窗内容：
  - 顶部显示「收回主窗」；
  - 应用主侧栏不存在；
  - 正文正常渲染。
- 单例：第二次打开同一本书，独立窗数量仍为 1。
- 收回：
  - 独立窗数量变为 0；
  - 主窗口 hash 为 `#/read/<bookId>?locator={"type":"text","chapter":1,"offset":1512}`。
- 位置记忆：
  - 移动到 `(140, 90)`、内框 `880×660`；
  - 本地保存为 `{ x: 140, y: 90, width: 880, height: 660 }`；
  - 重新打开后内框恢复为 `880×660`，外框 `896×699`，位置 `(140, 90)`。

## 截图

- `detached-window.png`
- `main-after-dock.png`

## 边界

- P1 使用系统默认窗口边框；无框、置顶、跳过任务栏属于 P2「伴读窗」。
- 通过系统关闭按钮关闭独立窗时，主窗口不会自动跳转；使用「收回主窗」完成收回。
- 独立窗滚动进度按 800ms 节流保存；收回时会把当前 locator 一并带回主窗。
