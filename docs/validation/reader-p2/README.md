# TXT / Markdown 排版与章节规则验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

补齐 TXT / Markdown 的阅读排版与章节识别：

- 字间距、左右边距、中文换行优化。
- 粘性章节标题。
- 用户可编辑的章节规则：启用、排序、示例预览、恢复默认。
- 底部状态显示文件大小与文本编码。

## 落地

- `ReaderPreferences` 新增：
  - `letterSpacing`
  - `horizontalInset`
  - `cjkWrapOptimize`
  - `stickyChapterTitle`
- `ReaderSettingsPanel` 增加对应滑块与开关。
- TXT / Markdown 正文应用字间距、左右边距、换行优化。
- 章节标题从 sticky `h2` 改为独立标题栏，避免浮层遮挡正文第一行。
- 新增 `chapterRules.ts`：
  - 内置中文章节、序章/番外、Chapter N、数字序号四条规则；
  - 自定义正则、启用/停用、上移/下移、示例预览、恢复默认；
  - 使用 `splitTextChaptersBy` 重新分章。
- 新增 `ReaderChapterRulesPanel.vue` 编辑面板。
- 底部状态栏显示 `文件大小` 与 `UTF-8`。

## 验证结果

| 检查项                       | 结果                        | 证据                             |
| ---------------------------- | --------------------------- | -------------------------------- |
| 左右边距                     | `40px`                      | `result.json`                    |
| 页宽                         | `680px`                     | `result.json`                    |
| 字间距                       | `1.5px`                     | `result.json`                    |
| 中文换行优化                 | `overflow-wrap: break-word` | `result.json`                    |
| 粘性章节标题                 | 独立标题栏，不遮挡正文      | `text-typography.png`            |
| 阅读设置                     | 新滑块与开关完整            | `reader-settings-typography.png` |
| 章节规则面板                 | 内置规则、示例、编辑、排序  | `chapter-rules.png`              |
| 新增规则                     | `^Chapter\s+(.+)$`          | `chapter-rule-form.png`          |
| 重新分章                     | 目录从 1 章变为 3 章        | `text-split-by-rule.png`         |
| 重新分章后的滚动位置         | `scrollTop = 0`             | `result.json`                    |
| 底部文件信息                 | `1.1 KB` / `UTF-8`          | `result.json`                    |
| 控制台错误                   | 0                           | `result.json`                    |
| 前端测试                     | 31 passed                   | `pnpm test`                      |
| `pnpm build` / `check:theme` | 通过                        | 命令输出                         |

## 截图

- `text-typography.png`：TXT 排版与独立章节标题栏。
- `reader-settings-typography.png`：新增排版设置。
- `chapter-rules.png`：章节规则列表。
- `chapter-rule-form.png`：新增英文章节规则与预览。
- `text-split-by-rule.png`：保存规则后重新分为 3 章。

## 已知边界

- 章节规则暂不支持拖动排序，先用上移/下移。
- 规则命中后直接使用捕获组作为标题；需要“Chapter One”原文时，正则应写成 `^(Chapter\\s+.+)$`。
- More 菜单与阅读快捷键本轮未做。
- 选区浮条仍只覆盖 EPUB；TXT / PDF 选区后续接入。
- 章节标题栏是独立行，不是阅读区内的 CSS sticky 元素。

## 验证后清理

- 临时 CDP 脚本与截图在 `build/reader-p2/`，验证后删除。
- 本机导入的测试书籍与资料库文件在验证后清理。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
