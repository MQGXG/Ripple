# 阅读器内搜索验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

在当前书籍内搜索文字，并支持 TXT / Markdown、PDF、EPUB 三种阅读面跳转与临时高亮。书库全局搜索不在本轮范围。

## 落地

- 入口：顶栏「搜索」、`Ctrl/Cmd+F`、More 菜单「搜索本书」。
- 搜索面板：
  - 250ms 防抖；
  - 少于 2 个字符不搜索；
  - 最多 200 条结果；
  - 显示章节或页码标签、上下文摘要、当前序号；
  - `Enter` 下一个，`Shift+Enter` 上一个，`Esc` 关闭。
- TXT / Markdown：
  - 逐章用 `findTextMatches` 查找，保留原文偏移；
  - 命中写入 `{ chapter, offset, length }`；
  - 正文渲染临时搜索标记并滚动到命中位置。
- PDF：
  - `PdfReaderAdapter.search` 逐页读取文本内容并缓存；
  - 命中写入 `{ page, start, length }`；
  - 在文本层上绘制 `.pdf-search-box` 覆盖层。
- EPUB：
  - 遍历 spine 章节文本节点；
  - 每个命中生成 CFI；
  - 使用 epub.js 标注绘制 `ripple-search` SVG 高亮。
- 关闭搜索、切换书籍会清除临时高亮，不写入数据库。
- 新增纯函数 `findTextMatches` / `makeSnippet` 与单元测试。

## 验证结果

| 检查项                       | 结果                          | 证据                               |
| ---------------------------- | ----------------------------- | ---------------------------------- |
| `Ctrl+F` 打开面板            | TXT / PDF / EPUB 均成功       | `result.json`                      |
| TXT 搜索                     | `text` 命中 3 条，当前 `1/3`  | `reader-search-txt.png`            |
| TXT 临时标记                 | 1 个搜索标记，正文滚动到命中  | `reader-search-txt-highlight.png`  |
| TXT 下一个                   | `1/3 → 2/3`，标记保持 1 个    | `result.json`                      |
| PDF 搜索                     | `Gutenberg` 命中 93 条        | `reader-search-pdf.png`            |
| PDF 搜索高亮                 | 1 个 `.pdf-search-box`        | `reader-search-pdf-highlight.png`  |
| EPUB 搜索                    | `书店` 命中 7 条              | `reader-search-epub.png`           |
| EPUB 搜索高亮                | 1 个 `ripple-search` SVG 矩形 | `reader-search-epub-highlight.png` |
| 关闭搜索                     | 面板消失，临时高亮清除        | `result.json`                      |
| 控制台错误                   | 0                             | `result.json`                      |
| 前端测试                     | 38 passed                     | `pnpm test`                        |
| `pnpm build` / `check:theme` | 通过                          | 命令输出                           |

## 截图

- `reader-search-txt.png`：TXT 搜索结果面板。
- `reader-search-txt-highlight.png`：TXT 命中位置临时标记。
- `reader-search-pdf.png`：PDF 搜索结果面板。
- `reader-search-pdf-highlight.png`：PDF 命中覆盖层。
- `reader-search-epub.png`：EPUB 搜索结果面板。
- `reader-search-epub-highlight.png`：EPUB 命中 SVG 高亮。

为了看清高亮，第二组截图临时隐藏了搜索面板，只影响验证截图，不改产品行为。

## 已知边界

- 只搜索当前书籍；书库标题、作者、笔记与摘录未接入。
- 不支持正则、全词匹配、结果分页或搜索历史。
- EPUB 首次搜索需要加载 spine 章节，长篇书会有等待，暂不支持中断。
- 扫描版 PDF 没有文本层，无法搜索。
- 搜索结果上限 200 条，超出部分不显示。

## 验证后清理

- 验证使用 Readest 公开夹具：`readest-e2e-sample.txt`、`sample-alice.pdf`、`orientation-bilingual.epub`（标题 `The Shop on the Corner`），验证后已删除。
- 未删除用户已有书籍；资料库仍保留《龙族》。
- 验证时临时覆盖的 `ripple.reader.preferences` 已移除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-search/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
