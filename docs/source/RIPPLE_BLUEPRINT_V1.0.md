# Ripple 观澜 --- 阅读与写作一体化桌面应用 工程实施蓝图 V1.0

> 文档状态：V1.0 基线方案（源文档，已拆分为 `docs/` 下各专题）\
> 首发平台：Windows\
> 产品形态：本地优先（Local-first）的阅读与写作一体化桌面应用\
> 同步策略：V1 不实现云同步，预留同步接口\
> 项目名：Ripple　中文名：观澜　拼音：Guanlan

> **本文档的定位**
>
> 这是项目立项阶段的完整实施蓝图，保留作为**可溯源的原始基线**。正式开发时以拆分后的文档为准：
>
> - 产品与范围：[PRD.md](../PRD.md)、[ACCEPTANCE.md](../ACCEPTANCE.md)
> - 架构与分层：[ARCHITECTURE.md](../ARCHITECTURE.md)
> - 数据与存储：[DATABASE.md](../DATABASE.md)、[STORAGE.md](../STORAGE.md)
> - 接口与前端：[IPC_API.md](../IPC_API.md)、[FRONTEND.md](../FRONTEND.md)
> - 品牌与界面：[BRAND.md](../BRAND.md)、[UI_GUIDELINES.md](../UI_GUIDELINES.md)
> - 排期与风险：[ROADMAP.md](../ROADMAP.md)、[RISKS.md](../RISKS.md)
>
> 若本文档与专题文档冲突，**以专题文档为准**；品牌名称已统一为 Ripple / 观澜。

------------------------------------------------------------------------

## 1. 项目概述

### 1.1 产品定位

本项目是一款将**电子书阅读、资料管理、摘录批注、知识整理与长短文写作**整合在一起的
Windows 桌面应用。

它不是简单的阅读器与 Markdown
编辑器拼接，而是围绕同一套本地资料库建立工作流：

1.  导入并管理电子书与阅读资料。
2.  在阅读过程中记录进度、书签、高亮和批注。
3.  将有价值的段落整理为摘录、笔记或知识卡片。
4.  在写作时复用摘录、笔记和引用来源。
5.  通过统一搜索找到书籍、文档、摘录和知识内容。
6.  将所有数据保存在本地，支持备份与恢复。

### 1.2 产品目标

-   阅读与写作使用统一的资料库和知识体系。
-   核心功能离线可用，不依赖账号或云服务。
-   导入的书籍由应用统一托管，降低文件丢失和路径变化带来的问题。
-   富文本作为主要写作体验，同时兼容 Markdown 导入、导出和编辑。
-   模块边界清晰，便于后续扩展同步、AI 辅助和更多文件格式。

### 1.3 V1 范围

  模块       V1 范围
  ---------- --------------------------------------------------
  书库       导入、列表、搜索、分类、元数据编辑、删除
  阅读器     EPUB、PDF、TXT、Markdown 基础阅读
  阅读记录   阅读进度、最近阅读、书签
  标注       高亮、批注、摘录
  写作       富文本编辑、新建文档、自动保存、文档版本基础能力
  知识整理   笔记、知识卡片、标签、引用
  搜索       书籍、文档、笔记、摘录的统一搜索
  数据管理   本地 SQLite、附件托管、备份与恢复
  设置       阅读与编辑偏好、存储位置、基础应用设置

### 1.4 暂不纳入 V1

-   多设备云同步与账号系统。
-   实时多人协作。
-   在线书城或内容分发。
-   复杂的 AI 对话与自动知识图谱构建。
-   移动端客户端。
-   复杂的插件市场。

这些功能应通过服务接口和数据模型预留扩展点，但不应拖慢 V1
的本地核心体验。

------------------------------------------------------------------------

## 2. 已确定的产品与技术决策

  ------------------------------------------------------------------------------------------
  决策项                  V1 决策                 说明
  ----------------------- ----------------------- ------------------------------------------
  核心模式                阅读与写作一体化        阅读、摘录、知识整理、写作构成连续工作流

  目标用户                通用用户                不只面向学术研究或专业写作者

  首发平台                Windows                 优先保证 Windows 安装、运行和文件体验

  书籍存储                Managed                 导入时复制到应用资料库，由应用管理副本

  编辑器模式              Rich text               富文本为主，兼容 Markdown

  数据同步                Later                   V1 纯本地，架构预留同步能力

  数据库                  SQLite                  本地单用户数据存储

  桌面框架                Tauri 2                 Rust 后端与 Web 前端组合
  ------------------------------------------------------------------------------------------

------------------------------------------------------------------------

## 3. 技术选型

### 3.1 总体技术栈

  层级            技术           职责
  --------------- -------------- --------------------------------
  桌面容器        Tauri 2        窗口、系统集成、IPC、安全能力
  后端            Rust           文件管理、数据库访问、业务服务
  前端框架        Vue 3          页面与交互
  语言            TypeScript     前端类型约束
  构建工具        Vite           开发与构建
  样式            Tailwind CSS   设计系统与布局
  UI 基础组件     Reka UI        可访问性与交互基础
  状态管理        Pinia          模块状态管理
  富文本          TipTap 3       主要写作编辑器
  Markdown 编辑   CodeMirror 6   Markdown 源码模式、辅助编辑
  EPUB 阅读       epub.js        EPUB 内容解析与呈现
  PDF 阅读        PDF.js         PDF 页面渲染与文本层
  数据库          SQLite         本地持久化
  数据访问        SQLx           Rust 异步数据库访问
  数据校验        Zod            前端输入与数据边界校验
  测试            Vitest         前端单元与组件测试
  Rust 测试       cargo test     后端单元与集成测试

