# Tauri Commands / IPC API

> 状态：V1.0 基线
> 读者：前端、后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)、[BACKEND.md](BACKEND.md)
> 下游：[FRONTEND.md](FRONTEND.md)

## 1. 命令分组

### 系统

- `system_get_app_info`
- `system_get_storage_info`
- `system_open_storage_location`
- `storage_migrate_library`
- `storage_migrate_system`
- `backup_create`
- `backup_inspect`
- `backup_prepare_restore`
- `app_restart`
- `system_get_capabilities`（规划，未实现）

系统存储约定：

- `system_get_storage_info`：无入参 → `{ dataRoot, systemRoot, databasePath, databaseSizeBytes, libraryRoot, booksDir, booksSizeBytes, attachmentsDir, attachmentsSizeBytes, coversDir, coversSizeBytes, backgroundsDir, backgroundsSizeBytes, fontsDir, fontsSizeBytes, soundsDir, soundsSizeBytes, exportsDir, exportsSizeBytes, cacheDir, cacheSizeBytes, backupsDir, backupsSizeBytes, logsDir, logsSizeBytes, importSessionsDir, importSessionsSizeBytes, bookCount, libraryDiskFreeBytes, systemDiskFreeBytes }`；目录大小递归统计普通文件，磁盘剩余可能为 `null`。
- `system_open_storage_location`：`{ location }` → `void`；`location` 只接受白名单：`data-root`、`system-root`、`database`、`library`、`books`、`attachments`、`covers`、`backgrounds`、`fonts`、`sounds`、`exports`、`cache`、`backups`、`logs`、`import-sessions`。`database` 在文件管理器中定位文件，其余打开目录；不接受前端传入任意路径。
- `storage_migrate_library`：`{ targetPath, removeSource }` → `{ targetPath, files, bytes, requiresRestart, sourceRemovalScheduled }`；目标必须是空目录、可写，且不能位于当前资料库内部或与数据库 / 缓存 / 备份 / 日志目录重叠。只迁移资料库文件，成功后写入 `library-root.json` 并要求重启。`removeSource` 为 `true` 时写入 `library-cleanup.json`，在下次启动切换到新资料库后后台删除旧目录；删除失败下次启动重试。
- `storage_migrate_system`：`{ targetPath, removeSource }` → `{ targetPath, databaseBytes, backupFiles, backupBytes, requiresRestart, sourceRemovalScheduled }`；目标必须是空目录、可写，且不能与当前系统数据根、资料库目录或应用数据目录互相包含。数据库使用 `VACUUM INTO` 快照，备份目录整体复制；缓存、日志、导入临时文件在新位置重建。成功后写入 `system-root.json` 并要求重启；`removeSource` 为 `true` 时写入 `system-cleanup.json`，重启后删除旧系统数据子目录，旧资料库不删除。
- 错误码：`SYSTEM_STORAGE_LOCATION_INVALID`、`SYSTEM_STORAGE_PATH_MISSING`、`SYSTEM_OPEN_UNSUPPORTED`、`STORAGE_MIGRATION_INVALID`、`STORAGE_LIBRARY_ROOT_INVALID`、`STORAGE_SYSTEM_ROOT_INVALID`、`STORAGE_SYSTEM_MIGRATION_INVALID`。

备份与恢复约定：

- `backup_create`：`{ input: { path } }` → `{ path, bytes, files, createdAt }`；`path` 必须是绝对 `.zip`，不能位于 `library/`、`database/` 或 `cache/`。
- `backup_create_auto`：`{ input: { directory, retention } }` → `{ path, bytes, files, createdAt }`；生成 `ripple-auto-*.zip` 并按保留份数轮转，只清理自动备份。
- `backup_inspect`：`{ input: { path } }` → `{ appVersion, schemaVersion, createdAt, files, bytes, formatVersion }`；只读取清单，不修改当前数据。
- `backup_prepare_restore`：`{ input: { path } }` → `{ requiresRestart, files, bytes, createdAt }`；校验并解压到 `cache/restore-*`，写入 `pending-restore.json`。
- `app_restart`：无入参 → `void`；由前端在恢复准备完成后调用。
- 备份格式、恢复流程和限制见 [BACKUP.md](BACKUP.md)。

### 应用设置

- `settings_get_all`
- `settings_set`
- `appearance_background_set_image`
- `appearance_background_clear_image`

设置命令约定：

- `settings_get_all`：无入参 → `{ values: Record<string, string> }`，只返回 `ui.` 前缀的键；值统一为 JSON 文本。
- `settings_set`：`{ key: string, valueJson: string }` → `void`；键必须在白名单内，值必须为合法 JSON 且不超过 64 KB。
- 允许的键：`ui.appearance`、`ui.reader.preferences`、`ui.reader.chapterRules`、`ui.reader.companion.alwaysOnTop`、`ui.reader.companion.skipTaskbar`、`ui.reader.companion.dimOnLeave`、`ui.writer.typography`、`ui.writer.sidebarFolds`、`ui.writer.view`、`ui.writer.feedback`、`ui.writer.dailyGoal`、`ui.writer.sensitiveWords`、`ui.backup`、`ui.history`。
- 前端在 `main.ts` 启动时调用一次 `settings_get_all`，之后写入按 250ms 合并；读取失败时不允许回写，避免默认值覆盖用户数据。
- 错误码：`SETTINGS_INVALID_INPUT`。

整体背景图约定：

- `appearance_background_set_image`：`{ path }` → `{ relativePath }`；只接受 PNG / JPG / WebP（≤ 10 MB），校验文件头后复制到 `library/backgrounds/`，成功后替换旧图。
- `appearance_background_clear_image`：无入参 → `{ relativePath: null }`；删除当前图片文件和 `ui.appearance.background` 设置。
- `settings_get_all` 会返回 `ui.appearance.background` 与 `ui.writer.background`，但这两个键不在 `settings_set` 白名单内，由各自的专用命令维护。
- 错误码：`APPEARANCE_BACKGROUND_INVALID`。

### 搜索

- `search_all`

约定：

- `search_all`：`{ input: { query, limit?, workId? } }` → `SearchResult[]`。
- `query` 修剪后不能为空，≤ 100 字符；`limit` 默认 20、最大 50。
- 3 个字符及以上走 FTS5 trigram；1–2 个字符回退 LIKE。
- 结果按 `kind` 分组：`book`、`chapter`、`document`、`excerpt`、`note`、`memo`、`character`；`bookId` / `workId` / `documentId` 用于前端跳转，备忘录通过 `?memo=<id>` 打开对应弹窗，角色通过 `?character=<id>` 打开对应弹窗。
- 传 `workId` 时只搜索该作品的写作章节（`kind = document`），不返回书籍、书库章节、摘录、笔记、备忘录或角色；用于写作页「全文搜索」。
- 本书搜索按章节 `sort_order` 排序，`matchCount` 为正文命中次数估算；全局搜索的 `matchCount` 为 `null`。
- 软删除数据不会返回；错误码：`SEARCH_INVALID_INPUT`。

### 书籍

- `books_import`
- `books_list`
- `books_get`
- `books_update`
- `books_delete`
- `books_list_deleted`
- `books_restore`
- `books_purge`
- `books_purge_all`
- `books_get_chapters`
- `books_get_files`
- `books_export_file`
- `books_set_cover`
- `books_clear_cover`
- `book_groups_list`
- `book_groups_create`
- `book_groups_rename`
- `book_groups_delete`
- `books_assign_group`

`books_import` 约定：

