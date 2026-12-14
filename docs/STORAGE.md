# 本地资料库与文件存储

> 状态：V1.0 基线
> 读者：后端开发、维护者
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[DATABASE.md](DATABASE.md)、[BACKUP.md](BACKUP.md)

## 1. 应用资料库结构

资料分为数据库、书籍原文件、附件、缓存和备份：

```text
AppData/
└─ Ripple/
   ├─ library-root.json      # 可选，指向自定义资料库根目录
   ├─ library-cleanup.json   # 可选，迁移后待删除的旧资料库路径
   ├─ system-root.json       # 可选，指向自定义系统数据根目录
   ├─ system-cleanup.json    # 可选，迁移后待删除的旧系统数据路径
   ├─ database/
   │  └─ app.sqlite
   ├─ library/               # 默认位置；自定义后不再使用
   │  ├─ books/
   │  ├─ attachments/
   │  ├─ covers/
   │  ├─ backgrounds/
   │  ├─ fonts/
   │  ├─ sounds/
   │  └─ exports/
   ├─ cache/
   │  ├─ thumbnails/
   │  └─ reader/
   ├─ backups/
   └─ logs/
```

实际路径通过 Tauri 应用数据目录 API 获取，不硬编码用户目录。`library-root.json` 与 `system-root.json` 只在用户迁移后存在，启动时先于数据库读取；未迁移时系统数据与资料库仍在应用数据目录。

## 1.1 资料库位置迁移

- 设置页「数据与存储」提供「更改位置」；只迁移 `library/`，不迁移数据库、缓存、备份、日志和导入临时文件。
- 目标必须是已存在、可写、空目录，不能位于当前资料库内部，也不能与保留目录互相包含。
- 复制使用目标目录内的 staging，先校验文件数与字节数，再移动到目标并写入 `library-root.json`；成功后重启应用。
- 旧资料库默认保留；用户选择删除时写入 `library-cleanup.json`，在下次启动、应用已经使用新资料库后后台删除。删除前校验路径与 `books/` 结构，失败保留记录并在下次启动重试。
- 迁移期间应避免导入、删除书籍或写入图片；资料库变化会导致迁移失败并要求重试。
- 详见 [ADR 0014](ADR/0014-relocatable-library.md)。

## 1.2 系统数据位置迁移

- 系统数据根包含 `database/`、`cache/`、`backups/`、`logs/`，以及 `database/import-sessions/`。
- 设置页「数据与存储」的「系统与临时」提供「更改位置」；资料库位置不会随之改变。
- 目标必须是已存在、可写、空目录，不能与当前系统数据根、资料库目录或应用数据目录互相包含。
- SQLite 使用 `VACUUM INTO` 生成一致快照；备份目录整体复制并校验文件数与字节数；缓存、日志与导入临时文件在新位置重新创建，不复制。
- 成功后写入 `system-root.json` 并重启。旧系统数据默认保留；选择删除时写入 `system-cleanup.json`，重启后只删除旧根下的 `database`、`cache`、`backups`、`logs`，旧资料库不删除。
- `system-root.json` 指向的目录不存在或缺少 `database/app.sqlite` 时启动失败，不创建空数据库。
- 详见 [ADR 0015](ADR/0015-relocatable-system-data.md)。

## 2. 文件管理原则

- 导入书籍时复制到 `library/books/`。
- 数据库只保存相对于资料库根目录的路径。
- 不将绝对路径作为业务实体的唯一标识。
- 删除书籍时先执行业务校验，再安排文件清理。
- 文件删除失败应记录待清理任务，避免数据库已删除但文件残留且无法追踪。
- 文件复制使用临时文件，完成校验后再原子重命名到正式位置。
- 大文件导入应支持进度反馈、取消和失败清理。
- 所有托管路径必须规范化，并校验仍在资料库目录内。
- 文档图片写入 `library/attachments/<sha256>.<ext>`；元数据写 `document_assets`，内容 JSON 只保存相对路径。
- 文档软删除保留图片；彻底删除时按 `relative_path` 引用计数清理，文件删除失败写 `pending_cleanup`。

## 3. 文件去重

