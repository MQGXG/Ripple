# PDF 文本层、选区与高亮验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

让 PDF 页面可以像 EPUB / TXT 一样选中文字、复制、高亮和批注，并保证缩放、刷新和侧栏跳转后高亮位置仍然正确。

## 落地

- 文本层：
  - 每页在 canvas 上方渲染 PDF.js `TextLayer`；
  - 文本透明但与页面文字对齐，支持原生选中与复制；
  - 页面 shell 设置 `--total-scale-factor`，文本层宽度与缩放后的页面一致。
- 选区：
  - `textOffsetAtPoint` 把 Range 边界换算为页内字符偏移；
  - locator 扩展为 `{ type: 'pdf', page, start, length }`；
  - 旧版只有 `page` 的 locator 继续可读。
- 高亮：
  - 不包裹文本节点，避免破坏 PDF.js 文本层；
  - 用 Range 计算每行矩形，在 canvas 与文本层之间绘制覆盖层；
  - 使用当前阅读配色的高亮色，并随缩放重新计算；
  - 页切换、刷新、缩放都会重新绘制。
- 侧栏：
  - PDF 标注按「第 N 页」分组；
  - 点击标注跳到对应页，并滚动到标注位置。
- 边界：
  - 扫描版 PDF 没有文本层时继续显示 canvas，不报错；
  - 文本层渲染失败不阻断翻页。

## 验证结果

| 检查项                       | 结果                                   | 证据                     |
| ---------------------------- | -------------------------------------- | ------------------------ |
| 文本层                       | 51 个 span，页内文本 541 字            | `result.json`            |
| 文本对齐                     | 文本层与 canvas 同宽 `1024px`          | `pdf-text-selection.png` |
| 选中文字                     | `utenberg`，浮条可见                   | `pdf-text-selection.png` |
| 写入 locator                 | `{page:1,start:9,length:8}`            | `result.json`            |
| 高亮覆盖层                   | 1 个矩形，`89 × 19px`                  | `pdf-text-highlight.png` |
| 侧栏分组                     | 「第 1 页」，摘录 `utenberg`           | `pdf-text-sidebar.png`   |
| 点击标注                     | 滚动位置 `672 → 153`，打开批注编辑     | `pdf-text-jump.png`      |
| 缩放                         | 125% 下文本层、canvas、页面 shell 同宽 | `pdf-text-zoom.png`      |
| 刷新恢复                     | 高亮矩形与文本层重新出现               | `result.json`            |
| 控制台错误                   | 0                                      | `result.json`            |
| 前端测试                     | 36 passed                              | `pnpm test`              |
| `pnpm build` / `check:theme` | 通过                                   | 命令输出                 |

## 截图

- `pdf-text-selection.png`：PDF 文本层选区与浮条。
- `pdf-text-highlight.png`：选区高亮覆盖层。
- `pdf-text-sidebar.png`：标注按页分组。
- `pdf-text-jump.png`：点击标注跳转并滚动。
- `pdf-text-zoom.png`：125% 缩放下文本层与高亮。

## 已知边界

- 扫描版 PDF 没有文本层，无法选中或标注。
- 偏移基于 PDF.js 文本项拼接后的字符序号，跨页选择不做合并。
- 高亮矩形按文本行拆分，跨行会有多个矩形。
- 文本层只渲染当前页，未实现连续滚动与双页。
- 旋转页面尚未处理，文本层坐标只在 0° 下验证。

## 验证后清理

- 验证使用 Readest 公开夹具 `sample-alice.pdf`，验证后已删除。
- 未删除用户已有书籍；资料库仍保留《龙族》。
- 验证时临时覆盖的 `ripple.reader.preferences` 已移除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-pdf-text/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
