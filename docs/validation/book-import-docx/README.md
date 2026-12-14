# 书库导入 Word（.docx）验证记录

## 目标

让书库支持导入 Word（`.docx`），并且阅读时保留标题层级、加粗、斜体、删除线、链接、列表、表格与图片。方案是**转换为 EPUB**，复用现有 EPUB 阅读器，从而直接获得标注、高亮、目录、进度与搜索。

## 方案

- 复用 `infrastructure/parsers/docx/` 的 OOXML 解析器，不新增依赖。
- `parse_docx` 内部拆出 `read_docx`（读包、解析正文、标题、章节切片），写作区 Markdown 输出与书库块级输出共用。
- `chapters.rs` 改为产出 `ChapterSlice { title, volume_title, body: Range<usize> }`，两种输出消费同一份分章结果，避免漂移。
- 新增 `infrastructure/parsers/docx/render.rs`：把 `DocxParagraph` 映射为 `domain::document_render::Block`，保留标题、段落、行内格式、链接、列表（含嵌套）、表格与图片。
- `infrastructure/export/epub` 新增 `render_for_reader`（书库阅读样式 + 内存图片）；写作区继续走 `render`，样式与行为不变。
- 书库阅读样式：标题 1.5em、段落 `margin: 0.25em`、表格浅边框，接近普通 EPUB 的阅读观感。
- 只有一列的多行表格视为 Word 版式容器，拍平为顺序段落，避免分页阅读时整块被推到下一列。
- `application/import.rs::import_docx`：解析 → 构造 `EpubDocument` → 生成 EPUB → 托管 `books/<bookId>/<原名>.epub`。
- 元数据：`books.source_format = "docx"`，`book_files.file_format = "epub"`，`mime_type = application/epub+zip`。
- 去重使用**源 DOCX 文件哈希**：生成的 EPUB 含 `dcterms:modified` 时间戳，字节不稳定，不能作为去重键。
- 图片留在内存中直接写入 EPUB，不落 `attachments/`，避免书籍删除后留下无主附件。
- 前端：拖拽白名单与文件选择过滤器加入 `docx`；阅读器按 `file_format = epub` 自动走 EPUB 适配器，无需新增 reader mode。

## 与写作区的关系

| 共享点 | 处理方式 |
|---|---|
| `parse_docx` | 拆出 `read_docx`，写作区输出（Markdown）逐字节不变，现有测试全绿 |
| `extract_docx_images` | 只读调用 |
| `RenderDocument` / `Block` | 只作为目标类型，未改字段 |
| `epub::render` | 新增 `render_for_reader` 与内部 `render_with_style`；写作区仍走 `render`，样式与调用点未改 |

## 自动化验证（实际运行）

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | 退出码 0 |
| `cargo clippy --all-targets -- -D warnings` | 退出码 0 |
| `cargo test` | 370 passed；0 failed；1 ignored |
| `pnpm typecheck` | 退出码 0 |
| `pnpm lint` | 退出码 0 |
| `pnpm test` | 140 文件 / 778 用例通过 |
| `pnpm build` | 退出码 0（`ReaderPage` 约 1,028 kB、`documentMarkdown` 约 527 kB 为既有告警） |
| `pnpm check:theme` / `check:structure` / `check:layers` | 全部通过 |

新增/调整的后端测试：

- `application::import::tests::imports_docx_as_epub`：自造 DOCX 导入后断言 `source_format = docx`、`file_format = epub`、MIME、托管文件、`parse_epub` 回读章节，以及 XHTML 含 `<strong>`；重复导入返回 `BOOK_ALREADY_IMPORTED`。
- `application::import::tests::imports_docx_images_into_epub`：带图片的 DOCX 导入后，EPUB 内含 `OEBPS/images/image1.png`，章节 XHTML 含 `<img>`。
- `application::import::tests::imports_real_word_sample_as_epub`：真实 Word 夹具走完整链路，EPUB 回读标题与章节，XHTML 含加粗。
- `application::import::tests::rejects_invalid_docx`：非 ZIP 返回 `BOOK_PARSE_FAILED`，不落库。
- `infrastructure::parsers::docx::tests::maps_heading_paragraph_and_inline_formatting`：标题与行内格式映射。
- `infrastructure::parsers::docx::tests::maps_nested_lists`：有序 / 无序嵌套列表。
- `infrastructure::parsers::docx::tests::maps_tables_and_images`：表格与图片占位符映射。
- `infrastructure::parsers::docx::tests::flattens_single_column_tables`：单列多行表格拍平为顺序段落。
- `infrastructure::export::epub::tests::renders_memory_images_without_library_files`：内存图片可直接写入 EPUB。
- `infrastructure::export::epub::tests::reader_style_is_compact`：书库专用阅读样式生效，写作样式不受影响。
- 原有 `builds_valid_epub_package`、`warns_and_skips_missing_image`、`writer_import::*`、`exported_docx_can_be_parsed_back` 全部保持通过，证明写作区导出未受影响。

## 待人工真机验证（`pnpm tauri dev`）

当前运行的 dev 实例未开启调试端口，以下项需手动确认：

1. 拖拽或通过「导入书籍」选择 `build/docx-import-check/真实Word样本.docx`，确认可导入且列表出现《真实 Word 样本》。
2. 打开该书：章节含「前言」「第一章」，加粗文字有加粗效果，列表有项目符号，表格显示为表格，图片可显示。已导入的旧书需要删除后重新导入，才能看到新的阅读样式与表格拍平。
3. 确认标注、高亮、摘录、目录、进度保存与恢复、搜索在该书上可用。
4. 重复导入同一文件，确认提示「已在书库中」。
5. 导入 `.doc` 或损坏文件，确认返回明确错误而非崩溃。
6. 顺带确认写作区的「导入 Word」仍正常（同一解析器，回归检查）。

## 已知限制

- 不保留原始 Word 文件；导出得到的是转换后的 EPUB。
- 字体、字号、颜色、段落对齐、分页、页眉页脚、批注、公式、脚注不保留。
- 图片格式仅支持 PNG / JPEG / GIF / WebP；EMF / WMF 会跳过。
- 生成的 EPUB 使用阅读器主题排版，观感与写作区编辑器不同。
- `.doc` 需另存为 `.docx`。
