# 后端模块与服务设计

> 状态：V1.0 基线
> 读者：后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[IPC_API.md](IPC_API.md)、[STORAGE.md](STORAGE.md)

## 1. 核心服务

| 服务 | 职责 |
|---|---|
| `BookService` | 书籍导入、元数据、列表、删除 |
| `BookCoverService` | 封面图片校验、复制、替换与清除 |
| `BookGroupService` | 书库分组创建、重命名、删除与书籍移动 |
| `BookImportService` | 文件校验、解析、复制、导入事务编排 |
| `ReaderService` | 阅读进度、定位、最近阅读 |
| `BookmarkService` | 书签 CRUD |
| `AnnotationService` | 高亮、批注管理 |
| `ExcerptService` | 摘录创建、编辑与来源定位 |
| `DocumentFolderService` | 文档文件夹创建、重命名、删除；删除时把文档移动到未分组 |
| `DocumentService` | 文档 CRUD、内容保存、`revision` 乐观锁、章节排序、轻量目录、软删除 / 恢复 / 彻底删除 |
| `WriterImportService` | TXT / MD / EPUB / DOCX 整书解析、章节拆分、新建作品或追加到现有作品的事务落库 |
| `SearchService` | FTS5 trigram 全库搜索、1–2 字 LIKE 回退、结果回表过滤软删除 |
| `DocumentSnapshotService` | 章节级 TXT + JSON 快照、节流、按章保留与清理 |
| `DocumentVersionService` | 初始版本、手动 / 自动快照、版本恢复、保留策略 |
| `DocumentAssetService` | 文档图片校验、托管、引用计数与 `pending_cleanup` |
| `DocumentMarkdownService` | Markdown / 纯文本文件读写边界；转换由前端 EditorAdapter 完成 |
| `ReadingStatsService` | 阅读会话、阅读目标与统计聚合 |
| `WritingStatsService` | 码字会话、写作时长 / 字数与作品聚合 |
| `NoteService` | 笔记管理 |
| `KnowledgeService` | 知识卡片与关系 |
| `TagService` | 标签与实体关联 |
| `CitationService` | 引用来源与引用关系 |
| `SearchService` | 统一搜索 |
| `FileStorageService` | 文件复制、校验、移动和清理 |
| `BackupService` | 备份、校验、恢复 |
| `SettingsService` | 应用设置 |

## 2. 服务设计规则

- 一个方法只完成一个明确动作。
- 不把文件复制、数据库写入、元数据解析、封面生成写在一个超长函数里。
- 复杂业务由 application service 编排多个小服务。
- 外部输入先校验，再进入领域逻辑。
- 数据库事务尽量短，避免在事务中执行长时间文件 IO。
- 文件系统与数据库操作之间采用临时状态、补偿动作或待处理任务机制。

## 3. 书籍导入流程

```text
用户选择文件
    │
    ▼
检查扩展名、文件大小与可读性
    │
    ▼
计算文件哈希
    │
    ▼
解析元数据与目录
    │
    ▼
复制到资料库临时目录
    │
    ▼
校验复制文件
    │
    ▼
写入 books / book_files / book_chapters
    │
    ▼
移动临时文件到正式位置
    │
    ▼
生成封面与缓存
    │
    ▼
返回导入结果
```

失败处理：

- 复制失败：清理临时文件。
- 数据库写入失败：回滚事务并清理临时文件。
- 正式移动失败：保留可恢复状态并记录错误。
- 封面生成失败：不导致书籍导入整体失败，后台重试。

### 3.1 已落地实现（M2.1）

