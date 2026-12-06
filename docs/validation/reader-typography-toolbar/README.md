# 阅读排版增强与选区工具栏自定义验证

## 范围

第一批阅读体验增强：

- 首行缩进：0–4 字，0 即关闭。
- 词间距：0–8 px。
- 上下边距：0–160 px，在顶栏 / 底栏与正文之间增加留白。
- 选区工具栏自定义：复制、搜索、引用、高亮、摘录、批注、笔记、上色，每个操作可单独显示 / 隐藏。

## 实现要点

- 偏好写入 `localStorage` 的 `ripple.reader.preferences`，并做范围收敛与步进取整。
- EPUB：`buildEpubReaderCss()` 注入 `word-spacing` 与 `text-indent`；上下边距并入 iframe 的 `padding-top` / `padding-bottom`。
- TXT / Markdown：容器继承 `word-spacing`，段落应用 `text-indent`；滚动容器上下留白叠加 `verticalInset`。
- PDF：外围滚动容器叠加 `verticalInset`，页面 canvas 保持原样。
- 选区工具栏按偏好数组渲染，隐藏的按钮不进入 DOM；分隔线按可见分组动态出现。
- 动作数组会过滤未知值、去重，并按固定顺序排列。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- 测试书籍：`龙族`（TXT），第 2 章。
- 测试值：首行缩进 2 字、词间距 2 px、上下边距 40 px。

## 结果

- 段落 `text-indent` 计算值为 `34px`（2em × 17px），正确。
- 正文容器 `word-spacing` 为 `2px`。
- 文本滚动容器 `padding-top` / `padding-bottom` 为 `56px`（16 + 40）。
- 选区工具栏只显示启用项：`复制 / 搜索 / 引用 / 高亮 / 摘录 / 取消`；`批注 / 笔记 / 上色` 不渲染。
- 截图：
  - `typography.png`：2 字首行缩进与上下留白。
  - `settings-typography.png`：首行缩进 / 词间距 / 上下边距滑块。
  - `settings-toolbar.png`：选区工具栏动作开关。
  - `toolbar.png`：隐藏部分动作后的选区浮条。

## 说明

- 首行缩进只作用于正文段落、引用与描述列表，不改标题。
- 词间距对中文影响较小，主要用于中英混排与英文内容。