### 3.2 选型原则

1.  **优先使用成熟组件**：阅读器和编辑器不从零开发。
2.  **业务逻辑不依赖 UI**：核心业务放在 Rust application/domain 层。
3.  **前后端契约明确**：IPC DTO 使用稳定、可版本化的数据结构。
4.  **本地优先**：断网时阅读、写作、搜索和资料整理仍可用。
5.  **模块可替换**：编辑器、阅读器、数据库访问实现尽量通过接口隔离。

### 3.3 关键技术注意事项

-   epub.js 与 PDF.js 的数据加载、文件 URL 和资源访问需要通过 Tauri
    的安全机制设计，不能随意开放本地文件访问。
-   TipTap JSON 是富文本内容的主要持久化格式；Markdown
    是导入、导出和兼容格式，不建议把 Markdown 字符串作为唯一数据源。
-   CodeMirror 6 适合源码编辑，不应与 TipTap
    同时承担同一份内容的双向实时编辑，除非专门实现转换与冲突处理。
-   SQLx 的数据库连接初始化必须统一管理。
-   中文全文搜索不能只依赖 SQLite FTS5 默认 `unicode61` 分词器。

------------------------------------------------------------------------

## 4. 系统架构

### 4.1 分层结构

``` text
┌───────────────────────────────────────────────┐
│                  Vue 3 UI                     │
│ Pages / Components / Pinia / Composables      │
└───────────────────────┬───────────────────────┘
                        │ typed IPC
┌───────────────────────▼───────────────────────┐
│               Tauri Commands                  │
│ 参数校验 / DTO 转换 / 权限边界 / 错误映射       │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│              Application Services             │
│ BookService / ReaderService / WriterService   │
│ SearchService / BackupService / Knowledge...  │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│                 Domain Layer                   │
│ Entities / Value Objects / Domain Rules       │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│              Infrastructure                   │
│ SQLite Repositories / File Storage / Parsers  │
└───────────────────────┬───────────────────────┘
                        │
┌───────────────────────▼───────────────────────┐
│            SQLite + Managed Files              │
└───────────────────────────────────────────────┘
```

### 4.2 各层职责

#### 前端 UI 层

-   页面展示与交互。
-   表单状态、临时编辑状态和视图状态管理。
-   调用前端 service，不直接在页面中散落 `invoke`。
-   不承载文件导入、数据库事务等核心业务逻辑。

#### Tauri Commands 层

-   作为前端与 Rust 的 IPC 边界。
-   接收参数、校验输入、调用 application service。
-   将内部错误映射为稳定的前端错误结构。
-   不在 command 中堆积业务流程和 SQL。

#### Application 层

-   编排业务用例。
-   管理事务边界。
-   协调 repository、文件存储和解析器。
-   实现导入、删除、备份、恢复等跨资源操作。

#### Domain 层

-   定义核心实体、值对象和业务规则。
-   不依赖 Vue、Tauri、SQLx 等基础设施。
-   保持业务规则可单元测试。

#### Infrastructure 层

-   SQLite repository 实现。
-   文件系统存储实现。
-   EPUB、PDF、文本解析器适配。
-   搜索索引与备份文件实现。

### 4.3 关键架构约束

-   一个方法只负责一个清晰职责；复杂流程由 application service 编排。
-   Command 只负责 IPC 适配，不直接拼接复杂 SQL。
-   页面不直接访问数据库或文件系统。
-   Repository 负责数据持久化，不负责决定业务策略。
-   文件系统操作与数据库事务无法天然构成一个原子事务，必须设计补偿与清理流程。
-   同步功能未来通过接口接入，不在 V1 中提前实现复杂同步逻辑。

------------------------------------------------------------------------

## 5. 推荐工程目录