- `application/import.rs` 的 `BookImportService`：校验扩展名/大小/可读性 → SHA-256 → 全局去重 → 解析 → 两阶段复制 → 单事务写库。
- `infrastructure/parsers/epub.rs`：只读容器、OPF、NAV/NCX，不解析正文、不执行脚本；限制条目数、解压总大小与单个 XML 大小。
- `infrastructure/filesystem/storage.rs`：`stage_import` 复制到 `.tmp` 并校验，`commit_import` 原子重命名，`discard_import` 清理。
- `infrastructure/database/repositories/book_import_repository.rs`：`books`、`book_files`、`book_chapters` 同一事务写入。
- 实际顺序为「临时文件 → 提交文件 → 数据库事务」，数据库失败时删除正式文件或写入 `pending_cleanup`。这样数据库不会出现指向缺失文件的记录；崩溃最多留下可清理的孤儿文件。
- 去重：全局哈希命中且对应书籍未软删除时返回 `BOOK_ALREADY_IMPORTED`；已软删除的书籍允许重新导入。
- 当前支持 EPUB、PDF、TXT、Markdown 与 Word（`.docx`）；EPUB / PDF 上限 200 MB，TXT / Markdown 上限 50 MB，DOCX 上限 50 MB。
- PDF 导入只校验 `%PDF-` 文件头并托管原文件，页面渲染与页数由前端 pdf.js 负责。
- 文本导入：解码为 UTF-8（UTF-8 / BOM / UTF-16 / GB18030 回退），从 `书名：`、`作者：`、`简介：` 提取元数据，按 `第N章` / `Chapter N` 切分目录，按归一化文本哈希去重。
- DOCX 导入：复用 `infrastructure/parsers/docx/` 的 `parse_docx` 解析，章节正文经 `docx::render` 映射为导出中间模型，再由 `infrastructure/export/epub` 生成 EPUB 并按 EPUB 链路托管（`source_format = docx`、`file_format = epub`）；保留标题、加粗、列表、表格与图片，不保留原始 Word 文件，`.doc` 不支持。
- 封面暂不生成，`cover_path` 为空；封面失败不影响导入的规则已预留。

### 3.2 阅读服务（M2.2）

- `application/reader.rs` 的 `ReaderService`：查询、保存阅读进度，以及最近阅读列表。
- `reading_progress` 按 `book_id` 唯一，`ReadingProgressRepository` 用 upsert，重复保存只有一行。
- 校验：书籍必须存在；`locator_json` 为合法 JSON 且 ≤ 8 KB；百分比裁剪到 0–1。
- 前端 `EpubReaderAdapter` 负责 epub.js 细节；阅读页只依赖 `ReaderAdapter`。
- 进度保存为 800 ms 防抖，离开阅读页补一次最终保存；恢复时按 CFI 定位。
- 最近阅读来自 `reading_progress.last_read_at` 与 `books` 联查，只返回未软删除书籍。

### 3.3 书签服务（M2.5）

- `application/bookmarks.rs` 的 `BookmarkService`：创建、列表与软删除。
- `bookmarks` 按 `book_id` 查询，按创建时间倒序；保存与阅读进度一致的 `locator_json`。
- 校验：书籍必须存在；定位为合法 JSON 且 ≤ 8 KB；标签 ≤ 200 字符。
- 删除只影响指定书籍下的书签，避免跨书误删。

### 3.4 高亮与批注服务（M3.1）

- `application/annotations.rs` 的 `AnnotationService`：高亮与批注的创建、列表、改色、编辑与软删除。
- `list` 一次返回「高亮 + 其批注」，前端无需二次聚合。
- 高亮保存 CFI range、选中文本与颜色；批注通过 `highlight_id` 关联。
- 删除高亮在单事务内同时软删除其批注。
- 校验：书籍/高亮存在；定位合法 JSON；选中文本与批注 ≤ 10,000 字符；颜色白名单。
- 当前仅 EPUB 选区可创建高亮；PDF / 文本需先补文本层或字符偏移定位。

### 3.5 书籍删除与任务中心

- `application/book_deletion.rs` 的 `BookDeletionService`：删除只写 `deleted_at` 并保留托管文件；恢复清空 `deleted_at`；彻底删除时才移除文件、封面与阅读背景，失败写入 `pending_cleanup`。
- 回收站列表按删除时间倒序；恢复前检查托管文件是否存在，缺失时返回 `BOOK_FILE_MISSING`；导入命中回收站书籍返回 `BOOK_IN_TRASH`。
- 前端 `/books/:id` 提供元数据编辑、文件与章节查看、阅读与删除入口。
- 前端 `/tasks` 读取 `tasks_list`，并监听 `task://progress` / `completed` / `failed` 实时更新。
- 任务仅在当前进程内存在，重启后清空。