通过 SHA-256 等内容哈希识别相同文件。

- 是否跨书籍复用物理文件，由 `FileStorageService` 统一决定。
- 数据库唯一约束不能代替文件存储层的去重策略。
- 去重时必须区分「同一文件被多个书目引用」与「用户导入了两个独立书目记录」。

## 4. 目录归属

| 目录 | 是否托管 | 是否纳入备份 | 说明 |
|---|---|---|---|
| `library/books/` | 是 | 是 | 书籍原文件 |
| `library/attachments/` | 是 | 是 | 文档图片与通用附件；文档图片按 SHA-256 命名 |
| `library/covers/` | 是 | 是 | 持久化封面；作品封面位于 `covers/works/` |
| `library/backgrounds/` | 是 | 是 | 阅读器背景图与应用整体背景图 |
| `library/fonts/` | 是 | 否 | 写作导入字体；属本机 UI 偏好，不进入备份业务数据 |
| `library/sounds/` | 是 | 是 | 用户导入的码字音效；按 SHA-256 命名，随备份恢复 |
| `library/exports/` | 是 | 否 | 用户导出的中间产物 |
| `cache/` | 否 | 否 | 可重建 |
| `backups/` | 是 | — | 备份目标 |
| `logs/` | 否 | 否 | 诊断日志 |

## 5. 文件与数据库的一致性

文件系统与数据库无法构成原子事务，采用以下补偿机制：

1. 写入前创建临时文件（`.tmp` 后缀）。
2. 校验哈希与大小。
3. 原子重命名到正式路径。
4. 数据库事务写入元数据。
5. 事务失败：删除正式文件；删除失败则写入 `pending_cleanup` 任务。
6. 删除文件失败：写入 `pending_cleanup` 任务，后台重试。

文档资源额外规则：

- 上传图片先写文件，再插入 `document_assets`；数据库写入失败时清理新文件或写 `pending_cleanup`。
- 软删除文档不删除图片，保证恢复后仍可用。
- 彻底删除文档：先收集 `document_assets.relative_path`，数据库事务删除版本 / 资源行 / 文档行；提交后按引用计数删除物理文件，仍被其他文档引用时保留。
- 每次保存不立即回收图片，避免撤销或恢复旧版本后出现坏图。

导入选择「文件先提交、数据库后写」而不是相反，是为了避免数据库记录指向不存在的文件。代价是崩溃时可能留下孤儿文件，但不会产生坏记录，孤儿文件可由清理任务处理。

## 6. 路径安全

- 拒绝绝对路径、`..`、根目录与盘符。
- 目标文件不存在时先做组件级校验；文件存在后可用 `canonicalize` 再确认前缀仍在资料库内。
- 拒绝符号链接指向库外的请求。
- 不向前端返回内部绝对路径，除非接口明确需要且经过权限控制。

## 7. 已落地的实现

