# 段落模式（P5）验证

## 范围

- 阅读页「更多 → 段落模式」进入逐段阅读。
- 浮动段落卡显示当前段落全文，底部控制条：上一段 / 下一段 / 退出。
- 当前段落自动滚动到可视区域中心。
- TXT / Markdown 段末自动进入下一章；章首上一段回到上一章。
- EPUB 读取当前 section 的段落与 CFI，通过 `display(cfi)` 定位；段末跨 section。
- `Esc` 退出段落模式。
- PDF 暂不支持。

## 实现要点

- `ReaderParagraph` 新增 `id`、`text`、`cfi`、`start`。
- `EpubReaderAdapter` 新增：
  - `sectionCount()`；
  - `listParagraphs(sectionIndex)`：加载 spine section，遍历 `p / blockquote / li / dd`，用 `section.cfiFromRange(range)` 生成段落 CFI；
  - `displayCfi(cfi)`：通过 epub.js `rendition.display(cfi)` 定位。
- TXT 复用 `textParagraphs` 的 `start` 偏移：
  - 当前段索引按视口 35% 位置估算；
  - `scrollIntoView({ block: 'center', behavior: 'smooth' })` 聚焦段落。
- EPUB 按 section 加载段落，跨节时 `loadEpubParagraphs(section ± 1)`。
- 段落卡是独立浮层，不修改正文 DOM，不影响选区、标注、内容上色。
- 段落模式与自动滚动互斥：进入段落模式停止自动滚动，启动自动滚动退出段落模式。
- 切换书籍或阅读流时自动退出段落模式。

## 验证

### TXT

- 进入时定位到当前视口段落：`28 / 35`。
- 下一段：`29 / 35`，段落文本变化。
- 上一段：回到 `28 / 35`。
- 连续下一段跨章：
  - `第2章 序幕：白帝城` → `第3章 卡塞尔之门（1）`；
  - 新章节段落计数 `1 / 86`。
- `Esc` 退出，段落卡消失。
- 截图：`paragraph-txt.png`、`paragraph-txt-crossed.png`。

### EPUB

- 进入时显示 `第一章 第 1 段：…`。
- 连续下一段跨节后显示 `第二章 第 1 段：…`，计数 `1 / 10`。
- 截图：`paragraph-epub.png`。

## 边界

- PDF 暂不支持段落模式。
- 段落卡显示纯文本，不复制行内富文本样式；正文页面仍保留原始格式、标注与上色。
- 暂未提供段落字号 / 字体独立设置。
- EPUB 跨节时按需加载目标 section，未做预加载。
