# 字体扩展与阅读行为开关验证

## 范围

第二批阅读体验增强：

- 字体类别扩展：系统黑体、宋体、等宽。
- 字重：常规 400、中等 500、半粗 600。
- 覆盖书籍字体开关：关闭后 EPUB 保留出版方字体。
- 阅读行为开关：
  - 隐藏滚动条。
  - 自动隐藏光标（静止 1.5 秒后隐藏，移动恢复）。
  - 反转鼠标滚轮。
  - 复制时附带引用来源。

## 实现要点

- 字体栈只使用系统字体：黑体、宋体、等宽，不打包商业字体。
- EPUB：`buildEpubReaderCss()` 按需输出 `font-family`、`font-weight`、滚动条规则；关闭覆盖书籍字体时不写 `font-family`。
- TXT / Markdown：字重跟随 `font-weight`；隐藏滚动条用 `.reader-hide-scrollbar` 工具类。
- 自动隐藏光标：鼠标静止 1.5 秒后给阅读页根节点加 `cursor-none`；EPUB iframe 通过 `setCursorHidden` 同步隐藏正文光标。iframe 内的指针移动会通过既有 `ripple-reader-pointermove` 事件重置计时。
- 反转滚轮：拦截 `wheel`，仅在开启且未按 Ctrl 时反向滚动。
- 复制：开启「复制时附带引用来源」后，「复制」与「引用」使用同一套格式化逻辑。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- 测试书籍：`龙族`（TXT），第 2 章。
- 测试值：等宽字体、字重 600、四个行为开关全部开启。

## 结果

- 正文字体族解析为 `"Cascadia Code", "JetBrains Mono", Consolas, "Noto Sans Mono CJK SC", monospace`。
- 字重计算值为 `600`。
- 滚动容器 `scrollbar-width` 为 `none`，并带有 `reader-hide-scrollbar` 类。
- 反转滚轮：`scrollTop` 从 `240` 变为 `140`（`deltaY: 100` 被反向）。
- 光标：指针活动时无 `cursor-none`，静止 1.8 秒后根节点出现 `cursor-none`。
- 截图：
  - `font-settings.png`：字体 / 字重 / 覆盖书籍字体。
  - `behavior-settings.png`：四个行为开关。
  - `reader-mono.png`：等宽字体与字重 600 的正文。

## 说明

- 「覆盖书籍字体」主要影响 EPUB；TXT / Markdown 没有出版方字体，始终使用所选字体。
- 自动隐藏光标只作用于阅读页；顶栏、底栏等界面元素仍按正常交互显示光标。