- 入参：`{ path: string }`，由文件对话框返回的绝对路径。
- 返回：`{ taskId: string, book: BookDetail }`。
- 事件：`task://progress`、`task://completed`、`task://failed`，`kind = "book_import"`。
- 错误码：`BOOK_IMPORT_FAILED`、`BOOK_UNSUPPORTED_FORMAT`、`BOOK_PARSE_FAILED`、`BOOK_ALREADY_IMPORTED`、`BOOK_IN_TRASH`。
- 支持格式：EPUB、PDF、TXT、Markdown、Word（`.docx`）；EPUB / PDF 上限 200 MB，TXT / Markdown / DOCX 上限 50 MB。DOCX 解析后转为 EPUB 托管，`file_format` 记为 `epub`、`source_format` 记为 `docx`，去重使用源 DOCX 文件哈希。
- `books_delete`：移入回收站（软删除），保留托管文件，可随时恢复。
- `books_list_deleted`：返回 `TrashBook[]`，含 `deletedAt`、`fileSize` 与封面。
- `books_restore`：`{ id }`，清空 `deleted_at`；托管文件缺失时返回 `BOOK_FILE_MISSING`。
- `books_purge`：`{ id }`，彻底删除书籍记录、托管文件、封面与阅读背景。
- `books_purge_all`：清空回收站，返回成功删除数量。
- `books_update` / `books_get` / `books_get_chapters` / `books_get_files` 已接入书籍详情页。
- `books_list` 返回 `BookSummary[]`，额外包含 `coverPath`、`groupId`、`createdAt`、`progressPercent`、`lastReadAt`、`fileSize`，用于书库卡片、排序和分组。
- `books_set_cover`：`{ id, path }`，校验图片并复制到 `library/covers/`，更新 `books.cover_path`，返回 `BookDetail`。
- `books_clear_cover`：`{ id }`，移除封面文件并清空 `books.cover_path`。
- `books_export_file`：`{ input: { id, path } }` → `{ path, bytes }`；只导出书籍托管的原文件，不做格式转换。源路径由数据库读取，目标扩展名必须与源格式一致，目标目录必须存在且不能位于资料库目录内；复制到同目录临时文件后原子替换。错误码：`BOOK_EXPORT_FAILED`、`BOOK_FILE_NOT_FOUND`、`BOOK_NOT_FOUND`。
- 封面支持 PNG / JPG / WebP，单文件不超过 10 MB。
- `book_groups_list` 返回 `{ groups: BookGroup[], ungroupedCount: number }`；`BookGroup` 含 `id / name / sortOrder / bookCount`。
- `book_groups_create`、`book_groups_rename`、`book_groups_delete` 管理自定义分组；删除分组后书籍回到未分组。
- `books_assign_group`：`{ bookId, groupId: string | null }`，`null` 表示移回未分组。

### 阅读

- `reader_get_progress`
- `reader_save_progress`
- `reader_get_recent`
- `reader_window_open`
- `reader_background_get`
- `reader_background_save`
- `reader_background_set_image`
- `reader_background_clear_image`
- `reader_background_reset`
- `reader_notes_list`
- `reader_notes_create`
- `reader_notes_update`
- `reader_notes_delete`
- `reading_session_record`
- `reading_stats_get`
- `reading_goals_set`
- `writing_session_record`
- `writing_stats_get`
- `reader_update_last_read`（计划，未实现）

`reader_get_progress` / `reader_save_progress` 约定：

- 查询入参：`{ bookId: string }`，无进度返回 `null`。
- 保存入参：`{ input: { bookId, locatorJson, progressPercent } }`。
- `locatorJson` 必须是合法 JSON，长度 ≤ 8 KB；`progressPercent` 裁剪到 0–1。
- 返回：`{ bookId, locatorJson, progressPercent, lastReadAt, updatedAt }`。
- 错误码：`READER_BOOK_NOT_FOUND`、`READER_INVALID_PROGRESS`、`READER_INVALID_INPUT`。
- 阅读器通过 `books_get_files` 取得 `relativePath`，再拼 `asset` URL。

独立阅读窗约定：

- `reader_window_open`：`{ bookId, locatorJson?, companion? }` → `{ label, created }`。
- 独立阅读窗：label 固定为 `reader-<bookId>`；已存在时聚焦并返回 `created: false`；全局最多 3 个，数量统计排除伴读窗。
- 伴读窗：`companion: true` 时 label 固定 `reader-float`，无边框、置顶、跳过任务栏；已存在时发送 `reader-companion-navigate` 并聚焦，不新建。
- `bookId` 只允许字母、数字与 `-`，且必须存在；`locatorJson` ≤ 8 KB。
- 错误码：`READER_WINDOW_INVALID_INPUT`、`READER_WINDOW_BOOK_NOT_FOUND`、`READER_WINDOW_LIMIT`、`READER_WINDOW_CREATE_FAILED`。

阅读器背景图约定：

- `reader_background_get`：`{ bookId? }` → `{ global, book }`；`book` 为 `null` 表示本书跟随全局。
- `reader_background_save`：`{ bookId?, settings }` → 同上；`settings` 含 `enabled`、`light`、`dark`。
- `reader_background_set_image`：`{ input: { bookId?, side, path } }` → 同上；`side` 为 `light` / `dark`，只接受 PNG / JPG / WebP，≤ 10 MB，校验文件魔数后复制到 `library/backgrounds/`。
- `reader_background_clear_image`：`{ input: { bookId?, side } }` → 同上；只清除指定侧图片。
- `reader_background_reset`：`{ bookId? }` → 同上；带 `bookId` 时删除本书覆盖、恢复跟随全局；不带时恢复全局默认。
- 每个 slot 含 `relativePath`、`opacity` 0.05–1、`blur` 0–24、`fill`（`cover` / `contain` / `tile`）。
- 错误码：`READER_BACKGROUND_INVALID`、`READER_BACKGROUND_BOOK_NOT_FOUND`。

`reader_get_recent` 约定：

- 入参：`{ limit?: number }`，默认 20，最大 100。
- 返回：`{ bookId, title, format, progressPercent, lastReadAt }[]`，按最后阅读时间倒序，只含未删除书籍。

阅读笔记约定：

- `reader_notes_list`：`{ bookId }` → `ReaderNote[]`，按创建时间正序。
- `reader_notes_create`：`{ input: { bookId, locatorJson, quote, content } }` → `ReaderNote`。
- `reader_notes_update`：`{ input: { id, content } }` → `ReaderNote`。
- `reader_notes_delete`：`{ id }` → `void`，软删除。
- `quote` ≤ 2,000 字符，`content` 1–10,000 字符，`locatorJson` 必须是合法 JSON 且 ≤ 8 KB。
- 错误码：`READER_NOTE_BOOK_NOT_FOUND`、`READER_NOTE_NOT_FOUND`、`READER_NOTE_INVALID_INPUT`。

阅读统计约定：

- `reading_session_record`：`{ input: { bookId, startedAt, endedAt, durationSeconds, charactersRead?, pagesRead? } }` → `void`。
  - 时间使用 RFC3339；`durationSeconds` 为 1–86,400，且不能超过起止时间跨度 60 秒以上。
  - 书籍不存在或已删除返回 `BOOK_NOT_FOUND`；参数错误返回 `READING_STATS_INVALID_INPUT`。
- `reading_stats_get`：无入参 → `ReadingStats`。
  - 字段：`totalSeconds`、`todaySeconds`、`weekSeconds`、`monthSeconds`、`activeDays`、`streakDays`、`longestStreakDays`、`averagePerActiveDaySeconds`、`bestDay`、`totalCharacters`、`totalPages`、`readingSpeed`、`todayCharacters`、`todayReadingSpeed`、`totalSessions`、`goals`、`hourly`、`formatStats`、`counts`、`daily`、`bookStats`、`recentBooks`。
  - `daily` 为最近 365 天（含今日）的 `{ date, seconds }`；`hourly` 为近 30 天 24 小时分布；`formatStats` 按 `txt` / `epub` / `pdf` 聚合；`bookStats` 最多 50 本。
  - 阅读速度单位为「字/分钟」，只统计 `charactersRead > 0` 的会话。
- `reading_goals_set`：`{ input: { goals: { period, targetSeconds }[] } }` → `ReadingGoal[]`；`period` 为 `day` / `week` / `month`，0 表示不设置。
  - 统计数据只读，按本地日期聚合。

码字统计约定：

- `writing_session_record`：`{ input: { documentId, startedAt, endedAt, durationSeconds, charactersWritten } }` → `void`。
  - 时间使用 RFC3339；`durationSeconds` 为 1–86,400，且不能超过起止时间跨度 60 秒以上；`charactersWritten` 必须为 1–10,000,000。
  - 文档不存在返回 `DOCUMENT_NOT_FOUND`；参数错误返回 `WRITING_STATS_INVALID_INPUT`。
  - `documentId` 与 `workId` 由后端按文档当前归属记录，历史会话在文档软删除后仍保留。
- `writing_stats_get`：无入参 → `WritingStats`。
  - 字段：`totalSeconds`、`todaySeconds`、`weekSeconds`、`monthSeconds`、`totalCharacters`、`todayCharacters`、`weekCharacters`、`monthCharacters`、`activeDays`、`streakDays`、`longestStreakDays`、`averagePerActiveDayCharacters`、`bestDay`、`writingSpeed`、`todayWritingSpeed`、`totalSessions`、`currentWords`、`hourly`、`daily`、`workStats`。
  - `daily` 为最近 365 天的 `{ date, characters, seconds }`；`hourly` 为近 30 天的 `{ hour, characters, seconds }`；`workStats` 最多 50 个作品。
  - 码字速度单位为「字/小时」，按有实际输入的会话统计；`currentWords` 为当前未删除章节字数。
  - 统计数据只读，按本地日期聚合。

