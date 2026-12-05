# M2.4 PDF 导入与阅读 验证记录

- 版本：0.0.0（提交前）
- 日期：2026-12-05
- 环境：Windows 11 专业工作站版 10.0.28000 / WebView2 158.0.4370.61 / 100% 缩放
- 样本：`sample-paper.pdf`（88 KB，2 页，readest 测试夹具）

## 目标

补齐 PDF 的导入与阅读：导入后能从书库打开、通过 `asset` 协议加载、canvas 渲染、翻页、保存页码进度并在重新打开后恢复。

## 方法

1. 通过 `books_import` 导入 PDF。
2. 校验书名、格式、MIME 与文件大小。
3. 进入 `/read/<id>`，等待 pdf.js 渲染 canvas。
4. 记录 canvas 尺寸、页码与百分比。
5. 点击「下一页」，读取 `reader_get_progress`。
6. 重新加载页面，确认恢复到保存页码。
7. 全程采集控制台错误。

## 结果

| 检查项 | 结果 | 证据 |
|---|---|---|
| PDF 导入 | 通过 | `pdf-result.json` |
| 书名 / 格式 | `sample-paper` / `pdf` | `pdf-result.json` |
| MIME / 大小 | `application/pdf` / 90,191 字节 | `pdf-result.json` |
| canvas 渲染 | 通过，1024 × 1325 | `pdf-result.json`、`pdf-reader.png` |
| 页码 | 第 1 / 2 页 | `pdf-result.json` |
| 翻页 | 第 2 / 2 页，100% | `pdf-result.json` |
| 进度 | `{ type: 'pdf', page: 2 }` | `pdf-result.json` |
| 刷新恢复 | 通过，恢复第 2 页 | `pdf-result.json` |
| 控制台错误 | 0 | `pdf-result.json` |
| Rust 测试 | 52 passed（含 PDF 导入、PDF 头校验） | `cargo test` |
| 前端测试 | 19 passed（含 PDF 定位解析、页码进度） | `pnpm test` |

## 实现要点

- 导入按扩展名分派；PDF 只校验 `%PDF-` 文件头并托管原文件，页面渲染与页数由前端 pdf.js 负责。
- `PdfReaderAdapter` 使用 pdfjs-dist，按容器宽度缩放页面，并按 `devicePixelRatio` 提高清晰度。
- 页码进度为 `(page - 1) / (pageCount - 1)`，第一页 0%，最后一页 100%。
- 翻页先渲染目标页，渲染完成后才上报位置，避免保存到旧页。
- PDF 不显示目录按钮，页脚显示「第 X / Y 页」。

## 未验证项

- 大文件（≥ 50 MB）、加密 PDF、损坏 PDF 的端到端表现。
- PDF 文本选择、复制、高亮与批注。
- 缩放控制、旋转、双页模式。
- PDF 元数据（标题、作者、封面）提取，目前标题取文件名。
- PDF 大纲 / 书签目录。
- 125% / 150% / 175% 缩放与生产打包模式。

## 遗留问题

- PDF 标题与作者暂取文件名，未读 PDF 元数据。
- 缺少缩放与旋转控制。
- 文本层未启用，后续标注需要文本选择能力。
- 大文件需要缓存页面或虚拟化。

## 产出

- [READER.md](../../READER.md) PDF 阅读说明
- [BACKEND.md](../../BACKEND.md) PDF 导入
- [IPC_API.md](../../IPC_API.md) `books_import` 支持格式
- [DEPENDENCIES.md](../../DEPENDENCIES.md) `pdfjs-dist`

测试页面与 CDP 脚本位于临时 `build/m2-pdf/`，已清理，未入库。