``` text
Ripple/
├─ docs/
│  ├─ PRD.md
│  ├─ ARCHITECTURE.md
│  ├─ DATABASE.md
│  ├─ IPC_API.md
│  ├─ UI_GUIDELINES.md
│  ├─ DEVELOPMENT_PLAN.md
│  └─ ADR/
│     ├─ 0001-tauri-v2.md
│     ├─ 0002-local-first.md
│     └─ 0003-rich-text-storage.md
│
├─ public/
│  └─ icons/
│
├─ src/
│  ├─ app/
│  │  ├─ App.vue
│  │  ├─ router/
│  │  └─ providers/
│  │
│  ├─ components/
│  │  ├─ ui/
│  │  ├─ layout/
│  │  ├─ editor/
│  │  ├─ reader/
│  │  └─ common/
│  │
│  ├─ features/
│  │  ├─ library/
│  │  │  ├─ components/
│  │  │  ├─ pages/
│  │  │  ├─ stores/
│  │  │  ├─ services/
│  │  │  └─ types/
│  │  ├─ reader/
│  │  ├─ writer/
│  │  ├─ knowledge/
│  │  ├─ search/
│  │  ├─ settings/
│  │  └─ backup/
│  │
│  ├─ services/
│  │  ├─ ipc/
│  │  │  ├─ invoke.ts
│  │  │  └─ commands.ts
│  │  └─ platform/
│  │
│  ├─ stores/
│  ├─ composables/
│  ├─ types/
│  ├─ utils/
│  ├─ styles/
│  └─ main.ts
│
├─ src-tauri/
│  ├─ capabilities/
│  ├─ icons/
│  ├─ migrations/
│  ├─ src/
│  │  ├─ main.rs
│  │  ├─ lib.rs
│  │  ├─ app/
│  │  │  ├─ state.rs
│  │  │  └─ setup.rs
│  │  ├─ commands/
│  │  │  ├─ system.rs
│  │  │  ├─ books.rs
│  │  │  ├─ reader.rs
│  │  │  ├─ annotations.rs
│  │  │  ├─ documents.rs
│  │  │  ├─ knowledge.rs
│  │  │  ├─ search.rs
│  │  │  └─ backup.rs
│  │  ├─ domain/
│  │  │  ├─ book/
│  │  │  ├─ document/
│  │  │  ├─ annotation/
│  │  │  └─ knowledge/
│  │  ├─ application/
│  │  │  ├─ books/
│  │  │  ├─ reader/
│  │  │  ├─ writer/
│  │  │  ├─ knowledge/
│  │  │  ├─ search/
│  │  │  └─ backup/
│  │  ├─ infrastructure/
│  │  │  ├─ database/
│  │  │  │  ├─ pool.rs
│  │  │  │  └─ repositories/
│  │  │  ├─ filesystem/
│  │  │  ├─ parsers/
│  │  │  └─ search/
│  │  └─ error/
│  └─ tauri.conf.json
│
├─ tests/
│  ├─ frontend/
│  └─ integration/
│
├─ package.json
├─ pnpm-lock.yaml
├─ tsconfig.json
├─ vite.config.ts
└─ README.md
```

### 5.1 目录约束

-   `features/` 按业务模块组织前端代码。
-   `components/ui/` 只放通用基础组件，不放业务逻辑。
-   `services/ipc/` 统一管理 IPC 调用。
-   `commands/` 只负责接入和转换。
-   `application/` 按用例组织服务。
-   `domain/` 不依赖数据库实现。
-   `infrastructure/` 放数据库、文件系统和解析器等实现。
-   避免建立无明确职责的 `common.ts`、`helpers.ts` 或巨型 `utils` 文件。

------------------------------------------------------------------------

## 6. 本地数据与文件存储设计

### 6.1 应用资料库

建议将应用资料分为数据库、书籍原文件、附件、缓存和备份：

``` text
AppData/
└─ Ripple/
   ├─ database/
   │  └─ app.sqlite
   ├─ library/
   │  ├─ books/
   │  ├─ attachments/
   │  ├─ covers/
   │  └─ exports/
   ├─ cache/
   │  ├─ thumbnails/
   │  └─ reader/
   ├─ backups/
   └─ logs/
```

实际路径应通过 Tauri 的应用数据目录 API 获取，不要硬编码用户目录。

### 6.2 文件管理原则

-   导入书籍时复制到 `library/books/`。
-   数据库只保存相对于资料库根目录的路径。
-   不将绝对路径作为业务实体的唯一标识。
-   删除书籍时先执行业务校验，再安排文件清理。
-   文件删除失败应记录待清理任务，避免数据库已删除但文件残留且无法追踪。
-   文件复制使用临时文件，完成校验后再原子重命名到正式位置。
-   大文件导入应支持进度反馈、取消和失败清理。

### 6.3 文件去重

建议通过 SHA-256 等内容哈希识别相同文件。

-   是否跨书籍复用物理文件，由 `FileStorageService` 统一决定。
-   数据库唯一约束不能代替文件存储层的去重策略。
-   去重时需要区分"同一文件被多个书目引用"和"用户导入了两个独立书目记录"。

------------------------------------------------------------------------

## 7. 数据库设计

### 7.1 数据库原则

-   使用 SQLite。
-   所有表使用稳定主键，建议 UUID 或 ULID 字符串。
-   时间统一使用 UTC 时间戳或 ISO 8601 字符串，并在应用层统一转换。
-   对用户可见内容支持软删除的表统一使用 `deleted_at`。
-   为常用过滤字段、外键字段和排序字段建立索引。
-   所有 schema 变更通过 migration 管理。
-   数据库连接由统一的 Pool/DatabaseState 管理。

### 7.2 核心数据表

  领域      表                    用途
  --------- --------------------- --------------------------------
  系统      `app_settings`        应用设置
  系统      `schema_metadata`     数据库与数据格式版本元信息
  书库      `books`               书籍元数据
  书库      `book_files`          书籍文件及托管路径
  书库      `book_chapters`       章节目录与章节信息
  阅读      `reading_progress`    阅读进度
  阅读      `bookmarks`           书签
  阅读      `highlights`          高亮标注
  阅读      `annotations`         批注
  写作      `document_folders`    文档文件夹
  写作      `documents`           写作文档
  写作      `document_versions`   文档版本历史
  写作      `document_assets`     文档引用的图片等资源
  知识      `excerpts`            从书籍或资料中摘录的内容
  知识      `notes`               独立笔记
  知识      `knowledge_cards`     知识卡片
  知识      `tags`                标签
  知识      `entity_tags`         标签与实体关联
  知识      `relations`           实体之间的关系
  引用      `citations`           文档、摘录与来源之间的引用关系
  附件      `attachments`         通用附件元数据
  搜索      `search_history`      搜索历史
  AI 预留   `ai_conversations`    未来 AI 会话
  AI 预留   `ai_messages`         未来 AI 消息
  备份      `backup_records`      备份记录

### 7.3 关键字段建议