### 书签与标注

- `bookmarks_create`
- `bookmarks_list`
- `bookmarks_delete`
- `bookmarks_update`（未实现）
- `highlights_create`
- `highlights_list`
- `highlights_update`
- `highlights_delete`
- `annotations_create`
- `annotations_update`
- `annotations_delete`

高亮与批注命令约定：

- `highlights_create`：`{ input: { bookId, locatorJson, selectedText, color } }` → `Highlight`。
- `highlights_list`：`{ bookId }` → `Highlight[]`，每条包含 `annotations`。
- `highlights_update`：`{ input: { bookId, highlightId, color } }` → `Highlight`。
- `highlights_delete`：`{ bookId, highlightId }` → `void`，同时软删除其批注。
- `annotations_create`：`{ input: { bookId, highlightId, content } }` → `Annotation`。
- `annotations_update`：`{ input: { bookId, annotationId, content } }` → `Annotation`。
- `annotations_delete`：`{ bookId, annotationId }` → `void`。
- 颜色仅允许 `yellow` / `green` / `blue` / `pink`；选中文本与批注均 ≤ 10,000 字符。
- 错误码：`ANNOTATION_BOOK_NOT_FOUND`、`ANNOTATION_HIGHLIGHT_NOT_FOUND`、`ANNOTATION_NOT_FOUND`、`ANNOTATION_INVALID_INPUT`。

书签命令约定：

- `bookmarks_create`：`{ input: { bookId, locatorJson, label? } }` → `Bookmark`。
- `bookmarks_list`：`{ bookId }` → `Bookmark[]`，按创建时间倒序。
- `bookmarks_delete`：`{ bookId, bookmarkId }` → `void`，软删除。
- `label` 最长 200 字符；`locatorJson` 必须是合法 JSON 且 ≤ 8 KB。
- 错误码：`BOOKMARK_BOOK_NOT_FOUND`、`BOOKMARK_NOT_FOUND`、`BOOKMARK_INVALID_INPUT`。

### 摘录

- `excerpts_list`
- `excerpts_create`
- `excerpts_update_note`
- `excerpts_set_tags`
- `excerpts_delete`
- `excerpts_delete_many`
- `excerpts_add_tags_many`
- `excerpts_export`
- `tags_list`

摘录命令约定：

- `excerpts_list`：`{ bookId?, tagId?, query?, limit? }` → `Excerpt[]`；`bookId` 为空时返回全部最近摘录；`query` 同时匹配正文与备注。
- `excerpts_create`：`{ input: { bookId, locatorJson, content, note? } }` → `Excerpt`。
- `excerpts_update_note`：`{ input: { bookId, excerptId, note } }` → `Excerpt`。
- `excerpts_set_tags`：`{ input: { bookId, excerptId, tags: string[] } }` → `Excerpt`，整体替换标签。
- `excerpts_delete`：`{ bookId, excerptId }` → `void`，软删除并清理标签、引用。
- `excerpts_delete_many`：`{ input: { items: { bookId, excerptId }[] } }` → `number`；一次最多 200 条，先校验全部存在。
- `excerpts_add_tags_many`：`{ input: { items: { bookId, excerptId }[], tags: string[] } }` → `number`；追加标签，单条最多 8 个。
- `excerpts_export`：`{ input: { format: 'markdown' \| 'json', bookId?, tagId?, query?, path } }` → `{ count, path }`；最多 5,000 条，路径必须位于已存在目录。
- 批量与导出错误码：`EXCERPT_NOT_FOUND`、`EXCERPT_INVALID_INPUT`、`EXCERPT_EXPORT_FAILED`。
- `tags_list`：`{ entityType?: 'excerpt' \| 'note' \| 'character' }` → `TagUsage[]`，按该实体类型的使用数倒序，默认 `excerpt`；返回 `id`、`name`、`createdAt`、`count`。
- 返回字段：`id`、`bookId`、`locatorJson`、`content`、`note`、`bookTitle`、`bookFormat`、`createdAt`、`updatedAt`、`tags`、`citedBy`；`citedBy` 项包含 `id`、`title`。
- `content` ≤ 20,000 字符；`note` ≤ 4,000 字符；`locatorJson` 必须是合法 JSON 且 ≤ 8 KB。
- 单条摘录最多 8 个标签；标签名 ≤ 24 字符，忽略大小写去重；无引用标签自动清理。
- `query` ≤ 100 字符；`limit` 默认 100，最大 200。
- 错误码：`EXCERPT_BOOK_NOT_FOUND`、`EXCERPT_NOT_FOUND`、`EXCERPT_INVALID_INPUT`、`TAG_INVALID_ENTITY_TYPE`。

### 笔记

- `notes_list`
- `notes_create`
- `notes_update`
- `notes_delete`

笔记命令约定：

- `notes_list`：`{ tagId?, query?, limit? }` → `Note[]`，按更新时间倒序；`query` 同时匹配标题与正文。
- `notes_create`：`{ input: { title?, content, tags?: string[], citationExcerptIds?: string[] } }` → `Note`。
- `notes_update`：`{ input: { id, title?, content, tags?: string[], citationExcerptIds?: string[] } }` → `Note`，整体替换标签与引用。
- `notes_delete`：`{ id }` → `void`，软删除并清理标签、引用关联。
- 返回字段：`id`、`title`、`content`、`createdAt`、`updatedAt`、`tags`、`citations`；`citations` 项包含 `id`、`bookId`、`locatorJson`、`content`、`bookTitle`、`bookFormat`。
- `title` 可空，≤ 200 字符；`content` 1–100,000 字符；每个笔记最多 8 个标签，标签名 ≤ 24 字符；最多引用 50 条摘录。
- `query` ≤ 100 字符；`limit` 默认 100，最大 200。
- 错误码：`NOTE_NOT_FOUND`、`NOTE_INVALID_INPUT`、`CITATION_EXCERPT_NOT_FOUND`、`CITATION_INVALID_INPUT`。

### 备忘录（W1-D 已实现）

- `memos_list`
- `memos_get`
- `memos_create`
- `memos_update`
- `memos_rename`
- `memos_delete`
- `memos_restore`
- `memos_purge`
- `memos_parse_file`
- `memos_export_docx`
- `memos_export_epub`

备忘录命令约定：

- `memos_list`：`{ input: { status?: 'active' | 'deleted', query?, limit?, offset? } }` → `{ items: MemoSummary[], total }`；按更新时间倒序分页，`query` 同时匹配标题与正文。
- `memos_get`：`{ id }` → `MemoDetail`。
- `memos_create`：`{ input: { title?, contentJson? } }` → `MemoDetail`；标题为空时使用 `无标题备忘录`，内容省略时写入合法空 TipTap 文档。
- `memos_update`：`{ input: { id, baseRevision, contentJson } }` → `MemoDetail`；成功后 `revision + 1`，旧 revision 返回 `MEMO_REVISION_CONFLICT`，`details.currentRevision` 给出当前值。
- `memos_rename`：`{ input: { id, title } }` → `MemoDetail`；只改标题，不递增 `revision`。
- `memos_delete`：`{ id }` → `void`，软删除。
- `memos_restore`：`{ id }` → `MemoDetail`，从回收站恢复。
- `memos_purge`：`{ id }` → `void`，要求已在回收站，彻底删除。
- `memos_parse_file`：`{ input: { path } }` → `{ title, markdown, warnings }`；当前支持 `.docx`，多章合并为一篇，图片占位符移除并返回 warning，正文 ≤ 200 万字符、文件 ≤ 50 MB。
- `memos_export_docx` / `memos_export_epub`：`{ input: { id, path } }` → `{ path, bytes, warnings }`；正文由 Rust 读取，标题作为一级标题 / 章节标题，正文标题顺延一级；DOCX 与 EPUB 共用 `RenderDocument` 中间模型。
- 返回字段：摘要为 `id`、`title`、`preview`、`wordCount`、`revision`、`createdAt`、`updatedAt`、`deletedAt`；详情另含 `contentJson`、`contentText`。
- 标题 1–200 字符；`contentJson` ≤ 10 MB；派生文本 ≤ 2,000,000 字符；`query` ≤ 100 字符；`limit` 默认 100、最大 500，`offset` 默认 0；`total` 为当前过滤条件下的总数。
- 备忘录独立于作品与章节，不进入作品字数、章节目录或全书统计；V1 不分组；已接入 FTS（`search_memos`）。
- 错误码：`MEMO_NOT_FOUND`、`MEMO_INVALID_INPUT`、`MEMO_REVISION_CONFLICT`。

### 角色（W2 已实现）

