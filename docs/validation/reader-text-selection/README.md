# TXT / Markdown 选区与高亮验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

把 TXT / Markdown 的选中文字接到现有选区浮条、标注侧栏与高亮渲染，使用字符偏移而不是整章替换，保证刷新、重新分章和跳转后仍能定位。

## 落地

- `splitTextParagraphsWithRanges` 在分段时保留原文 `start` / `end`，继续提供只取文本的 `splitTextParagraphs` 兼容旧调用。
- 文本 locator 增加可选 `length` 字段：`{ type: 'text', chapter, offset, length }`。
- TXT / Markdown 选区：
  - `mouseup` / `keyup` 捕获浏览器选区；
  - 从段落 `data-text-start` 与 Range 文本长度换算字符偏移；
  - 复用 `ReaderSelectionToolbar`，动作仍是复制 / 四色 / 高亮 / 批注 / 取消。
- 高亮渲染：
  - 按偏移切分段落为多个 `span`；
  - 只在命中区间套语义高亮背景，不改变原文；
  - 使用 `v-text` 输出文本，避免字符被 HTML 转义影响偏移。
- 侧栏标注：
  - 文本高亮按章节分组；
  - 点击标注先切到对应章节，再滚动到包含该偏移的段落；
  - 滚动正文或切换章节时关闭选区浮条，避免浮条停留错位。
- PDF 选区和字符偏移未接入。

## 验证结果

| 检查项                       | 结果                                                                 | 证据                          |
| ---------------------------- | -------------------------------------------------------------------- | ----------------------------- |
| 选中文字出现浮条             | 可见，含复制 / 四色 / 高亮 / 批注 / 取消                             | `text-selection-toolbar.png`  |
| 高亮写库                     | `color: yellow`，locator `{type:"text",chapter:0,offset:1,length:8}` | `result.json`                 |
| 高亮渲染                     | 命中区间出现 1 个着色 span，文字 `his is a`                          | `text-highlight-rendered.png` |
| 标注侧栏                     | 按章节 `One` 分组，显示颜色与摘录                                    | `text-highlight-sidebar.png`  |
| 刷新恢复                     | 重新加载后着色 span 仍为 1                                           | `result.json`                 |
| 点击标注                     | 打开批注编辑框                                                       | `text-highlight-jump.png`     |
| 控制台错误                   | 0                                                                    | `result.json`                 |
| 前端测试                     | 34 passed                                                            | `pnpm test`                   |
| `pnpm build` / `check:theme` | 通过                                                                 | 命令输出                      |

## 截图

- `text-selection-toolbar.png`：TXT 选区浮条。
- `text-highlight-rendered.png`：高亮渲染。
- `text-highlight-sidebar.png`：标注按章节分组。
- `text-highlight-jump.png`：点击标注打开批注编辑。

## 已知边界

- 字符偏移基于浏览器文本节点长度；包含复杂组合字符时可能与数据库侧统计存在细微差异。
- 选区浮条只在 TXT / Markdown 正文区域触发；代码块、输入框内不处理。
- 文本高亮暂不支持跨段落拖选后的合并展示，按段落切分渲染。
- PDF 选区、摘录与知微页面仍未接入。

## 验证后清理

- 验证使用 Readest 公开夹具 `readest-e2e-sample.txt` 导入后删除，未保留测试书籍。
- 未删除用户已有书籍；验证后资料库仅保留原有《龙族》。
- 验证期间临时覆盖的 `ripple.reader.preferences` 与 `ripple.reader.chapterRules` 已清除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-text-selection/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