以下为字段设计基线，实际 migration 应按具体查询场景补充索引与约束。

#### `books`

-   `id`
-   `title`
-   `subtitle`
-   `authors_json`
-   `publisher`
-   `published_at`
-   `language`
-   `description`
-   `cover_path`
-   `source_format`
-   `file_id`
-   `created_at`
-   `updated_at`
-   `deleted_at`

#### `book_files`

-   `id`
-   `book_id`
-   `relative_path`
-   `original_filename`
-   `file_format`
-   `mime_type`
-   `file_size`
-   `file_hash`
-   `imported_at`

建议对 `(file_hash, book_id)`
建立唯一约束；跨书籍物理文件去重由文件存储服务决定。

#### `reading_progress`

-   `id`
-   `book_id`
-   `locator_json`
-   `progress_percent`
-   `last_read_at`
-   `updated_at`

`locator_json` 用于保存不同阅读格式的定位信息。EPUB 与 PDF
的定位结构不同，不应强行使用同一种坐标字段。

#### `documents`

-   `id`
-   `folder_id`
-   `title`
-   `content_json`
-   `content_text`
-   `word_count`
-   `created_at`
-   `updated_at`
-   `deleted_at`

TipTap 内容建议使用合法的空文档结构作为默认值：

``` json
{
  "type": "doc",
  "content": []
}
```

不要用 `{}` 作为默认 TipTap 文档内容。

#### `document_versions`

-   `id`
-   `document_id`
-   `version_number`
-   `content_json`
-   `content_text`
-   `created_at`
-   `change_summary`

#### `excerpts`

-   `id`
-   `book_id`
-   `chapter_id`
-   `source_locator_json`
-   `content`
-   `note`
-   `created_at`
-   `updated_at`
-   `deleted_at`

#### `highlights`

-   `id`
-   `book_id`
-   `locator_json`
-   `selected_text`
-   `color`
-   `created_at`
-   `updated_at`
-   `deleted_at`

#### `annotations`

-   `id`
-   `highlight_id`
-   `book_id`
-   `content`
-   `created_at`
-   `updated_at`
-   `deleted_at`

### 7.4 多态关系表的完整性

`entity_tags`、`relations`、`citations` 等表可能关联多种实体类型。SQLite
普通外键无法校验多态目标是否真实存在。

V1 建议：

1.  将关联目标的 `entity_type` 和 `entity_id` 作为明确字段。
2.  在 application service 中验证目标实体存在。
3.  删除实体时统一清理或标记关联记录。
4.  对关联创建、删除流程编写集成测试。

若后续多态关系规模变大，可引入统一实体注册表，但不建议为 V1 过度复杂化。

### 7.5 SQLite 连接配置

以下配置应在数据库连接初始化或连接池连接钩子中落实：

-   `PRAGMA foreign_keys = ON`：必须对每个连接启用，不能只在 migration
    中执行一次。
-   `PRAGMA journal_mode = WAL`：启用 WAL，改善读写并发体验。
-   设置合理的 `busy_timeout`。
-   根据数据安全与性能要求设置 `synchronous`。
-   数据库连接池应限制连接数，避免不必要的并发写入。
-   备份时使用 SQLite 支持的安全备份方式，不能在 WAL
    状态下只复制主数据库文件就假设备份完整。

### 7.6 全文搜索与中文分词

SQLite FTS5 可以承担本地全文索引，但 `unicode61`
并不提供适合中文的完整分词能力。

V1 可评估以下方案：

-   中文二元/多元 n-gram 索引。
-   自定义 tokenizer。
-   由应用层进行中文切词，再写入搜索字段。
-   结构化字段检索与全文索引组合。

建议先实现标题、作者、标签和正文的基础搜索，再通过中文测试语料评估召回率与性能。

### 7.7 FTS 索引一致性

-   插入时同步写入 FTS。
-   更新时先删除旧索引，再按新内容和软删除状态决定是否重新插入。
-   软删除时从 FTS 移除。
-   恢复时重新加入 FTS。
-   migration 或修复工具应支持重建全文索引。
-   对触发器与软删除流程编写测试。

------------------------------------------------------------------------

## 8. 后端模块与服务设计

### 8.1 核心服务

  服务                       职责
  -------------------------- ------------------------------------
  `BookService`              书籍导入、元数据、列表、删除
  `BookImportService`        文件校验、解析、复制、导入事务编排
  `ReaderService`            阅读进度、定位、最近阅读
  `BookmarkService`          书签 CRUD
  `AnnotationService`        高亮、批注管理
  `ExcerptService`           摘录创建、编辑与来源定位
  `DocumentService`          文档 CRUD、内容保存
  `DocumentVersionService`   文档版本快照
  `NoteService`              笔记管理
  `KnowledgeService`         知识卡片与关系
  `TagService`               标签与实体关联
  `CitationService`          引用来源与引用关系
  `SearchService`            统一搜索
  `FileStorageService`       文件复制、校验、移动和清理
  `BackupService`            备份、校验、恢复
  `SettingsService`          应用设置

### 8.2 服务设计规则

-   一个方法只完成一个明确动作。
-   不要把文件复制、数据库写入、元数据解析、封面生成全部写在一个超长函数里。
-   复杂业务由 application service 编排多个小服务。
-   外部输入先校验，再进入领域逻辑。
-   数据库事务应尽量短，避免在事务中执行长时间文件 IO。
-   文件系统与数据库操作之间采用临时状态、补偿动作或待处理任务机制。