- `character_groups_list`
- `character_groups_create`
- `character_groups_rename`
- `character_groups_delete`
- `character_groups_reorder`
- `characters_list`
- `characters_get`
- `characters_create`
- `characters_update`
- `characters_delete`
- `characters_restore`
- `characters_purge`
- `characters_reorder`
- `characters_scan_appearances`
- `characters_appearances_overview`
- `characters_appearances`
- `character_relations_list`
- `character_relations_create`
- `character_relations_update`
- `character_relations_delete`

角色命令约定：

- `character_groups_list`：`{ work_id }` → `CharacterGroup[]`，按 `sortOrder` 升序。
- `character_groups_create`：`{ input: { workId, name } }` → `CharacterGroup`；同作品内名称不区分大小写唯一。
- `character_groups_rename`：`{ input: { id, name } }` → `CharacterGroup`。
- `character_groups_delete`：`{ id }` → `void`；解散分组，组内角色移到未分组，不删除角色。
- `character_groups_reorder`：`{ input: { workId, orderedIds } }` → `void`；顺序必须与当前分组集合一致。
- `characters_list`：`{ input: { workId, status?: 'active' | 'deleted' } }` → `CharacterSummary[]`；活动角色按 `sortOrder` 升序，回收站按修改时间倒序。
- `characters_get`：`{ id }` → `CharacterDetail`。
- `characters_create`：`{ input: { workId, groupId?, name, tagline?, aliases?, introJson?, attributes?, profileDocumentId?, color?, tags? } }` → `CharacterDetail`；新建角色追加到目标分组末尾。`aliases` 为 `[{ name, recognize }]`，`attributes` 为 `[{ key, value }]`，`profileDocumentId` 必须属于当前作品。
- `characters_update`：`{ input: { id, baseRevision, groupId?, name, tagline?, aliases?, introJson?, attributes?, profileDocumentId?, color?, tags? } }` → `CharacterDetail`；成功后 `revision + 1`，旧 revision 返回 `CHARACTER_REVISION_CONFLICT`，`details.currentRevision` 给出当前值。
- `characters_delete`：`{ id }` → `void`，软删除。
- `characters_restore`：`{ id }` → `CharacterDetail`，恢复后追加到当前分组末尾。
- `characters_purge`：`{ id }` → `void`，要求已在回收站，彻底删除并清理标签关联。
- `characters_reorder`：`{ input: { workId, groupId?, orderedIds } }` → `void`；只能重排指定分组（`groupId = null` 表示未分组）的完整角色集合。
- `characters_scan_appearances`：`{ workId }` → `CharacterAppearanceOverview[]`；按名称与「参与识别」别名扫描整部作品，先清空该作品旧记录再写入。
- `characters_appearances_overview`：`{ workId }` → `CharacterAppearanceOverview[]`；只读取已有扫描结果。
- `characters_appearances`：`{ id }` → `CharacterAppearance[]`；返回角色在各章节的命中次数与首次偏移。
- `character_relations_list`：`{ workId }` → `CharacterRelation[]`。
- `character_relations_create`：`{ input: { workId, fromCharacterId, toCharacterId, fromLabel?, toLabel?, description? } }` → `CharacterRelation`；`fromLabel` 为 from 对 to 的称谓，`toLabel` 为反向称谓，两者至少填一个；无向去重，同一对角色已存在时返回 `CHARACTER_RELATION_EXISTS`。
- `character_relations_update`：`{ input: { id, fromLabel, toLabel?, description? } }` → `CharacterRelation`。
- `character_relations_delete`：`{ id }` → `void`。
- `CharacterRelation` 返回 `id`、`workId`、`fromCharacterId`、`toCharacterId`、`fromName`、`toName`、`fromLabel`、`toLabel`、`description`、`sortOrder`、`createdAt`、`updatedAt`；存储时按角色 ID 规范排序，交换角色时同步交换称谓。
- 返回字段：摘要为 `id`、`workId`、`groupId`、`name`、`tagline`、`aliases`、`introPreview`、`profileDocumentId`、`color`、`sortOrder`、`revision`、`createdAt`、`updatedAt`、`deletedAt`、`tags`；详情另含 `introJson`、`introText`、`attributes`。
- 名称 1–80 字符；一句话简介 ≤ 200 字符；分组名 1–40 字符；别名最多 20 个、单个 ≤ 40 字符；自定义属性最多 30 个、属性名 ≤ 40 字符、属性值 ≤ 500 字符且属性名不可重复；简介 `introJson` ≤ 10 MB、派生文本 ≤ 200,000 字符；`color` 为空串或 `#RRGGBB`；标签沿用通用限制（最多 8 个、单个 ≤ 24 字符）。
- 分组、设定文档与关系角色都必须属于当前作品；`groupId` / `profileDocumentId` 为 `null` 表示未绑定。
- 出场记录：`occurrenceCount` 为名称与识别别名的非重叠命中次数；`firstOffset` 为首个命中的字符偏移（无命中为 `null`）。
- 错误码：`CHARACTER_NOT_FOUND`、`CHARACTER_INVALID_INPUT`、`CHARACTER_REVISION_CONFLICT`、`CHARACTER_GROUP_NOT_FOUND`、`CHARACTER_GROUP_NAME_CONFLICT`、`CHARACTER_RELATION_NOT_FOUND`、`CHARACTER_RELATION_EXISTS`。

### 伏笔（W1-F 已实现）

- `foreshadows_list`
- `foreshadows_list_deleted`
- `foreshadows_create`
- `foreshadows_update`
- `foreshadows_delete`
- `foreshadows_restore`
- `foreshadows_purge`

伏笔命令约定：

- `foreshadows_list`：`{ input: { workId, status?: 'unplanted' | 'planted' | 'recovered' } }` → `Foreshadow[]`；`status` 省略时返回全部活动伏笔，按 `sortOrder` 升序。
- `foreshadows_list_deleted`：`{ workId }` → `Foreshadow[]`；回收站分区。
- `foreshadows_create`：`{ input: { workId, title, description?, status?, plantedLocator?, recoveredLocator? } }` → `Foreshadow`；新建追加到作品末尾，`status` 默认 `unplanted`。
- `foreshadows_update`：`{ input: { id, baseRevision, title, description?, status, plantedLocator?, recoveredLocator? } }` → `Foreshadow`；成功后 `revision + 1`，旧 revision 返回 `FORESHADOW_REVISION_CONFLICT`。
- `foreshadows_delete`：`{ id }` → `void`，软删除。
- `foreshadows_restore`：`{ id }` → `Foreshadow`，恢复后追加到末尾。
- `foreshadows_purge`：`{ id }` → `void`，要求已在回收站，彻底删除。
- `Foreshadow` 返回 `id`、`workId`、`title`、`description`、`status`、`plantedLocator`、`recoveredLocator`、`sortOrder`、`revision`、`createdAt`、`updatedAt`、`deletedAt`。
- 位置锚点 `plantedLocator` / `recoveredLocator` 为 `{ documentId, documentTitle, from, to, text }` 或 `null`；写入前校验文档存在且属于当前作品，`text` 为选中的原文片段。
- 标题 1–200 字符；说明 ≤ 2000 字符；位置原文 ≤ 500 字符；`from` / `to` 为非负 ProseMirror 文档位置。
- 错误码：`FORESHADOW_NOT_FOUND`、`FORESHADOW_INVALID_INPUT`、`FORESHADOW_REVISION_CONFLICT`。

### 内容上色

- `term_highlights_list`
- `term_highlights_create`
- `term_highlights_update`
- `term_highlights_delete`
- `content_color_settings_get`
- `content_color_settings_set`

内容上色命令约定：

- `term_highlights_list`：`{ bookId? }` → `TermHighlight[]`；有 `bookId` 时返回全局 + 本书分组，无 `bookId` 时只返回全局分组。
- `term_highlights_create`：`{ input: { bookId?, color, terms: string[] } }` → `TermHighlight`。
- `term_highlights_update`：`{ input: { id, bookId?, color, terms: string[] } }` → `TermHighlight`。
- `term_highlights_delete`：`{ id }` → `void`，硬删除分组。
- `content_color_settings_get`：无入参 → `{ enabled, quote, bracket, punctuation, number, english, marker, quoteColor, bracketColor, punctuationColor, numberColor, englishColor, markerColor }`；未保存时返回默认值（总开关关闭，分类开启，分类颜色为默认 6 色）。
- `content_color_settings_set`：`{ settings: { enabled, ...分类开关与分类颜色 } }` → 保存后的设置。
- `term_highlights_export`：`{ input: { path } }` → `{ count, path }`，导出全部术语组 JSON。
- `term_highlights_import`：`{ input: { path } }` → `{ imported }`，按 `bookId + color + terms` 去重导入。
- 返回字段：`id`、`bookId`、`color`、`terms`、`createdAt`、`updatedAt`；`bookId` 为空表示全局。
- `color` 只允许 `cinnabar` / `amber` / `olive` / `jade` / `teal` / `azure` / `indigo` / `plum` / `gold` / `rose`；每组最多 30 个术语，单个术语 ≤ 50 字符。
- 渲染优先级：自定义术语 > 标点 / 数字 / 字母 / 特殊标记 > 引号 / 括号内文字。
- 每组作用域最多 100 个分组；书籍不存在返回 `TERM_HIGHLIGHT_BOOK_NOT_FOUND`。
- 错误码：`TERM_HIGHLIGHT_INVALID_INPUT`、`TERM_HIGHLIGHT_NOT_FOUND`、`TERM_HIGHLIGHT_BOOK_NOT_FOUND`。