| 位置 | 内容 |
|---|---|
| `infrastructure/filesystem/layout.rs` | `StorageLayout`：启动时创建 `database/`、`library/{books,attachments,covers,exports}`、`cache/`、`backups/`、`logs/`；提供 `resolve_in_library` 与 `resolve_in_root` |
| `infrastructure/filesystem/storage.rs` | `FileStorageService`：SHA-256、两阶段复制（`stage_import` / `commit_import` / `discard_import`）、删除失败写入 `pending_cleanup` |
| `infrastructure/parsers/epub.rs` | `parse_epub`：读取 container、OPF、NAV/NCX，返回元数据与多层目录；带 ZIP 条目数、解压体积与 XML 大小上限 |
| `infrastructure/parsers/txt.rs` | `parse_text`：解码为 UTF-8（GB18030 回退），提取书名/作者/简介，按章节标题切分；上限 50 MB |
| `infrastructure/database/repositories/book_import_repository.rs` | `BookImportRepository::insert_import`：书籍、文件、章节单事务写入 |
| `infrastructure/database/repositories/book_repository.rs` | `BookRepository`：书籍列表与计数，软删除过滤 |
| `application/books.rs` | `BookService`：编排 repository，不直接暴露 SQLx |
| `application/import.rs` | `BookImportService`：按扩展名分派 EPUB / PDF / TXT / Markdown / DOCX，负责校验、去重、解析、文件提交、写库与失败补偿；DOCX 经中间模型转 EPUB 后按 EPUB 托管 |
| `application/reader_background.rs` | `ReaderBackgroundService`：校验图片魔数与大小、托管到 `library/backgrounds/`、读写 `app_settings`、替换与清理旧图 |
| `application/appearance.rs` | `AppearanceBackgroundService`：校验应用整体背景图、托管到 `library/backgrounds/`、维护 `ui.appearance.background` 并清理旧图 |
| `application/system.rs` | `SystemService`：汇总数据根目录、数据库、资料库各子目录路径与递归大小，并按白名单打开系统文件管理器 |
| `application/storage_migration.rs` | `StorageMigrationService`：校验目标目录、检查空间、staging 复制与校验、写入 `library-root.json` |
| `application/system_migration.rs` | `SystemMigrationService`：`VACUUM INTO` 数据库快照、复制备份、写入 `system-root.json` 与清理队列 |
| `infrastructure/filesystem/location.rs` | 启动阶段读写 `library-root.json` / `system-root.json` 与清理队列 |
| `infrastructure/filesystem/tree.rs` | 目录递归统计、复制与清空 |
| `infrastructure/filesystem/open.rs` | 调用系统文件管理器打开目录或定位文件；不接受任意路径，仅由 `SystemService` 白名单解析 |
| `infrastructure/filesystem/disk.rs` | 磁盘可用空间检查与目录递归大小统计 |
| `application/settings.rs` | `SettingsService`：只读写 `ui.` 前缀的前端设置，白名单键 + JSON 校验，值上限 64 KB |
| `domain/book/mod.rs` | `Book` 领域类型，不依赖 SQLx / Tauri |

路径规则：

- `resolve_in_library("books/a.epub")` 返回 `library/books/a.epub`。
- `resolve_in_library("../a.epub")`、绝对路径、含盘符路径一律返回 `STORAGE_PATH_ESCAPE`。
- 通过词法检查后还会 `canonicalize` 最近的已存在祖先，确认解析结果仍位于资料库内，防止符号链接逃逸；尚未创建的目标文件同样适用。
- 导入先生成随机 `.tmp`，哈希与大小校验通过后才 `rename` 到正式路径；失败清理临时文件。

测试覆盖：路径穿越拒绝、相对路径解析、哈希稳定、导入复制、导入越界拒绝、临时文件丢弃、EPUB 元数据/NAV/NCX 解析、TXT 元数据/章节/GB18030 回退、PDF 头校验、重复导入拦截、解析失败无残留。

### 7.1 M4 写作存储（已接入）

- `document_assets` 已接入上传、按文档列出、按路径引用计数与彻底删除。
- `PendingCleanupRepository` 已接入，`FileStorageService::remove_or_queue` 的 SQL 已收敛到 repository。
- 文档图片路径必须通过 `resolve_in_library`；只接受 `attachments/` 开头。
- 文档版本与图片清理测试使用临时目录，不触碰用户资料库。

## 8. 设置存储

- 用户设置（外观、阅读排版、章节规则、伴读窗口开关）写入 SQLite `app_settings`，键统一使用 `ui.` 前缀，值为 JSON 文本。
- 应用整体背景图的相对路径由后端写入 `ui.appearance.background`，不属于 `settings_set` 白名单；前端只读，图片文件位于 `library/backgrounds/`。
- 前端启动时通过 `settings_get_all` 一次读取，写入经 250ms 合并后调用 `settings_set`；后端只接受白名单键。
- 旧版 `localStorage` 键（`ripple.appearance`、`ripple.reader.preferences`、`ripple.reader.chapterRules`、`ripple.reader.companion.*`）在首次启动时迁移到数据库，写入成功后才删除旧键；迁移失败保留旧键，下次启动重试。
- `localStorage` 只保留纯 UI 状态：侧栏、书库视图/排序/分组、窗口位置、临时面板开关。
- 备份只需覆盖 `app.sqlite` 即可包含全部用户设置；`localStorage` 中的 UI 状态不进入备份。
