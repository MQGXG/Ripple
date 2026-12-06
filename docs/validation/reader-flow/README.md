# 连续阅读（P3）验证

## 范围

- EPUB 新增「滚动阅读」：使用 epub.js `continuous` manager + `scrolled` flow，整本跨章连续滚动。
- 阅读页「更多 → 滚动阅读 / 翻页阅读」切换；切换后重新创建 rendition，并回到相近位置。
- TXT / Markdown 新增「滚动到章末续章」：在章末继续向下滚动时自动进入下一章。
- 适配层新增 `setFlow`、`atEnd`、`currentSectionIndex`、`nextSection`、`prevSection`，供后续自动滚动、段落模式、RSVP 使用。

## 实现要点

- `ReaderPreferences` 新增：
  - `readerFlow: 'paginated' | 'scrolled'`，默认 `paginated`。
  - `autoNextChapter: boolean`，默认开启。
- `EpubReaderAdapter`：
  - `open(url, container, { flow })` 根据 flow 选择 `manager`；
  - `setFlow(flow)` 销毁当前 rendition，重新 `renderTo`，重新绑定 `rendered` / `relocated` 事件；
  - 切换回翻页时，用连续滚动容器的 `scrollTop / (scrollHeight - clientHeight)` 换算 CFI，避免跳回第一章；
  - 重新应用阅读样式、内容上色与高亮。
- TXT 滚轮越界：
  - 在章末继续向下滚动，累计 `deltaY` ≥ 120 后进入下一章；
  - 章首向上滚动对称回到上一章；
  - 400ms 无滚动重置累计；
  - 受「滚动到章末续章」开关控制。
- 阅读行为设置新增「滚动到章末续章」开关。

## 验证环境

- Windows，`pnpm tauri dev`，WebView2。
- TXT：`龙族`，从第 2 章滚动到章末并继续滚动。
- EPUB：临时两章测试书，验证后删除。

## 结果

### TXT

- 滚动前：`第2章 序幕：白帝城`，`scrollHeight 2187 / clientHeight 755`。
- 滚到底部后再滚动一次（`deltaY: 140`）：
  - 标题变为 `第3章 卡塞尔之门（1）`；
  - `scrollTop` 回到 0。
- 截图：`txt-next-chapter.png`。

### EPUB 滚动阅读

- 翻页模式：1 个 iframe，`scrollHeight 800 / clientHeight 800`。
- 滚动阅读：
  - 2 个 iframe（第一章、第二章）；
  - 容器 `scrollHeight 1370 / clientHeight 800`；
  - 两个 iframe 文本分别以「第一章 起点」「第二章 继续」开头。
- 截图：`epub-scrolled.png`。

### 切回翻页

- 翻页模式恢复为 1 个 iframe，`scrollHeight 800 / clientHeight 800`。
- 位置保持在第二章（`第二章 继续`），没有跳回第一章。
- 截图：`epub-paginated.png`、`epub-toggle-position.png`。

## 边界

- 本批只做连续滚动与章末续章；自动滚动、段落模式、RSVP 在后续阶段。
- EPUB 仅支持纵向滚动；横向 / 双栏 / Webtoon 不在此批。
- 阅读流与续章偏好是全局设置，暂未做按书覆盖。