### 写作（M4 已实现）

> 命令已注册到 `src-tauri/src/lib.rs`，前端 Writer 页面与 feature service 已接入；版本、图片与回收站命令也已落地。`0010_writer_works.sql` 新增作品层，章节与文件夹按作品隔离。S0-1 / S0-2 正式验证与手动冒烟仍待完成。

#### 作品

| 命令                         | 入参                                                                                   | 返回                       |
| ---------------------------- | -------------------------------------------------------------------------------------- | -------------------------- |
| `writer_works_list`          | `{ input: { includeDeleted?: boolean, includeHidden?: boolean } }`                     | `WriterWork[]`             |
| `writer_works_create`        | `{ input: { title, author?, description? } }`                                          | `WriterWork`               |
| `writer_works_update`        | `{ input: { id, title, author?, description? } }`                                      | `WriterWork`               |
| `writer_works_delete`        | `{ id }`                                                                               | `void`                     |
| `writer_works_restore`       | `{ id }`                                                                               | `WriterWork`               |
| `writer_works_set_cover`     | `{ input: { id, sourcePath } }`                                                        | `WriterWork`               |
| `writer_works_clear_cover`   | `{ id }`                                                                               | `WriterWork`               |
| `writer_works_set_hidden`    | `{ input: { id, hidden } }`                                                            | `WriterWork`               |
| `writer_works_move_to_group` | `{ input: { id, groupId: string \| null } }`                                           | `WriterWork`               |
| `writer_works_purge`         | `{ id }`                                                                               | `void`                     |
| `writer_desk_reorder`        | `{ input: { items: Array<{ kind: 'work' \| 'group', id }> } }`                         | `void`                     |
| `writer_import_begin`        | `{ input: { path, workId? } }`                                                         | `WriterImportSessionSummary` |
| `writer_import_read_batch`   | `{ input: { sessionId, offset?, limit? } }`                                            | `WriterImportPreviewChapter[]` |
| `writer_import_cancel`       | `{ input: { sessionId } }`                                                             | `void`                     |
| `writer_import_stage_batch`  | `{ input: { sessionId, chapters: Array<{ title, contentJson, volumeTitle? }> } }`      | `number`                   |
| `writer_import_finish`       | `{ input: { sessionId, title, author?, description? } }`                               | `WriterImportFinishResult` |

约定：

- 码字台默认只取 `includeDeleted = false` 的作品；回收站取 `true`。
- `includeHidden = true` 时返回隐藏作品；默认只返回未隐藏作品。
- `WriterWork` 包含 `volumeCount`、`chapterCount`、`wordCount` 聚合值；卷数按作品内根文件夹统计，章数与字数按未删除章节统计。
- `group_id` 为空表示未分组；`writer_works_move_to_group` 会校验分组存在。
- 标题 1–40 字符；作者名 ≤ 40 字符；简介 ≤ 600 字符；拒绝控制字符。
- `writer_works_delete` 只软删除作品，章节与卷保留；`restore` 恢复并清除隐藏标记。
- `writer_works_purge` 只允许回收站中的作品，彻底删除章节、版本、资源、卷与作品，并清理封面文件。
- `writer_desk_reorder` 接收作品与分组的混合顺序，索引从 0 开始；只改 `order_index`，不改 `updated_at`。
- `writer_import_begin` 当前支持 `.txt` / `.md` / `.markdown` / `.epub` / `.docx`，单文件 ≤ 50 MB、章节 ≤ 5000；返回 `format`（`plain` / `markdown`）与总章数，章节文本按批读取。EPUB 按 spine 提取正文，图片与复杂样式降级为 warning；DOCX 按 Heading 1 拆章并转为 Markdown，`Title` 样式作为文档标题、首个标题前内容作为「前言」，标题通过 `styles.xml` 的样式名、`basedOn` 继承与 `outlineLvl` 识别，无 H1 时回退最浅标题级别；同时存在卷标题（H1）与章节标题（H2）时返回每章的 `volumeTitle`，列表读取 `numbering.xml` 并保留起始编号、层级与续段，表格转为 Markdown 表格，外部链接保留为 Markdown 链接，目录字段与文本框跳过，脚注 / 尾注 / 批注 / altChunk / OLE 对象 warning，超过 5000 章会截断并提示；PDF 后续。
- `writer_import_stage_batch` 暂存的 `chapters[].volumeTitle` 用于分卷导入：finish 时为卷创建根 `document_folders`（同名卷复用），章节写入对应 `folder_id`；会话记录源文件 `sourcePath`，用于 DOCX 图片导入：解析阶段在正文插入 `attachments/__docx_import__/` 占位符，finish 时重新读取源 DOCX 的 `word/media`，写入资料库 `attachments/<sha256>.<ext>`、登记 `document_assets`，并替换 contentJson 中的图片 `src`；文件写入失败会清理本次新建的附件。
- `writer_import_begin` 解析一次源文件，把章节预览写入应用数据目录下的 `import-sessions/<sessionId>/`，返回元数据与总章数；`writer_import_read_batch` 每次最多 50 章或约 2 MB，按 `offset` 顺序读取；`writer_import_cancel` 删除会话目录。会话暂存目录不进入资料库备份。`writer_import_stage_batch` 把转换后的章节写入 `staged.jsonl`，单批 ≤ 50 章、累计 ≤ 5000 章；`writer_import_finish` 读取暂存章节，调用现有一次性事务完成新建或追加，成功后才删除会话目录；finish 通过 `writer-import://progress` 报告章节创建进度。应用启动时清理超过 24 小时的会话目录。图片占位符仍在 finish 的事务前处理，失败由现有清理逻辑兜底。
- `writer_import_finish` 新建作品时在一个事务内创建作品、章节与初始版本；任一步失败整体回滚，不留下半个作品，并保留会话供重试或取消。单章 JSON ≤ 10 MB，单章正文 ≤ 200 万字符，章节 ≤ 5000。
- `writer_import_finish` 追加到现有作品时把章节写到末尾，`sortOrder` 从当前最大值继续；作品章节总数 ≤ 10000；同样在事务内写章节与初始版本，失败整体回滚。返回新章节 ID，供前端打开第一张新章节。
- 导入时跳过章节标题行；没有识别到标题则整本作为「全文」一章。Markdown / DOCX 保留原文，由前端转 TipTap。
- 错误码：`WRITER_IMPORT_FAILED`；底层解析错误仍可能返回 `BOOK_PARSE_FAILED`。
- 隐藏只写 `hidden_at`，不影响章节与回收站。
- 封面复制到 `library/covers/works/<uuid>.<ext>`；支持 PNG / JPG / WebP，≤ 10 MB，校验文件魔数。
- 错误码：`WRITER_WORK_NOT_FOUND`、`WRITER_WORK_INVALID_INPUT`、`WRITER_WORK_COVER_INVALID`、`WRITER_WORK_GROUP_NOT_FOUND`。

#### 作品分组

| 命令                            | 入参                                     | 返回                |
| ------------------------------- | ---------------------------------------- | ------------------- |
| `writer_work_groups_list`       | `{ input: { includeHidden?: boolean } }` | `WriterWorkGroup[]` |
| `writer_work_groups_create`     | `{ input: { name } }`                    | `WriterWorkGroup`   |
| `writer_work_groups_rename`     | `{ input: { id, name } }`                | `WriterWorkGroup`   |
| `writer_work_groups_set_hidden` | `{ input: { id, hidden } }`              | `WriterWorkGroup`   |
| `writer_work_groups_delete`     | `{ id }`                                 | `void`              |

约定：

- 名称 1–40 字符，大小写不敏感去重。
- 分组隐藏只影响分组卡片是否默认展示，不隐藏组内作品。
- 解散分组时作品 `group_id` 置空，作品保留。
- 错误码：`WRITER_WORK_GROUP_NOT_FOUND`、`WRITER_WORK_GROUP_INVALID_INPUT`、`WRITER_WORK_GROUP_NAME_CONFLICT`。