### 8.3 书籍导入流程

``` text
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

-   复制失败：清理临时文件。
-   数据库写入失败：回滚事务并清理临时文件。
-   正式移动失败：保留可恢复状态并记录错误。
-   封面生成失败：不应导致书籍导入整体失败，可在后台重试。

### 8.4 文档自动保存流程

1.  编辑器内容变化时更新前端临时状态。
2.  通过 debounce 降低保存频率。
3.  保存请求携带文档 ID 与版本/更新时间信息。
4.  后端检查版本，避免旧请求覆盖新内容。
5.  保存成功后更新本地保存状态。
6.  保存失败时保留前端未保存内容并提示用户。
7.  文档关闭或应用退出时执行一次受控的最终保存。

必须处理快速连续输入导致的请求乱序问题。可使用前端串行队列、请求序号或乐观锁版本号。

------------------------------------------------------------------------

## 9. Tauri Commands / IPC API 规划

### 9.1 命令分组

#### 系统

-   `system_get_app_info`
-   `system_get_storage_info`
-   `system_open_path`
-   `system_get_capabilities`

#### 书籍

-   `books_import`
-   `books_list`
-   `books_get`
-   `books_update`
-   `books_delete`
-   `books_get_chapters`

#### 阅读

-   `reader_get_progress`
-   `reader_save_progress`
-   `reader_get_recent`
-   `reader_update_last_read`

#### 书签与标注

-   `bookmarks_create`
-   `bookmarks_list`
-   `bookmarks_update`
-   `bookmarks_delete`
-   `highlights_create`
-   `highlights_list`
-   `highlights_update`
-   `highlights_delete`
-   `annotations_create`
-   `annotations_update`
-   `annotations_delete`

#### 写作

-   `documents_create`
-   `documents_list`
-   `documents_get`
-   `documents_update`
-   `documents_delete`
-   `documents_move`
-   `documents_create_version`
-   `documents_list_versions`
-   `documents_restore_version`

#### 知识整理

-   `excerpts_create`
-   `excerpts_list`
-   `excerpts_update`
-   `excerpts_delete`
-   `notes_create`
-   `notes_list`
-   `notes_update`
-   `notes_delete`
-   `knowledge_cards_create`
-   `knowledge_cards_update`
-   `tags_list`
-   `tags_create`
-   `tags_update`
-   `tags_delete`

#### 引用与搜索

-   `citations_create`
-   `citations_list`
-   `search_all`
-   `search_history_list`
-   `search_history_clear`

#### 备份

-   `backup_create`
-   `backup_list`
-   `backup_verify`
-   `backup_restore`

### 9.2 IPC 设计规范

-   命令使用稳定、可读的 snake_case 名称。
-   请求和响应结构使用 DTO，不直接暴露数据库实体。
-   所有列表接口支持分页或限制返回数量。
-   错误结构保持统一，例如 `code`、`message`、`details`。
-   不向前端返回任意内部文件系统路径，除非该接口确实需要且经过权限控制。
-   可能耗时的操作应支持进度事件或任务 ID。
-   命令参数应进行边界校验，包括字符串长度、文件大小和 ID 格式。

### 9.3 统一错误结构示例

``` json
{
  "code": "BOOK_IMPORT_FAILED",
  "message": "书籍导入失败",
  "details": {
    "reason": "UNSUPPORTED_FORMAT"
  }
}
```

------------------------------------------------------------------------

## 10. 前端模块设计

### 10.1 页面结构建议

``` text
AppShell
├─ Sidebar
│  ├─ Library
│  ├─ Recent
│  ├─ Highlights
│  ├─ Excerpts
│  ├─ Notes
│  ├─ Documents
│  └─ Settings
├─ Topbar
│  ├─ Breadcrumb
│  ├─ GlobalSearch
│  └─ WindowControls
└─ MainView
   ├─ LibraryPage
   ├─ ReaderPage
   ├─ WriterPage
   ├─ KnowledgePage
   ├─ SearchPage
   └─ SettingsPage
```

最终导航名称与视觉层级可在 UI 设计阶段调整，以上是功能结构建议。

### 10.2 Pinia Store 划分

-   `useAppStore`：应用初始化、全局状态。
-   `useLibraryStore`：书库列表、筛选与选择状态。
-   `useReaderStore`：当前书籍、阅读进度、阅读偏好。
-   `useWriterStore`：当前文档、保存状态、编辑器状态。
-   `useKnowledgeStore`：摘录、笔记、标签。
-   `useSearchStore`：搜索条件、结果和历史。
-   `useSettingsStore`：设置数据。

Store 只负责状态和状态动作，不应成为业务逻辑的大杂烩。复杂业务调用对应
service。

### 10.3 前端 IPC 封装

``` ts
// services/ipc/invoke.ts
import { invoke } from '@tauri-apps/api/core'

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(command, args)
}
```

``` ts
// services/ipc/commands.ts
export const Commands = {
  booksImport: 'books_import',
  booksList: 'books_list',
  documentsCreate: 'documents_create',
  documentsUpdate: 'documents_update',
  searchAll: 'search_all',
} as const
```

各业务模块应进一步封装自己的 service，页面不直接拼接命令字符串。

### 10.4 TypeScript 类型示例

``` ts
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
  | {
      type: 'epub'
      cfi: string
      href?: string
    }
  | {
      type: 'pdf'
      page: number
      x?: number
      y?: number
    }
  | {
      type: 'text'
      offset: number
    }

