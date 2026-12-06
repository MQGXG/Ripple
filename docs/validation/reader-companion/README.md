# 伴读窗（P2）验证

## 范围

- 阅读页「更多 → 伴读窗」打开一个置顶小窗，替代原「摸鱼模式」。
- 不照搬 ColorTxt 的透明覆盖层；使用 Tauri 普通窗口的伴读形态。
- 全局只允许一个伴读窗，label 固定 `reader-float`。
- 无系统边框、置顶、跳过任务栏。
- 紧凑顶栏：书名 + `Aa` + `更多` + `收回`。
- 紧凑底栏：上一页 / 章节 / 进度 / 下一页。
- 已有伴读窗时再次打开：切换到目标书与 locator，不新建窗口。
- 「收回」关闭伴读窗，主窗口回到同一本书同一位置。
- 位置与尺寸按 `companion` 键记忆。

## 实现要点

- `reader_window_open` 增加 `companion` 参数：
  - `companion: true` 时使用固定 label `reader-float`；
  - 已存在时发送 `reader-companion-navigate`，由伴读窗切换书籍；
  - 新建时 `decorations(false)`、`always_on_top(true)`、`skip_taskbar(true)`；
  - 默认 480×360，最小 320×240。
- 独立阅读窗数量统计排除 `reader-float`，两者互不影响上限。
- 伴读窗通过窗口 label 判定身份，不依赖 URL 查询参数。
- 顶栏空白处 `pointerdown` 调用 `startDragging()`，按钮区域不触发拖拽。
- 伴读窗强制显示顶栏/底栏，不参与自动隐藏逻辑。
- 窗口位置仍用 `outerPosition + innerSize` 保存，伴读窗使用 `companion` 键。

## 验证

- 伴读窗 URL：
  `#/read/<bookId>?detached=1&companion=1&locator={"type":"text","chapter":1,"offset":1432}`
- 窗口属性：
  - `alwaysOnTop: true`
  - `decorated: false`
  - 内框尺寸 `480×360`（首次）/ `520×400`（恢复上次尺寸）
- 顶栏按钮：`Aa` / `更多` / `收回`。
- 应用主侧栏不存在。
- 第二次打开同一本书：伴读窗数量仍为 1。
- 位置记忆：保存 `companion` 为 `{ x: 60, y: 80, width: 520, height: 400 }`，重新打开恢复。
- 收回后伴读窗数量为 0，主窗口 hash 回到同一本书的 locator。

## 截图

- `companion-window.png`
- `main-after-companion-dock.png`

## 边界

- 未做全局热键、鼠标离开弱化、置顶开关与任务栏开关 UI；这些属于 P2.1。
- 无框窗口的用户边缘缩放未单独验证；窗口尺寸可通过 API 与记忆恢复。
- 不做真透明覆盖层与压过任务栏，仍按普通置顶窗处理。