#### 码字台背景图

| 命令                            | 入参                            | 返回                  |
| ------------------------------- | ------------------------------- | --------------------- |
| `writer_background_get`         | 无                              | `WriterBackground`    |
| `writer_background_save`       | `{ settings }`                  | `WriterBackground`    |
| `writer_background_set_image`   | `{ input: { side, path } }`     | `WriterBackground`    |
| `writer_background_clear_image`| `{ input: { side } }`            | `WriterBackground`    |
| `writer_background_reset`      | 无                              | `WriterBackground`    |

约定：

- 与阅读器背景图同一范式，但只有**应用级一套设置**，没有按书覆盖；`side` 为 `light` / `dark`，按当前明暗侧选图。
- `WriterBackground` 含 `enabled`、`light`、`dark`；每个 slot 含 `relativePath`、`opacity`（0.05–1）、`blur`（0–24）、`fill`（`cover` / `contain` / `tile`）。
- `writer_background_set_image` 只接受 PNG / JPG / WebP（≤ 10 MB，校验文件魔数），复制到 `library/backgrounds/writer-<uuid>.<ext>` 并自动启用；更换、移除与 `reset` 会清理旧文件，删除失败写入 `pending_cleanup`。
- `save` 会归一化数值并把 `enabled` 收敛为「确实有图」；`get` 会裁剪已丢失的图片路径。
- 设置存于 `app_settings` 的 `ui.writer.background` 键，随 SQLite 备份恢复；图片位于 `library/`，随资料库备份。该键不在 `settings_set` 白名单内，但会被 `settings_get_all` 返回。
- 前端 URL 走既有 `asset.localhost` 协议，只允许读取 `library/` 内文件；背景层绘制在写作页根节点，工具栏与抽屉在上层。
- 错误码：`WRITER_BACKGROUND_INVALID`。

#### 写作字体

| 命令                  | 入参                               | 返回           |
| --------------------- | ---------------------------------- | -------------- |
| `writer_fonts_list`   | 无                                 | `WriterFont[]` |
| `writer_fonts_import` | `{ input: { sourcePath, name? } }` | `WriterFont`   |
| `writer_fonts_delete` | `{ id }`                           | `void`         |

约定：

- 只接受文件头为 TrueType / OpenType 的 `ttf` / `otf`；不限数量与单文件大小，复制前按资料库所在磁盘的可用空间校验。
- 字体文件复制到资料库 `library/fonts/<sha256>.<ext>`；重复文件按 SHA-256 去重，只更新显示名称。
- `WriterFont` 返回 `id`、`name`、`relativePath`、`format`、`sizeBytes`、`createdAt`；前端用 `relativePath` 通过 `asset://` 协议加载 `FontFace`。
- 字体文件只保存在本机，不进入文档 JSON、版本或备份；备份会跳过 `library/fonts/`，恢复时保留本机已有字体。字体元数据随数据库快照保存。
- 错误码：`WRITER_FONT_INVALID`、`WRITER_FONT_NOT_FOUND`。

#### 写作音效

| 命令                  | 入参                               | 返回            |
| --------------------- | ---------------------------------- | --------------- |
| `writer_sounds_list`   | 无                                 | `WriterSound[]` |
| `writer_sounds_import` | `{ input: { sourcePath, name? } }` | `WriterSound`   |
| `writer_sounds_delete` | `{ id }`                           | `void`          |

约定：

- 只接受文件头为 WAV / OGG / MP3 的音频；单文件 ≤ 20 MB，数量不限，复制前按资料库所在磁盘可用空间校验。
- 文件复制到资料库 `library/sounds/<sha256>.<ext>`；重复文件按 SHA-256 去重，只更新显示名称。
- `WriterSound` 返回 `id`、`name`、`relativePath`、`format`、`sizeBytes`、`createdAt`；前端用 `relativePath` 通过 `asset://` 协议交给 Web Audio 解码。
- 前端导入后会用音频元数据限制单条时长 ≤ 15 秒；超长文件会删除并提示，避免把整首歌设为按键音。
- 音效文件属于用户数据，位于 `library/sounds/`，随完整备份与恢复保留。
- 错误码：`WRITER_SOUND_INVALID`、`WRITER_SOUND_NOT_FOUND`。

#### 文件夹

| 命令                      | 入参                                      | 返回                         |
| ------------------------- | ----------------------------------------- | ---------------------------- |
| `document_folders_list`   | `{ input: { workId? } }`                  | `DocumentFolder[]`           |
| `document_folders_create` | `{ input: { workId?, name, parentId? } }` | `DocumentFolder`             |
| `document_folders_rename` | `{ input: { id, name } }`                 | `DocumentFolder`             |
| `document_folders_delete` | `{ id }`                                  | `{ movedDocuments: number }` |

约定：

- 最多 3 层嵌套；同一作品、同一父级下名称大小写不敏感去重。
- `workId` 省略时兼容旧调用返回全部；写作页始终传当前作品。
- `document_folders_delete` 删除文件夹及子文件夹，子树内文档移动到未分组，不删除文档。
- 名称 1–100 字符，拒绝控制字符。
- 错误码：`DOCUMENT_FOLDER_NOT_FOUND`、`DOCUMENT_FOLDER_INVALID_INPUT`、`DOCUMENT_FOLDER_NAME_CONFLICT`、`WRITER_WORK_NOT_FOUND`。

#### 文档

| 命令                   | 入参                                                                                                | 返回                     |
| ---------------------- | --------------------------------------------------------------------------------------------------- | ------------------------ |
| `documents_list`       | `{ input: { workId?, folderId?: string \| null, status?: 'active' \| 'deleted', scope?: 'chapter' \| 'outline', query?, limit? } }` | `DocumentSummary[]`      |
| `documents_recent`     | `{ limit? }`                                                                                        | `RecentDocument[]`       |
| `documents_tree`       | `{ input: { workId, query? } }`                                                                     | `DocumentTreeItem[]`     |
| `documents_outline_list` | `{ input: { workId } }`                                                                           | `OutlineDocument[]`      |
| `documents_word_total` | `{ input: { workId } }`                                                                             | `number`                 |
| `documents_create`     | `{ input: { workId?, title?, folderId?, contentJson?, outlineKind? } }`                             | `DocumentDetail`         |
| `documents_get`        | `{ id }`                                                                                            | `DocumentDetail`         |
| `documents_update`     | `{ input: { id, baseRevision, contentJson } }`                                                      | `DocumentDetail`         |
| `documents_snapshot`   | `{ input: { id, force?, minIntervalSeconds?, retention? } }`                                        | `DocumentSnapshotResult` |
| `documents_rename`     | `{ input: { id, title } }`                                                                          | `DocumentSummary`        |
| `documents_move`       | `{ input: { id, folderId: string \| null } }`                                                       | `DocumentSummary`        |
| `documents_reorder`    | `{ input: { workId, orderedIds: string[] } }`                                                       | `void`                   |
| `documents_delete`     | `{ id }`                                                                                            | `void`                   |
| `documents_restore`    | `{ id }`                                                                                            | `DocumentDetail`         |
| `documents_purge`      | `{ id }`                                                                                            | `void`                   |

约定：

