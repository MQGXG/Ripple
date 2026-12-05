# PDF 页码、缩放与大纲验证

- 版本：`0.0.0`（开发构建）
- 日期：2026-12-06
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放

## 目标

补齐 PDF 阅读的基础导航：页码跳转、缩放与大纲，并处理从阅读器直接切换到另一本文档时状态不刷新的问题。

## 落地

- 页码跳转：
  - 底栏显示可编辑的页码输入框，`Enter` 或失焦提交；
  - 越界页码夹到 `1..pageCount`，非法输入恢复当前页；
  - 跳转后由适配器重新渲染并上报进度。
- 缩放：
  - 以「适应宽度」为 100%，范围 50%–300%，步进 25%；
  - 底栏 `−` / `+`，More 菜单提供放大、缩小和适应宽度；
  - `pdfZoom` 写入 `ripple.reader.preferences`，下次打开沿用；
  - canvas 随缩放重建，容器负责横向与纵向滚动。
- 大纲：
  - `getOutline()` 读取 PDF 大纲并解析目标页；
  - 兼容目标第一项是页码索引或页面引用两种形式；
  - 复用阅读侧栏目录页签，支持层级缩进与当前章节高亮；
  - 无大纲显示空状态，不伪造目录。
- 跨书切换：
  - 监听路由中的书籍 ID，变化时清理旧文档、订阅、进度计时器和标注状态；
  - 重新打开新文档，避免继续显示上一本书。
- 新增 `findActivePdfTocId`，按当前页找最后一个页码不超过当前页的大纲项。

## 验证结果

| 检查项                       | 结果                                           | 证据                   |
| ---------------------------- | ---------------------------------------------- | ---------------------- |
| 初始页码                     | `1 / 69`，进度 0%                              | `pdf-reader-page.png`  |
| 页码跳转                     | 输入 30 → `30 / 69`，进度 43%                  | `pdf-page-jump.png`    |
| 放大                         | 100% → 125%，canvas 1009px → 1261px            | `pdf-zoom.png`         |
| More 菜单                    | 放大 / 缩小 / 适应宽度                         | `pdf-more-menu.png`    |
| 恢复 100%                    | 菜单「PDF 适应宽度」生效                       | `result.json`          |
| 无大纲 PDF                   | 目录显示「这本书没有目录」                     | `pdf-toc-empty.png`    |
| 有大纲 PDF                   | 目录显示 `ABSTRACT`，1 条                      | `pdf-outline.png`      |
| 大纲跳转                     | 第 2 页点击 `ABSTRACT` → 第 1 页               | `pdf-outline-jump.png` |
| 大纲当前项                   | `ABSTRACT` 高亮                                | `result.json`          |
| 跨书切换                     | 从 `sample-alice` 切到 `sample-paper` 正常重开 | `result.json`          |
| 控制台错误                   | 0                                              | `result.json`          |
| 前端测试                     | 35 passed                                      | `pnpm test`            |
| `pnpm build` / `check:theme` | 通过                                           | 命令输出               |

## 截图

- `pdf-reader-page.png`：初始页码与底栏。
- `pdf-page-jump.png`：跳转到第 30 页。
- `pdf-zoom.png`：125% 缩放。
- `pdf-more-menu.png`：PDF 缩放菜单。
- `pdf-toc-empty.png`：无大纲空状态。
- `pdf-outline.png`：大纲目录。
- `pdf-outline-jump.png`：从第 2 页跳回大纲目标页。

## 已知边界

- PDF 仍没有文本层，无法选中文字、复制或标注。
- 缩放不会记忆每本书的独立比例，使用全局 PDF 缩放偏好。
- 大纲目标只精确到页，不恢复页内坐标。
- 旋转、页面元数据、双页模式和连续滚动尚未实现。

## 验证后清理

- 验证使用 Readest 公开夹具 `sample-alice.pdf` 与 `sample-paper.pdf`，验证后已删除。
- 未删除用户已有书籍；资料库仍保留原有《龙族》。
- 验证时临时覆盖的 `ripple.reader.preferences` 已移除，恢复默认。
- 临时 CDP 脚本与截图在 `build/reader-pdf/`，验证后删除。
- `tauri.conf.json` 的临时远程调试参数在验证后移除。