## 4. 文档自动保存流程

### 4.1 保存链路

1. 编辑器内容变化后，前端更新本地临时状态并标记 dirty。
2. `useWriterAutoSave` 做 1000ms 防抖；连续输入时最长 5000ms 强制保存一次。
3. 保存请求串行执行，携带 `documentId`、`baseRevision` 与 `contentJson`。
4. 后端校验 JSON 大小与结构，从 TipTap JSON 派生 `content_text` 与 `word_count`。
5. 在单一事务内更新 `content_json`、`content_text`、`word_count`、`revision`、`updated_at`。
6. `UPDATE ... WHERE id = ? AND revision = ? AND deleted_at IS NULL`：
   - 成功：`revision + 1`，返回最新文档。
   - 0 行且文档存在：返回 `DOCUMENT_REVISION_CONFLICT`，`details.currentRevision` 为当前值。
   - 0 行且文档不存在 / 已删除：返回 `DOCUMENT_NOT_FOUND`。
7. 保存成功后更新前端 `baseRevision`；保存失败保留 dirty 内容并允许重试。
8. 文档关闭或应用退出前执行一次受控 flush。

### 4.2 版本写入边界

- 创建文档：文档 + 初始版本同一事务。
- 自动快照：正文保存提交后独立事务，best-effort；失败只记录警告，不丢正文。
- 手动快照：校验 `baseRevision` 后插入版本，同一事务。
- 恢复版本：更新文档 + 插入新版本同一事务；失败全部回滚。
- 自动版本保留 20 个；非自动版本合计保留 50 个。
- 自动版本用 `change_summary = NULL` 标记；手动 / 初始 / 恢复版本必须写非空 summary。

### 4.3 资源写入边界

- 图片先写入 `library/attachments/<sha256>.<ext>`，再插入 `document_assets`；插入失败时清理新文件或写 `pending_cleanup`。
- 软删除文档不删除资源，保证恢复后图片可用。
- 彻底删除文档时，先收集资源路径，再在同一事务内删除版本 / 资源行 / 文档行；提交后按 `relative_path` 引用计数删除物理文件。
- 文件删除失败写入 `pending_cleanup`，不能只删数据库记录。

必须处理快速连续输入导致的请求乱序：前端串行队列 + 后端 `revision` 乐观锁，两者同时使用。

### 4.4 已落地的写作实现

- `infrastructure/database/repositories/document_*_repository.rs`、`writer_work_repository.rs`、`writer_work_group_repository.rs`、`writer_font_repository.rs`：文件夹、文档、版本、资源、`pending_cleanup`、作品、作品分组与字体。
- `application/document_folders.rs`、`documents.rs`、`document_versions.rs`、`document_assets.rs`、`documents_markdown.rs`、`writer_works.rs`、`writer_import.rs`、`writer_work_groups.rs`、`writer_fonts.rs`：校验、事务、版本、资源、Markdown 文件边界、作品聚合、整书导入与字体导入。
- `dto/document.rs`、`dto/writer_work.rs`、`dto/writer_font.rs` + `commands/document_folders.rs` / `commands/documents.rs` / `commands/writer_works.rs` / `commands/writer_work_groups.rs` / `commands/writer_fonts.rs`：IPC 契约与命令注册。
- 已覆盖 repository、application 与 DTO contract 测试；S0-1 / S0-2 正式样本与手动冒烟仍待补。写作台页面级组件测试与 E2E 仍为空。

## 5. 事务边界

- 一个用例一个事务，不跨用例复用事务。
- 事务内不做网络请求与长耗时 IO。
- 跨资源用例（导入、删除、恢复）采用「先写临时状态 → 事务提交 → 后置清理/移动」模式。
- 后置步骤失败写入待处理表，由后台任务重试。

## 6. 错误处理

- 服务层返回领域错误，不直接向前端抛原始 IO/DB 错误。
- 错误在 command 层统一映射为 `{ code, message, details }`。
- 可恢复错误附带重试建议；不可恢复错误附带原因码。