- `documents_list` 的 `workId` 用于限定作品；`folderId` 省略表示作品内全部；`null` 表示未分组；字符串表示指定文件夹。`status` 默认 `active`；`deleted` 用于回收站。`scope` 取 `chapter` 或 `outline`：活动列表默认只看章节，回收站省略 `scope` 时返回全部文档，传 `chapter` / `outline` 时按模块分区。
- `documents_recent` 返回最近更新的活动章节，默认 1 条、最多 20 条；只包含活动作品下的章节，过滤已删除章节、已删除 / 隐藏作品与大纲节点，返回 `id / workId / workTitle / title / preview / wordCount / updatedAt`，用于首页「继续写作」。
- `documents_tree` 是活动章节目录的轻量接口：只返回 `id / workId / folderId / title / sortOrder / wordCount / createdAt / updatedAt`，不返回正文预览或内容；按 `sortOrder` 稳定排序，最多 10000 章，超过返回 `DOCUMENT_TREE_TOO_LARGE`。写作页目录与整本导出使用该接口。
- `documents_list` 仍保留 `limit` 默认 200、上限 500，主要用于回收站与兼容旧调用；活动章节侧栏不再依赖该分页。
- `documents_reorder` 只重排 `orderedIds` 中的章节，这些章节占用原有排序槽位，未传入章节相对位置不变；`orderedIds` 不能为空、不能重复，且必须属于当前作品。排序不递增 `revision`，也不改 `updatedAt`。
- `documents_word_total` 只汇总指定作品内 `deleted_at IS NULL` 且属于章节的文档（排除大纲与角色设定），用于状态栏的“全书字数”；不随当前文件夹过滤。
- `documents_create` 的 `workId` 决定章节归属；若传 `folderId`，文件夹必须属于同一作品。
- `documents_move` 会校验目标文件夹属于文档当前作品。
- `documents_create` 的 `contentJson` 用于 Markdown 导入；省略时写入 `{ "type": "doc", "content": [] }`。
- `documents_create` 的 `outlineKind` 取 `work / volume / chapter / idea / other`，写入后该文档从章节视图移除；`character` 不允许直接写入，由角色绑定派生。
- `documents_outline_list` 返回大纲文档：`{ id, workId, title, category, wordCount, sortOrder, createdAt, updatedAt }`；只包含 `outlineKind` 非空的文档，`category` 为 `work / volume / chapter / idea / character / other`，被未删除角色绑定的文档优先归为 `character`；按 `updatedAt` 倒序。
- 章节视图（`documents_tree`、`documents_list` status=active、`documents_word_total` 与作品统计）只按 `outlineKind IS NULL` 判断，角色绑定不影响章节归属；章节回收站传 `scope=chapter`，只列出章节；大纲回收站传 `scope=outline`，只列出大纲，两者互不混入。
- `content_text` 与 `word_count` 由服务端从 `contentJson` 派生，前端不传。
- `documents_update` 使用 `baseRevision` 做乐观锁；成功后 `revision + 1`。旧 revision 返回 `DOCUMENT_REVISION_CONFLICT`，`details.currentRevision` 给出当前值。
- `documents_snapshot` 把当前章节写入 `backups/chapters/<workId>/<documentId>/` 的 `.txt` 与 `.json`；`force` 忽略节流，`minIntervalSeconds` 默认 600，`retention` 默认 20，只清理该章旧快照。`skipped=true` 表示未到节流时间。
- `documents_rename` / `documents_move` 只改元数据，不递增 `revision`。
- `documents_delete` 只写 `deleted_at`；`documents_restore` 清除；`documents_purge` 要求文档已在回收站，彻底删除版本 / 资源行 / 文档行，并按引用计数清理物理文件。
- 标题 1–200 字符，默认 `无标题文档`；`contentJson` ≤ 10 MB；派生文本 ≤ 2,000,000 字符；`query` ≤ 100 字符；`limit` 默认 200，最大 500。
- 错误码：`DOCUMENT_NOT_FOUND`、`DOCUMENT_INVALID_INPUT`、`DOCUMENT_REVISION_CONFLICT`、`DOCUMENT_TREE_TOO_LARGE`、`STORAGE_PATH_ESCAPE`。

#### 版本

| 命令                        | 入参                                                | 返回                           |
| --------------------------- | --------------------------------------------------- | ------------------------------ |
| `documents_create_version`  | `{ input: { id, baseRevision, changeSummary? } }`   | `DocumentVersionSummary`       |
| `documents_list_versions`   | `{ documentId, limit? }`                            | `DocumentVersionSummary[]`     |
| `documents_get_version`     | `{ input: { documentId, versionId } }`              | `DocumentVersionDetail`        |
| `documents_history_stats`   | `{ input: { documentId? } }`                        | `DocumentHistoryStats`         |
| `documents_history_cleanup` | `{ input: { scope, documentId?, olderThanDays? } }` | `DocumentHistoryCleanupResult` |
| `documents_restore_version` | `{ input: { id, versionId, baseRevision } }`        | `DocumentDetail`               |

约定：

- 创建文档时写入版本 1，`changeSummary` 为 `初始版本`。
- `documents_get_version` 返回版本全文；版本必须属于指定文档，已删除文档仍可读取历史，恢复要求文档活动。`contentJson` 解析失败返回 `DOCUMENT_INVALID_INPUT`。
- `changeSummary = null` 表示自动快照；非空表示初始 / 手动 / 恢复版本。
- 自动快照间隔、自动/手动保留数量读取 `ui.history` 设置；缺省为 10 分钟、自动 20 个、手动 50 个。
- `documents_history_stats` 返回全库与指定章节的版本数量与字节估算；`documentId` 省略时只统计全库。
- `documents_history_cleanup` 只删除自动版本：`scope = document | olderThan | all`，每章最新一条版本始终保留，手动/恢复版本不受影响。`olderThan` 默认 30 天。
- `documents_restore_version` 在同一事务内更新文档并插入新版本，`changeSummary` 为 `恢复自版本 N`；不覆盖历史。
- 手动快照 / 恢复都要求 `baseRevision` 匹配。
- 版本全文预览、与当前正文对比和安全恢复已实现；写作回放属 W2c。
- 错误码：`DOCUMENT_NOT_FOUND`、`DOCUMENT_VERSION_NOT_FOUND`、`DOCUMENT_REVISION_CONFLICT`、`DOCUMENT_INVALID_INPUT`。

#### Markdown 与资源

| 命令                               | 入参                                                                         | 返回                          |
| ---------------------------------- | ---------------------------------------------------------------------------- | ----------------------------- |
| `documents_read_markdown`          | `{ path }`                                                                   | `{ filename, text }`          |
| `documents_read_text`              | `{ path }`                                                                   | `{ filename, text }`          |
| `documents_export_markdown`        | `{ input: { path, markdown } }`                                              | `{ path, bytes }`             |
| `documents_export_text`            | `{ input: { path, text } }`                                                  | `{ path, bytes }`             |
| `documents_export_docx`            | `{ input: { path, documentIds, title?, author?, subtitle?, volumeTitles?, includeChapterTitles?, headingOffset?, pageBreakBetween?, coverPage?, includeToc?, pageNumbers?, headerTitle?, marginTwips?, bodySizeHalfPoints?, lineSpacing? } }` | `{ path, bytes, chapters, warnings }` |
| `documents_export_epub`            | `{ input: { path, documentIds, title?, author?, volumeTitles? } }` | `{ path, bytes, chapters, warnings }` |
| `documents_export_markdown_folder` | `{ input: { directory, folderName, files: Array<{ filename, markdown }> } }` | `{ directory, files, bytes }` |
| `documents_upload_asset`           | `{ input: { documentId, path } }`                                            | `DocumentAsset`               |

约定：

- Markdown 转换在前端 `EditorAdapter` / feature service 完成；Rust 只负责受控文件读写。
- `documents_read_text` 读取 `.txt`，≤ 5 MB，UTF-8；用于码字台拖拽导入。
- `documents_read_markdown` 只接受 `.md` / `.markdown`，≤ 5 MB，UTF-8；`documents_export_markdown` 只接受 `.md` / `.markdown`，内容 ≤ 5 MB，父目录必须存在。
- `documents_export_text` 只接受 `.txt`，内容 ≤ 5 MB，父目录必须存在；用于单章导出纯文本。
- `documents_export_docx` 只接受 `.docx`，父目录必须存在；正文由 Rust 按 `documentIds` 顺序从数据库读取，单次最多 5000 章，输出 ≤ 200 MB。图片只从资料库 `attachments/` 读取并嵌入，单图 ≤ 20 MB；链接只保留 `http` / `https` / `mailto`；列表、表格、图片与标题层级无法完整表达时通过 `warnings` 返回，不阻断导出。`volumeTitles` 是根文件夹 ID → 卷标题的映射：命中时卷标题为 Heading 1、章节标题为 Heading 2，正文标题继续顺延；未命中时章节标题仍为 Heading 1。`includeChapterTitles` 默认 `true`，`headingOffset` 默认 `1`（章节标题级别），`pageBreakBetween` 默认 `true`。`coverPage` / `includeToc` / `pageNumbers` 默认 `false`：开启后分别插入封面分页、目录域（Word 中更新域后显示）、页脚 PAGE 页码；目录同时写入 `w:updateFields`。`headerTitle` 默认 `false`，开启后在页眉显示作品标题；`marginTwips` 默认 `1440`，`bodySizeHalfPoints` 默认 `21`（五号），`lineSpacing` 默认 `360`（1.5 倍）。章节批量读取，文件先写同目录临时文件再替换目标。
- `documents_export_epub` 只接受 `.epub`，父目录必须存在；正文由 Rust 按 `documentIds` 顺序读取，单次最多 5000 章，输出 ≤ 200 MB。生成 EPUB 3 流式包：`mimetype` 首条且不压缩、`META-INF/container.xml`、OPF 清单与 spine、`nav.xhtml` 目录、章节 XHTML、基础 CSS 与内嵌图片；`volumeTitles` 用于导航分组。图片只从资料库 `attachments/` 读取，单图 ≤ 20 MB，缺失或非法图片返回 `warnings` 并跳过；不内嵌字体，不做固定版式。
- `documents_export_markdown_folder` 在用户选择目录下创建作品子目录，每章一个 `.md`；单章 ≤ 5 MB，总计 ≤ 200 MB，最多 5000 个文件，文件名拒绝路径分隔符与重复。
- `documents_upload_asset` 只接受 PNG / JPEG / WebP / GIF，≤ 10 MB，校验文件魔数；写入 `attachments/<sha256>.<ext>`，元数据写 `document_assets`。
- 图片 `src` 只保存 `attachments/` 开头的相对路径；拒绝绝对路径、`..`、`file://`、`javascript:`、`data:`。
- 错误码：`DOCUMENT_MARKDOWN_INVALID`、`DOCUMENT_EXPORT_FAILED`、`DOCUMENT_ASSET_INVALID`、`DOCUMENT_NOT_FOUND`、`STORAGE_PATH_ESCAPE`。