export interface Document {
  id: string
  title: string
  contentJson: Record<string, unknown>
  contentText: string
  updatedAt: string
}
```

前后端字段命名应通过明确的序列化规则统一，例如 Rust 使用
snake_case、TypeScript 使用 camelCase，并在 IPC 边界转换。

### 10.5 自动保存 Composable

`useAutoSave` 建议提供：

-   `content`：当前内容。
-   `isDirty`：是否存在未保存修改。
-   `isSaving`：是否正在保存。
-   `lastSavedAt`：最近一次成功保存时间。
-   `saveError`：最近一次保存错误。
-   `saveNow()`：立即保存。
-   `markClean()`：确认当前内容已保存。

实现必须处理 debounce、连续请求、组件卸载、窗口关闭和保存失败等情况。

------------------------------------------------------------------------

## 11. 阅读器设计要点

### 11.1 EPUB

-   通过 epub.js 加载 EPUB。
-   保存 CFI 或等价稳定定位信息。
-   记录章节 href、阅读进度和视图偏好。
-   处理目录、分页、字体大小、行距、主题和高亮。
-   EPUB 文件可能存在异常结构，需要错误隔离和导入校验。

### 11.2 PDF

-   使用 PDF.js。
-   阅读进度以页码为基础。
-   选区批注需要保存页面索引与页面坐标/文本定位信息。
-   PDF 页面缩放和滚动位置应与阅读进度分开管理。
-   批注定位需要考虑页面缩放和旋转。

### 11.3 TXT / Markdown

-   支持基础文本读取。
-   Markdown 阅读应支持常见标题、列表、引用、代码块和链接。
-   大文件应避免一次性执行昂贵的全文渲染。
-   对编码进行检测或提供编码错误提示。

### 11.4 阅读定位抽象

不同格式使用不同定位结构，通过统一 `ReaderLocator` 类型封装：

-   EPUB：CFI、章节 href。
-   PDF：页码、坐标、选区文本。
-   TXT/Markdown：字符偏移或段落锚点。

不要将 EPUB CFI、PDF 页码和文本偏移压缩为一个含义不清的 `position`
数值。

------------------------------------------------------------------------

## 12. 写作与知识整理设计

### 12.1 富文本编辑器

TipTap 作为主要编辑器，V1 建议支持：

-   标题层级。
-   段落与文本格式。
-   有序/无序列表。
-   引用块。
-   代码块。
-   链接。
-   图片。
-   分割线。
-   撤销与重做。
-   自动保存。
-   Markdown 导入与导出。

编辑器扩展应按功能拆分，避免在单个组件中维护所有扩展和业务逻辑。

### 12.2 Markdown 兼容策略

-   内部主要保存 TipTap JSON。
-   导入 Markdown 时转换为 TipTap JSON。
-   导出 Markdown 时将 TipTap JSON 转换为 Markdown。
-   对无法无损转换的格式明确提示或保留扩展数据。
-   不应同时让 Markdown 源码和富文本 JSON 成为两个互相独立的"真相来源"。

### 12.3 摘录与笔记

摘录应保留来源信息：

-   来源书籍或文档。
-   章节或页码。
-   原文定位信息。
-   摘录文本。
-   用户补充说明。
-   创建时间与标签。

笔记可以独立存在，也可以关联书籍、摘录、文档和知识卡片。

### 12.4 引用

引用至少需要区分：

-   来源实体。
-   被引用实体。
-   引用类型。
-   引用文本或定位信息。
-   创建时间。

后续可扩展标准书目格式导入与导出，但 V1 优先确保来源可追溯。

------------------------------------------------------------------------

## 13. 搜索设计

### 13.1 搜索范围

-   书籍标题、作者、出版社和描述。
-   文档标题与正文。
-   笔记标题与正文。
-   摘录文本。
-   标签。
-   书签与批注。

### 13.2 搜索结果

建议统一结果结构：

``` ts
export interface SearchResult {
  id: string
  entityType: 'book' | 'document' | 'note' | 'excerpt' | 'highlight'
  title: string
  snippet?: string
  matchedField?: string
  updatedAt: string
  route: string
}
```

### 13.3 搜索体验

-   全局搜索支持键盘快捷键。
-   输入时可做轻量防抖。
-   结果按类型分组。
-   支持打开结果所在书籍、文档或笔记。
-   搜索高亮与摘要生成应避免破坏原始内容。
-   中文搜索必须使用真实中文测试样本验证。

------------------------------------------------------------------------

## 14. 备份与恢复

### 14.1 备份内容

-   SQLite 数据库。
-   托管书籍文件。
-   附件。
-   封面等需要持久化的资源。
-   必要的应用配置。

缓存文件通常可以重建，不必默认纳入备份。

### 14.2 备份原则

-   备份应生成清单文件，记录应用版本、数据库版本、文件列表、大小和哈希。
-   备份完成后执行完整性校验。
-   不应在数据库仍有未完成写入时简单复制单个 SQLite 主文件。
-   可使用 SQLite Backup API，或在受控流程中完成一致性备份。
-   备份文件应采用临时目录写入，成功后再改名为正式备份。
-   恢复前先校验备份，恢复失败时保留原资料库。

### 14.3 恢复流程

1.  用户选择备份。
2.  校验备份清单和文件哈希。
3.  检查备份版本与当前应用兼容性。
4.  创建当前资料库的安全副本。
5.  在临时目录恢复数据库与文件。
6.  执行数据库迁移或兼容性检查。
7.  校验关键文件存在。
8.  切换资料库。
9.  失败时回滚到原资料库。

------------------------------------------------------------------------

## 15. 安全、可靠性与性能

### 15.1 安全

-   Tauri capability 只开放必要权限。
-   不允许前端任意读取整个磁盘。
-   IPC 命令校验路径、文件大小和参数。
-   防止路径穿越，所有托管文件路径必须规范化并限制在资料库目录内。
-   外部链接使用安全的打开策略。
-   导入文件按不可信输入处理，不执行文件内脚本。
-   不把用户文档内容写入不必要的日志。

### 15.2 可靠性

-   所有重要写入使用事务。
-   自动保存失败不能静默丢弃内容。
-   导入、删除和恢复提供失败补偿。
-   数据库迁移前进行备份或具备可恢复策略。
-   关键服务编写单元测试与集成测试。

### 15.3 性能

-   书库列表使用分页或虚拟滚动。
-   大文件解析采用后台任务。
-   封面和缩略图异步生成并缓存。
-   搜索索引增量更新。
-   编辑器保存使用 debounce 与请求串行/版本控制。
-   避免在 Vue 响应式系统中长期保存超大 PDF 页面对象或完整 EPUB 资源树。

------------------------------------------------------------------------

## 16. 测试策略

### 16.1 前端

-   组件测试：列表、搜索框、编辑器工具栏、阅读控制。
-   Store 测试：加载、筛选、保存状态。
-   Service 测试：IPC 参数和响应转换。
-   自动保存测试：防抖、请求乱序、失败重试。

### 16.2 Rust 后端

-   Domain 单元测试。
-   Repository 集成测试。
-   文件存储测试。
-   导入流程测试。
-   数据库 migration 测试。
-   备份与恢复测试。

### 16.3 端到端验收

至少覆盖：

1.  首次启动并创建资料库。
2.  导入 EPUB、PDF、TXT、Markdown。
3.  关闭并重新打开应用，书籍仍存在。
4.  阅读并保存进度。
5.  创建书签、高亮和批注。
6.  从阅读内容创建摘录。
7.  创建、编辑和保存文档。
8.  重新打开文档，内容正确恢复。
9.  全局搜索能找到书籍、文档、摘录。
10. 创建备份并成功恢复。
11. Windows 安装包可安装、启动和卸载。

------------------------------------------------------------------------

## 17. 开发阶段与里程碑

以下是单人开发的粗略计划，实际周期取决于 UI
完成度、文件格式兼容性和测试深度。

### M0：工程初始化

-   初始化 Tauri 2 + Vue 3 + TypeScript + Vite。
-   配置 Tailwind CSS、Pinia、路由。
-   建立前后端目录结构。
-   配置 Rust 日志和统一错误处理。
-   建立 Windows 开发与打包流程。
-   配置 lint、format 和测试。

**验收：** Windows 开发环境可启动，前后端 IPC 可通信。

### M1：数据库与资料库

-   建立 SQLite 连接池。
-   配置连接级 PRAGMA。
-   编写初始 migration。
-   实现书籍与文件元数据 repository。
-   实现资料库路径管理。
-   实现书籍列表与基础 UI。

**验收：** 数据库初始化稳定，书籍元数据可持久化。

### M2：书籍导入与阅读

-   实现文件选择和导入任务。
-   实现 EPUB、PDF、TXT、Markdown 解析与阅读。
-   实现目录、进度和最近阅读。
-   实现书签。
-   加入导入错误与进度反馈。

**验收：** 能导入并阅读首批支持格式，重启后恢复进度。

### M3：标注与知识整理

-   实现高亮与批注。
-   实现摘录。
-   实现笔记与标签。
-   建立来源定位与关联关系。

**验收：** 阅读内容可以转为可追溯的摘录和笔记。

### M4：写作系统

-   集成 TipTap。
-   实现文档 CRUD 与文件夹。
-   实现自动保存与保存状态。
-   实现基础版本历史。
-   实现 Markdown 导入与导出。

**验收：** 文档可创建、编辑、保存、重新打开，内容不丢失。

### M5：搜索、备份与发布

-   实现统一搜索。
-   完善中文检索策略。
-   实现备份、校验和恢复。
-   完成端到端测试。
-   完成 Windows 安装包和发布检查。

**验收：** 核心工作流完整，备份可恢复，Windows 安装包可交付。

### 周期估算

如果由一名熟悉 Vue、Rust 和 Tauri 的开发者完成，初版可粗略按 **6
个阶段、约 18--26 个工作日**
估算。该数字仅用于排期起点，不是交付承诺；阅读器兼容性、中文搜索和备份恢复可能显著增加工作量。

------------------------------------------------------------------------

## 18. 主要技术风险与应对

  -------------------------------------------------------------------------------------------
  风险                    影响                     应对
  ----------------------- ------------------------ ------------------------------------------
  EPUB CFI 定位复杂       高亮与阅读进度可能失效   独立封装定位服务，使用多种 EPUB 样本测试

  PDF 选区定位复杂        批注无法准确回到原文     保存页码、坐标和选区文本，处理缩放与旋转

  自动保存请求乱序        旧内容覆盖新内容         串行队列、请求序号或乐观锁

  文件与数据库不一致      丢失文件或残留文件       临时文件、状态记录、补偿清理

  中文搜索效果不足        搜索结果不准确           n-gram 或中文 tokenizer，建立测试语料

  SQLite 备份不完整       恢复失败或数据损坏       使用一致性备份流程并验证哈希

  富文本与 Markdown       格式不一致               明确支持范围，保留扩展数据
  转换损失                                         

  大文件造成卡顿          阅读和导入体验差         后台任务、分页、缓存和虚拟化

  多态关系失去完整性      孤立关联数据             service 层校验与删除清理测试
  -------------------------------------------------------------------------------------------

------------------------------------------------------------------------

## 19. V1 验收标准

V1 发布前必须满足：

-   [ ] Windows 可正常安装、启动和卸载。
-   [ ] 首次启动可初始化本地资料库。
-   [ ] 可导入 EPUB、PDF、TXT、Markdown 文件。
-   [ ] 导入后的书籍由应用资料库托管。
-   [ ] 书籍列表、元数据和封面正常显示。
-   [ ] 阅读进度可保存并恢复。
-   [ ] 书签、高亮、批注可创建、编辑和删除。
-   [ ] 可将阅读内容保存为摘录。
-   [ ] 可创建、编辑、保存和删除文档。
-   [ ] TipTap 富文本内容能正确持久化。
-   [ ] 自动保存不会因请求乱序覆盖新内容。
-   [ ] Markdown 可导入和导出。
-   [ ] 笔记、标签和引用关系可正常使用。
-   [ ] 统一搜索可查找主要内容类型。
-   [ ] 中文搜索经过真实样本验证。
-   [ ] 备份文件可校验并成功恢复。
-   [ ] 数据库 migration 可在新安装和升级场景中执行。
-   [ ] 文件系统异常不会静默破坏数据库记录。
-   [ ] 核心服务和关键流程具有自动化测试。

------------------------------------------------------------------------

## 20. 开发规范与 AI 编程协作约定

### 20.1 代码组织

-   按业务模块拆分，不按文件类型无限堆积。
-   一个函数只做一件事。
-   一个组件只承担明确的 UI 职责。
-   业务流程放在 application service。
-   数据库访问放在 repository。
-   文件系统操作放在 storage service。
-   复杂逻辑必须有测试。

### 20.2 命名

-   Rust 类型与函数遵循 Rust 命名惯例。
-   IPC 命令使用 `snake_case`。
-   TypeScript 变量和函数使用 `camelCase`。
-   Vue 组件使用 PascalCase。
-   数据库表和字段使用 `snake_case`。
-   ID 字段统一命名为 `id`，外键使用 `<entity>_id`。

### 20.3 变更要求

每次新增功能应同步检查：

1.  是否需要新增或修改数据库 migration。
2.  是否需要更新 Rust domain 类型。
3.  是否需要更新 repository。
4.  是否需要更新 application service。
5.  是否需要更新 Tauri command 和 DTO。
6.  是否需要更新 TypeScript 类型与前端 service。
7.  是否需要更新 Store、页面和组件。
8.  是否需要补充测试与文档。

### 20.4 AI 编程助手执行约束

向 AI 编程助手交付任务时，应要求它：

-   先阅读现有目录和相关模块，再修改代码。
-   不擅自改变已确认的架构决策。
-   不一次性生成不可维护的巨型文件。
-   不把 SQL、文件 IO 和业务编排全部写进 Tauri command。
-   不用伪代码冒充已经实现的功能。
-   每完成一个模块，运行格式化、类型检查和相关测试。
-   对无法确认的 API 或依赖版本先核实，不虚构方法名。
-   每次提交说明修改文件、行为变化、测试结果和遗留问题。
-   新增数据库字段必须通过 migration，不直接修改旧 migration。
-   不将用户资料或文档内容写入调试日志。

------------------------------------------------------------------------

## 21. 推荐实施顺序

建议按以下顺序推进，不要一开始同时铺开所有功能：

1.  **工程骨架**：Tauri 2、Vue 3、TypeScript、基础 UI、IPC。
2.  **本地资料库**：SQLite、migration、路径管理、文件存储。
3.  **书籍导入**：先打通一个完整导入流程，再扩展格式。
4.  **阅读器**：EPUB 与 PDF 分别实现，抽象统一定位接口。
5.  **阅读标注**：进度、书签、高亮、批注、摘录。
6.  **写作系统**：TipTap、文档持久化、自动保存。
7.  **知识整理**：笔记、标签、引用与关系。
8.  **搜索**：结构化搜索与中文全文检索。
9.  **备份恢复**：在数据模型稳定后实现。
10. **发布打磨**：性能、错误处理、Windows 安装与升级。

------------------------------------------------------------------------

## 22. 最终架构结论

本项目采用 **Tauri 2 + Vue 3 + TypeScript + Rust + SQLite** 作为 V1
技术基础是合适的。

核心原则是：

-   前端负责交互，Rust 负责核心业务与本地资源管理。
-   阅读、写作和知识整理共享同一套本地资料库。
-   书籍和附件由应用托管，数据库保存相对路径与元数据。
-   TipTap JSON 是富文本内容的主要存储格式，Markdown 提供兼容能力。
-   SQLite 负责本地结构化数据，FTS5
    负责搜索索引，并针对中文分词单独设计。
-   所有业务通过清晰的 service/repository 边界组织。
-   V1 聚焦单机、可靠、可恢复的完整工作流；同步和 AI 能力只预留扩展点。

**最重要的交付标准不是功能数量，而是阅读、摘录、整理、写作、搜索和备份这条本地工作流稳定、连贯且可恢复。**