#### 写作 DTO

```ts
interface WriterWork {
  id: string
  title: string
  author: string | null
  description: string | null
  coverPath: string | null
  groupId: string | null
  sortOrder: number
  hiddenAt: string | null
  volumeCount: number
  chapterCount: number
  wordCount: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

interface WriterWorkGroup {
  id: string
  name: string
  sortOrder: number
  hiddenAt: string | null
  createdAt: string
  updatedAt: string
}

interface CharacterGroup {
  id: string
  workId: string
  name: string
  sortOrder: number
  createdAt: string
  updatedAt: string
}

interface CharacterSummary {
  id: string
  workId: string
  groupId: string | null
  name: string
  tagline: string
  aliases: { name: string; recognize: boolean }[]
  introPreview: string
  profileDocumentId: string | null
  color: string
  sortOrder: number
  revision: number
  createdAt: string
  updatedAt: string
  deletedAt: string | null
  tags: Tag[]
}

interface CharacterDetail extends CharacterSummary {
  introJson: Record<string, unknown>
  introText: string
  attributes: { key: string; value: string }[]
}

type WriterImportTextFormat = 'plain' | 'markdown'

interface WriterImportPreview {
  title: string
  author: string | null
  description: string | null
  format: WriterImportTextFormat
  chapters: Array<{ title: string; text: string }>
  warnings: string[]
}

interface WriterImportResult {
  workId: string
  title: string
  chapters: number
}

interface WriterImportAppendResult {
  workId: string
  chapters: number
  documentIds: string[]
}

interface SearchResult {
  kind: 'book' | 'chapter' | 'document' | 'excerpt' | 'note' | 'memo' | 'character'
  id: string
  title: string
  snippet: string
  matchCount?: number | null
  bookId: string | null
  workId: string | null
  documentId: string | null
}

interface DocumentFolder {
  id: string
  workId: string | null
  parentId: string | null
  name: string
  sortOrder: number
  documentCount: number
  createdAt: string
  updatedAt: string
}

interface DocumentSummary {
  id: string
  workId: string | null
  folderId: string | null
  title: string
  wordCount: number
  revision: number
  sortOrder: number
  preview: string
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

interface DocumentDetail extends DocumentSummary {
  contentJson: Record<string, unknown>
  contentText: string
}

interface DocumentTreeItem {
  id: string
  workId: string
  folderId: string | null
  title: string
  sortOrder: number
  wordCount: number
  createdAt: string
  updatedAt: string
}

interface OutlineDocument {
  id: string
  workId: string
  title: string
  category: 'work' | 'volume' | 'chapter' | 'idea' | 'character' | 'other'
  wordCount: number
  sortOrder: number
  createdAt: string
  updatedAt: string
}

interface DocumentVersionSummary {
  id: string
  documentId: string
  versionNumber: number
  isAuto: boolean
  changeSummary: string | null
  preview: string
  createdAt: string
}

interface DocumentVersionDetail {
  id: string
  documentId: string
  versionNumber: number
  isAuto: boolean
  changeSummary: string | null
  contentJson: Record<string, unknown>
  contentText: string
  wordCount: number
  createdAt: string
}

interface DocumentHistoryStats {
  totalCount: number
  totalBytes: number
  autoCount: number
  manualCount: number
  documentCount: number
  documentBytes: number
  documentAutoCount: number
  documentManualCount: number
  oldestAt: string | null
  newestAt: string | null
}

interface DocumentHistoryCleanupResult {
  removed: number
  freedBytes: number
}

interface DocumentAsset {
  id: string
  documentId: string
  relativePath: string
  mimeType: string | null
  createdAt: string
}
```

### 知识整理

已实现：

- `excerpts_list`
- `excerpts_create`
- `excerpts_update_note`
- `excerpts_set_tags`
- `excerpts_delete`
- `notes_list`
- `notes_create`
- `notes_update`
- `notes_delete`
- `tags_list`

规划中：

- `knowledge_cards_create`
- `knowledge_cards_update`
- `tags_create`
- `tags_update`
- `tags_delete`

### 引用与搜索

已实现：

- `search_all`

规划中：

- `citations_create`
- `citations_list`
- `search_history_list`
- `search_history_clear`

### 备份

已实现：

- `backup_create`
- `backup_create_auto`
- `backup_inspect`（校验并读取清单）
- `backup_prepare_restore`
- `app_restart`

规划中：

- `backup_list`
- `backup_verify`
- `backup_restore`

## 2. IPC 设计规范

- 命令使用稳定、可读的 snake_case 名称。
- 请求和响应结构使用 DTO，不直接暴露数据库实体。
- 所有列表接口支持分页或限制返回数量。
- 错误结构保持统一，例如 `code`、`message`、`details`。
- 不向前端返回任意内部文件系统路径，除非接口确实需要且经过权限控制。
- 可能耗时的操作支持进度事件或任务 ID。
- 命令参数进行边界校验，包括字符串长度、文件大小和 ID 格式。

## 3. 命名与序列化

- Rust 命令函数 snake_case，DTO 使用 `#[serde(rename_all = "camelCase")]`。
- 前端调用统一经 `services/ipc/invoke.ts`，不直接散落 `invoke`。
- 命令名集中登记在 `services/ipc/commands.ts`。

## 4. 统一错误结构

```json
{
  "code": "BOOK_IMPORT_FAILED",
  "message": "书籍导入失败",
  "details": {
    "reason": "UNSUPPORTED_FORMAT"
  }
}
```

### 错误码约定

| 前缀          | 领域       |
| ------------- | ---------- |
| `SYSTEM_`     | 系统与存储 |
| `BOOK_`       | 书库与导入 |
| `READER_`     | 阅读与进度 |
| `ANNOTATION_` | 标注与批注 |
| `DOCUMENT_`   | 文档与版本 |
| `KNOWLEDGE_`  | 知识整理   |
| `SEARCH_`     | 搜索       |
| `BACKUP_`     | 备份与恢复 |

错误码在实现时集中定义，前端按 `code` 分流提示，不解析 `message`。

## 5. 长任务与进度

导入、备份、恢复等可能耗时：

- 调用返回 `taskId`。
- 任务状态通过 `TaskRegistry` 维护，`tasks_list` 可查询当前进程内的任务快照。
- 任务为内存态，重启后清空；单进程最多保留 200 条，超出时优先淘汰最早结束的任务，运行中的任务不会被淘汰。
- 通过 Tauri event 推送进度。
- 支持取消：`task_cancel`（M2 实现）。
- 前端 Store 维护任务状态，不阻塞主界面。

### 事件

| 事件               | 时机     | payload                                       |
| ------------------ | -------- | --------------------------------------------- |
| `task://progress`  | 进度更新 | `{ taskId, kind, processed, total, message }` |
| `task://completed` | 任务完成 | `{ taskId, kind }`                            |
| `task://failed`    | 任务失败 | `{ taskId, kind, code, message }`             |

事件名与 payload 定义在 `src-tauri/src/events/`，前端监听封装在 `src/services/ipc/events.ts`。

### 任务状态

`pending` → `running` → `completed` / `failed` / `cancelled`。V1 任务只存在于当前进程，重启后清空。

### 命令

- `tasks_list`：返回当前任务快照列表。

## 6. DTO 示例

```ts
export interface Book {
  id: string
  title: string
  authors: string[]
  format: 'epub' | 'pdf' | 'txt' | 'md'
  coverPath?: string
  createdAt: string
  updatedAt: string
}

export type ReaderLocator =
  | { type: 'epub'; cfi: string; href?: string }
  | { type: 'pdf'; page: number; x?: number; y?: number }
  | { type: 'text'; offset: number }
```
