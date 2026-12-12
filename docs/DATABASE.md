# 数据库设计

> 状态：V1.0 基线
> 读者：后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)、[STORAGE.md](STORAGE.md)
> 下游：[SEARCH.md](SEARCH.md)、[BACKUP.md](BACKUP.md)

## 1. 数据库原则

- 使用 SQLite。
- 所有表使用稳定主键，建议 UUID 或 ULID 字符串。
- 时间统一使用 UTC 时间戳或 ISO 8601 字符串，并在应用层统一转换。
- 对用户可见内容支持软删除的表统一使用 `deleted_at`。
- 为常用过滤字段、外键字段和排序字段建立索引。
- 所有 schema 变更通过 migration 管理。
- 数据库连接由统一的 Pool / DatabaseState 管理。

## 2. 核心数据表

| 领域 | 表 | 用途 |
|---|---|---|
| 系统 | `app_settings` | 应用设置（键值 JSON；前端 `ui.` 白名单键，背景图全局 `reader.background`、按书覆盖 `reader.background.book.<bookId>`，应用整体背景图 `ui.appearance.background`） |
| 系统 | `schema_metadata` | 数据库与数据格式版本元信息 |
| 书库 | `books` | 书籍元数据；`group_id` 关联自定义分组，未分组为 `NULL` |
| 书库 | `book_groups` | 书库自定义分组（名称、排序、时间） |
| 书库 | `book_files` | 书籍文件及托管路径 |
| 书库 | `book_chapters` | 章节目录与章节信息 |
| 阅读 | `reading_progress` | 阅读进度 |
| 阅读 | `reading_sessions` | 阅读时长会话 |
| 阅读 | `reading_goals` | 日 / 周 / 月阅读目标 |
| 阅读 | `bookmarks` | 书签 |
| 阅读 | `highlights` | 高亮标注 |
| 阅读 | `annotations` | 批注 |
| 阅读 | `term_highlights` | 内容上色术语组 |
| 阅读 | `content_color_settings` | 内容上色总开关与分类开关 |
| 写作 | `document_folders` | 文档文件夹 |
| 写作 | `documents` | 写作文档 |
| 写作 | `writing_sessions` | 码字时长与新增字数会话 |
| 写作 | `memos` | 独立备忘录 |
| 写作 | `writer_character_groups` | 作品内角色分组 |
| 写作 | `writer_characters` | 作品内角色（名称、简介、属性、标签） |
| 写作 | `character_appearances` | 角色 × 章节出场统计（扫描结果） |
| 写作 | `character_relations` | 角色关系（无向，按角色对去重） |
| 写作 | `writer_foreshadows` | 作品内伏笔（状态、埋下 / 回收位置锚点） |
| 写作 | `document_versions` | 文档版本历史 |
| 写作 | `document_assets` | 文档引用的图片等资源 |
| 知识 | `excerpts` | 从书籍或资料中摘录的内容 |
| 知识 | `notes` | 独立笔记 |
| 阅读 | `reader_notes` | 锚定原文的阅读笔记 |
| 知识 | `knowledge_cards` | 知识卡片 |
| 知识 | `tags` | 标签 |
| 知识 | `entity_tags` | 标签与实体关联 |
| 知识 | `relations` | 实体之间的关系 |
| 引用 | `citations` | 文档、摘录与来源之间的引用关系 |
| 附件 | `attachments` | 通用附件元数据 |
| 搜索 | `search_history` | 搜索历史 |
| 运维 | `pending_cleanup` | 文件清理等待处理任务 |
| AI 预留 | — | V1 不建表，仅保留扩展概念 |
| 备份 | `backup_records` | 备份记录 |

## 3. 关键字段

### `books`

`id`、`title`、`subtitle`、`authors_json`、`publisher`、`published_at`、`language`、`description`、`cover_path`、`source_format`、`is_favorite`、`created_at`、`updated_at`、`deleted_at`

书籍文件通过 `book_files.book_id` 关联，不在 `books` 上保存 `file_id`。

### `book_files`

`id`、`book_id`、`relative_path`、`original_filename`、`file_format`、`mime_type`、`file_size`、`file_hash`、`imported_at`

建议对 `(file_hash, book_id)` 建立唯一约束；跨书籍物理文件去重由文件存储服务决定。

### `reading_progress`

`id`、`book_id`、`locator_json`、`progress_percent`、`last_read_at`、`updated_at`

`locator_json` 用于保存不同阅读格式的定位信息。EPUB 与 PDF 的定位结构不同，不应强行使用同一种坐标字段。

### `reading_sessions`

`id`、`book_id`、`started_at`、`ended_at`、`duration_seconds`、`characters_read`、`pages_read`、`created_at`

阅读器按可见窗口累计时长，每 2 分钟或离开阅读器时写入一条会话。`duration_seconds` 只统计可见时间，隐藏窗口不计时；`characters_read` / `pages_read` 用于阅读速度与页数统计，TXT / PDF 按可见段落或翻页估算。统计按本地日期聚合，不修改 `reading_progress`。

### `reading_goals`

`period`、`target_seconds`、`updated_at`

`period` 只允许 `day` / `week` / `month`，`target_seconds` 为 0 表示未设置。目标只影响统计页进度展示，不阻断阅读。

### `writing_sessions`

`id`、`document_id`、`work_id`、`started_at`、`ended_at`、`duration_seconds`、`characters_written`、`created_at`

写作页按实际输入累计时长与新增字数，每 60 秒或离开写作页时写入一条会话。`duration_seconds` 只统计可见窗口内的输入时间，隐藏窗口与超过 2 分钟的空档不计入；`characters_written` 为两次上报之间的净新增字数，删除内容不产生负数字数。`document_id` / `work_id` 用于按作品聚合，文档软删除后历史会话仍保留。

### `term_highlights`
`id`、`book_id`、`color`、`terms_json`、`created_at`、`updated_at`

内容上色的术语组。`book_id` 为空表示全局，否则只作用于对应书籍；`color` 只允许 10 个预设键（cinnabar / amber / olive / jade / teal / azure / indigo / plum / gold / rose），前端映射到语义 token。`terms_json` 保存去重后的术语数组。上色只改变渲染颜色，不修改原文。

### `content_color_settings`

`id`（固定 `default`）、`enabled`、`quote`、`bracket`、`punctuation`、`number`、`english`、`marker`、`quote_color`、`bracket_color`、`punctuation_color`、`number_color`、`english_color`、`marker_color`、`updated_at`

内容上色总开关、6 个语义分类开关与分类颜色。关闭总开关后不绘制任何上色；分类关闭时对应 token 回退为正文色；分类颜色只保存颜色键。

### `documents`

`id`、`work_id`、`folder_id`、`title`、`content_json`、`content_text`、`word_count`、`revision`、`sort_order`、`created_at`、`updated_at`、`deleted_at`、`outline_kind`

`work_id` 指向 `writer_works`；章节与卷必须属于同一作品。旧数据在 `0010_writer_works.sql` 中归入默认作品「我的作品」。

`outline_kind` 由 `0025_outline_documents.sql` 增加，取值 `work / volume / chapter / idea / other`，`NULL` 表示普通章节；「角色设定」不写入该列，由 `writer_characters.profile_document_id` 关联，并在大纲列表中优先显示为 `character`。章节视图、章节容量校验、全书字数与作品统计只按 `outline_kind IS NULL` 判断，角色绑定不改变章节归属；回收站按 `documents_list.scope` 分区：章节回收站只看 `outline_kind IS NULL`，大纲回收站只看 `outline_kind IS NOT NULL`，省略 `scope` 的旧调用仍返回全部文档。

`revision` 用于自动保存的乐观锁：每次成功保存递增，旧版本写入被拒绝。保存时 `content_json`、`content_text`、`word_count`、`revision`、`updated_at` 必须在同一事务内更新。

`content_text` 与 `word_count` 由服务端从 `content_json` 派生，前端不直接写入：文本节点拼接，块级节点之间换行，硬换行转 `\n`，图片取 alt 文本；字数按**非空白字符**计数，标点、数字和字母各算 1 个字，空白与换行不计。内容 JSON 上限 10 MB，派生文本上限 2,000,000 字符。

TipTap 内容使用合法的空文档结构作为默认值：

```json
{ "type": "doc", "content": [] }
```

不要用 `{}` 作为默认 TipTap 文档内容。

文档软删除只写 `deleted_at`；恢复清除 `deleted_at`；彻底删除要求文档已在回收站，并在同一事务内删除版本 / 资源行与文档行。重命名与移动只更新元数据，不递增 `revision`。

`sort_order` 是作品内章节稳定排序：`documents_list` 在 `status = active` 时按 `sort_order ASC, created_at ASC, id ASC` 返回，不再按 `updated_at` 排序；回收站仍按 `deleted_at DESC`。新章节创建时追加到当前作品末尾（`MAX(sort_order) + 1`），不依赖客户端传顺序。`documents_reorder` 只重排传入章节：这些章节占用它们原有的排序槽位，未传入的章节（例如其他文件夹或已删除章节）相对位置不变；传入空列表、重复 ID 或不属于当前作品的 ID 会被拒绝。`documents_tree` 使用同一排序，但只读取轻量字段，不读取 `content_text`，用于长作品目录与整本导出。`0014_document_sort_order.sql` 增加该字段并按 `created_at` 回填旧数据；作品导出使用同一 `sort_order` 顺序。

### `memos`

`id`、`title`、`content_json`、`content_text`、`word_count`、`revision`、`created_at`、`updated_at`、`deleted_at`

独立于作品与章节的短文本记录，不参与作品字数、章节目录与全书统计。`content_json`、`content_text`、`word_count` 的派生规则与 `documents` 一致；`revision` 用于自动保存的乐观锁，重命名与软删除不递增 `revision`。列表按 `updated_at DESC` 分页返回并附总数，`query` 同时匹配标题与正文。软删除只写 `deleted_at`；彻底删除要求记录已在回收站。V1 备忘录不分组；已接入全局 FTS（`search_memos`），页面内列表过滤仍由应用层 `LIKE` 完成。

### `writer_character_groups`

`id`、`work_id`、`name`、`sort_order`、`created_at`、`updated_at`

- 作品内独立分组表，`(work_id, name COLLATE NOCASE)` 唯一。
- 删除分组是「解散」语义：同一事务内先把组内角色 `group_id` 置空，再删除分组，不级联删除角色。
- 分组排序通过 `character_groups_reorder` 整体提交，必须与当前分组集合一致。

### `writer_characters`

`id`、`work_id`、`group_id`、`name`、`tagline`、`aliases_json`、`aliases_text`、`intro_json`、`intro_text`、`attributes_json`、`profile_document_id`、`color`、`sort_order`、`revision`、`created_at`、`updated_at`、`deleted_at`

- `group_id` 为 `NULL` 表示未分组；`ON DELETE SET NULL` 是兜底，正常解散分组走应用层事务。
- `tagline` 为 200 字符以内的一句话简介，独立于富文本简介。
- 别名存 JSON 数组 `[{ name, recognize }]`，`recognize` 控制是否参与正文高亮与出场扫描；`aliases_text` 是空格连接的派生检索文本。`0021_character_profile.sql` 会把旧的字符串数组转换为对象数组，存量别名默认参与识别。
- 简介存 TipTap JSON（`intro_json`）与派生的 `intro_text`，规则与 `documents` 一致；`intro_text` 前 120 个字符用于列表预览。
- `attributes_json` 为有序自定义属性数组 `[{ key, value }]`；`profile_document_id` 绑定同作品章节作为角色设定大纲，章节删除时置空；`color` 为正文高亮色 `#RRGGBB`，空串表示使用主题默认色。
- `revision` 用于编辑乐观锁；排序、软删除与恢复不递增 `revision`。恢复时追加到当前分组末尾。
- 标签通过 `entity_tags`（`entity_type = 'character'`）关联，彻底删除时同一事务内清理关联。
- 已接入全局 FTS（`search_characters`：名称、别名、简介）。

### `character_appearances`

`character_id`、`document_id`、`work_id`、`occurrence_count`、`first_offset`、`updated_at`

- 主键 `(character_id, document_id)`；重新扫描整部作品时先按 `work_id` 清空再写入，避免章节删除后残留。
- `occurrence_count` 为名称与「参与识别」别名在该章节正文中的非重叠命中次数；`first_offset` 为首个命中的字符偏移。
- `work_id` 冗余存储用于整作品覆盖与统计；角色、章节、作品删除时级联清理。

### `character_relations`

`id`、`work_id`、`from_character_id`、`to_character_id`、`from_label`、`to_label`、`description`、`sort_order`、`created_at`、`updated_at`

- 无向关系：写入前按角色 ID 规范排序（`from < to`），唯一索引 `(work_id, from_character_id, to_character_id)` 保证同一对角色只有一条关系；排序交换角色时同步交换两个称谓。
- 称谓带方向：`from_label` 是 from 对 to 的称呼，`to_label` 是 to 对 from 的称呼；两者至少填一个，`to_label` 可为空。
- 不复用通用 `relations` 表，避免关系图布局与描述字段污染横切关联表；角色、作品删除时级联清理。
- `CHECK (from_character_id <> to_character_id)` 禁止自反关系；应用层另外校验角色归属同一作品。

### `writer_foreshadows`

`id`、`work_id`、`title`、`description`、`status`、`planted_locator_json`、`recovered_locator_json`、`sort_order`、`revision`、`created_at`、`updated_at`、`deleted_at`

- 作品内独立伏笔表，不复用 `notes` / `documents`；`status` 限定 `unplanted` / `planted` / `recovered`。
- `planted_locator_json` / `recovered_locator_json` 存正文位置锚点 `{ documentId, documentTitle, from, to, text }`，可空；写入前由应用层校验文档存在且属于同一作品，`from` / `to` 为 ProseMirror 文档位置，不保证与纯文本偏移一致。
- `sort_order` 在作品内递增；恢复时追加到末尾。`revision` 用于编辑乐观锁，排序、软删除与恢复不递增。
- 软删除写 `deleted_at` 并进入统一回收站；彻底删除要求记录已在回收站。作品删除时级联清理。

### `document_versions`

`id`、`document_id`、`version_number`、`content_json`、`content_text`、`created_at`、`change_summary`

- 版本号从 1 开始，按 `MAX(version_number) + 1` 生成；`UNIQUE(document_id, version_number)` 兜底。
- `change_summary = NULL` 表示自动快照；非空表示初始版本、手动快照或恢复版本。手动快照必须写入非空 summary。
- 初始版本：`'初始版本'`；手动快照默认 `'手动快照'`；恢复版本 `'恢复自版本 N'`。
- 自动快照：保存成功后，距最近自动快照 ≥ 10 分钟且内容与最近版本不同时写入。
- 保留：自动版本最近 20 个；非自动版本合计最近 50 个。
- 恢复版本时生成新版本，不覆盖历史。
- 保存正文与自动快照不在同一事务：正文保存优先提交，自动快照 best-effort；手动快照与恢复版本各自使用独立事务，恢复时文档更新与版本插入必须同一事务。

### `document_assets`

`id`、`document_id`、`relative_path`、`mime_type`、`created_at`

- 图片写入 `library/attachments/<sha256>.<ext>`，元数据写入本表。
- 同一文档同一路径只保留一行。
- 软删除文档时保留资源；彻底删除时删除数据库行，并按 `relative_path` 做引用计数，只有没有其他文档引用时才删除物理文件。
- 文件删除失败不能只删数据库记录，必须写入 `pending_cleanup`。
- 每次保存不立即回收图片，避免撤销或恢复旧版本后出现坏图。

### `document_folders`

`id`、`work_id`、`parent_id`、`name`、`order_index`、`created_at`、`updated_at`

- `work_id` 指向 `writer_works`；文件夹是作品内的卷 / 分组。
- V1 支持最多 3 层嵌套；`parent_id` 为空表示根文件夹。
- 同一作品、同一父级下名称大小写不敏感去重。
- 删除文件夹时，其子树内所有文档先移动到未分组，再删除文件夹；不依赖 `ON DELETE SET NULL` 的隐式行为。
- V1 不做拖拽排序与跨层移动，`order_index` 仅用于创建顺序。

### `writer_works`

`id`、`title`、`author`、`description`、`cover_path`、`group_id`、`order_index`、`hidden_at`、`created_at`、`updated_at`、`deleted_at`

- 码字台的作品卡片；`cover_path` 是资料库内相对路径（`covers/works/<uuid>.<ext>`）。
- 章节与文件夹通过 `work_id` 归属作品；统计卷数（根文件夹）、章数与总字数时按 `work_id` 聚合。
- `group_id` 指向 `writer_work_groups`；一个作品最多属于一个分组。
- 作品软删除只写 `deleted_at`，章节与卷保留，可恢复；恢复时清除 `hidden_at`。
- 彻底删除只允许回收站中的作品：同一事务删除章节、版本、资源、卷与作品行，提交后按引用计数清理章节图片，并删除作品封面文件；文件删除失败写入 `pending_cleanup`。
- 隐藏只写 `hidden_at`，不是删除；默认列表不返回隐藏作品，码字台「显示隐藏」才展示。
- 作品与分组的 `order_index` 共享同一排序空间，码字台排序页可以混合拖拽；排序只改 `order_index`，不改 `updated_at`；新建作品 / 分组追加到混合顺序末尾。
- 标题 1–40 字，作者名 ≤ 40 字，简介 ≤ 600 字；校验在 application 层完成。

### `writer_work_groups`

`id`、`name`、`order_index`、`hidden_at`、`created_at`、`updated_at`

- 码字台的作品分组；名称 1–40 字，大小写不敏感去重。
- 解散分组时先把作品的 `group_id` 置空，再删除分组行；不依赖隐式 `ON DELETE SET NULL`。
- 分组隐藏只影响分组卡片是否默认展示，不隐藏组内作品。
- 分组没有软删除；解散即删除分组行，作品保留。

### `writer_fonts`

`id`、`name`、`relative_path`、`hash`、`format`、`size_bytes`、`created_at`

- 写作页导入字体的元数据；字体文件存放在资料库 `library/fonts/<sha256>.<ttf|otf>`，`relative_path` 唯一。
- `hash` 为文件 SHA-256，用于重复导入去重；重复文件只更新显示名称，不复制新文件。
- `format` 只允许 `ttf` / `otf`，由文件头校验，不信任扩展名；不限数量与单文件大小（复制前按磁盘可用空间校验），校验在 application 层完成。
- 删除字体时先删行，提交后删除文件；文件删除失败写入 `pending_cleanup`。
- 字体只保存在本机，不进入文档 JSON、版本、备份业务数据或跨设备同步。

### `writer_sounds`

`id`、`name`、`relative_path`、`hash`、`format`、`size_bytes`、`created_at`

- 用户导入的码字音效元数据；文件存放在资料库 `library/sounds/<sha256>.<wav|ogg|mp3>`，`relative_path` 唯一。
- `hash` 为文件 SHA-256，用于重复导入去重；重复文件只更新显示名称，不复制新文件。
- `format` 只允许 `wav` / `ogg` / `mp3`，由文件头校验，不信任扩展名；单文件 ≤ 20 MB，时长由前端解码后限制为 15 秒。
- 删除音效时先删行，提交后删除文件；文件删除失败写入 `pending_cleanup`。
- 音效文件属于用户数据，位于 `library/sounds/`，随完整备份与恢复保留；不写入文档 JSON、版本或导出内容。

### 写作事务边界

| 操作 | 事务边界 |
|---|---|
| 创建文档 | 文档 + 初始版本同一事务 |
| 保存正文 | `content_json`、`content_text`、`word_count`、`revision`、`updated_at` 同一事务 |
| 自动快照 | 正文提交后独立事务，best-effort |
| 手动快照 | 校验 revision + 插入版本同一事务 |
| 恢复版本 | 文档更新 + 插入新版本同一事务 |
| 删除文件夹 | 移动子树文档到未分组 + 删除文件夹同一事务 |
| 彻底删除文档 | 删除版本 / 资源行 / 文档行同一事务；提交后删除文件，失败写 `pending_cleanup` |

### `excerpts`

`id`、`book_id`、`chapter_id`、`source_locator_json`、`content`、`note`、`created_at`、`updated_at`、`deleted_at`

### `highlights`

`id`、`book_id`、`locator_json`、`selected_text`、`color`、`created_at`、`updated_at`、`deleted_at`

### `annotations`

`id`、`highlight_id`、`book_id`、`content`、`created_at`、`updated_at`、`deleted_at`

### `reader_notes`

`id`、`book_id`、`locator_json`、`quote`、`content`、`created_at`、`updated_at`、`deleted_at`

锚定原文的阅读笔记。`locator_json` 复用阅读定位结构，`quote` 保存选中的原文片段，`content` 是用户笔记正文；与知微独立笔记 `notes` 分开。

## 4. 多态关系表的完整性

`entity_tags`、`relations`、`citations` 等表可能关联多种实体类型。SQLite 普通外键无法校验多态目标是否真实存在。

V1 规则：

1. 将关联目标的 `entity_type` 和 `entity_id` 作为明确字段。
2. 在 application service 中验证目标实体存在。
3. 删除实体时统一清理或标记关联记录。
4. 对关联创建、删除流程编写集成测试。

多态关系规模变大时再引入统一实体注册表，V1 不提前复杂化。

当前 `citations` 只启用「笔记 → 摘录」一种关系：`source_type = 'note'`、`target_type = 'excerpt'`。保存笔记时整体替换引用，应用层校验摘录存在且未删除；删除笔记或摘录时清理对应引用。

## 5. SQLite 连接配置

以下配置在连接初始化或连接池连接钩子中落实：

- `PRAGMA foreign_keys = ON`：必须对每个连接启用，不能只在 migration 中执行一次。
- `PRAGMA journal_mode = WAL`：改善读写并发。
- 设置合理的 `busy_timeout`。
- 根据数据安全与性能要求设置 `synchronous`。
- 连接池限制连接数，避免不必要的并发写入。
- 备份使用 SQLite 支持的安全备份方式，不能在 WAL 状态下只复制主数据库文件。

## 6. 全文搜索与中文分词

已落地 `0015_search_fts.sql`、`0018_memos_fts.sql` 与 `0020_writer_characters_fts.sql`：

- FTS5 `trigram` tokenizer，支持中文子串检索（3 个字符及以上）。
- 按实体拆表：
  - `search_books`：书名、作者 JSON、简介
  - `search_chapters`：书库章节标题
  - `search_documents`：写作章节标题、`content_text`
  - `search_memos`：备忘录标题、`content_text`
  - `search_characters`：角色名称、别名、简介
  - `search_excerpts`：摘录内容、备注
  - `search_notes`：笔记标题、正文
- 1–2 个字符的查询由应用层回退到 `LIKE`，避免 trigram 无法命中。
- 搜索结果会回表连接原表，过滤 `deleted_at`，并返回可导航的 `bookId` / `workId` / `documentId`；备忘录通过 `?memo=<id>` 打开，角色通过 `?character=<id>` 打开。
- 当前不索引标签、知识卡片与阅读标注；中文切词/二元索引仍是后续优化项。

## 7. FTS 索引一致性

- 触发器在 `books`、`book_chapters`、`documents`、`memos`、`writer_characters`、`excerpts`、`notes` 插入时写入 FTS。
- 更新时先按旧 `rowid` 删除，再写入新内容。
- 软删除不删除 FTS 行，查询时回表过滤 `deleted_at`；恢复后无需重建索引。
- 硬删除由触发器移除 FTS 行。
- migration 会回填现有数据；后续如发现索引漂移，可新增重建 migration 或维护命令。
- 对 FTS 触发器、软删除过滤和 1–2 字回退已有测试。

## 8. Migration 规则

- 使用 SQLx migration，按时间顺序编号。
- 已发布的 migration 不修改，只新增。
- migration 前自动备份数据库。
- 每次 migration 提供升级测试与新装测试两条路径。
- **M4 写作结论**：`document_versions` 与 `document_assets` 字段满足版本 / 图片需求；作品层使用 `0010_writer_works.sql` 新增 `writer_works` 表与 `documents.work_id`、`document_folders.work_id`；`0011_writer_work_groups.sql` 新增 `writer_work_groups` 与 `writer_works.group_id`、`hidden_at`；`0012_word_count_characters.sql` 按非空白字符重算已有文档字数；`0013_writer_fonts.sql` 新增导入字体元数据表，字体文件存于 `library/fonts/`；`0014_document_sort_order.sql` 给 `documents` 增加 `sort_order` 并按创建时间回填，支撑章节稳定排序与手动拖拽；`0016_writing_sessions.sql` 新增码字会话表，为统计页提供写作时长与字数；`0017_memos.sql` 新增独立备忘录表；`0018_memos_fts.sql` 把备忘录接入 FTS5 并回填存量数据；`0019_writer_characters.sql` 新增角色分组与角色表，`0020_writer_characters_fts.sql` 把角色接入 FTS5 并回填存量数据，`0021_character_profile.sql` 为角色增加一句话简介、属性、设定文档绑定与高亮色并升级别名结构，`0022_character_appearances.sql` 新增角色出场统计表，`0023_character_relations.sql` 新增角色关系表，`0024_character_relation_labels.sql` 把单一关系标签升级为双向称谓并回填旧数据，`0025_outline_documents.sql` 给 `documents` 增加大纲分类字段，`0026_writer_foreshadows.sql` 新增作品伏笔表（状态与埋下 / 回收位置锚点），`0027_writer_sounds.sql` 新增用户导入音效元数据表。旧数据在 migration 内归入默认作品「我的作品」。不修改旧 migration。

## 9. 初始 migration（已落地）

- 文件：`src-tauri/migrations/0001_init.sql`
- 版本：`schema_metadata.schema_version = '1'`
- 执行时机：应用启动时 `infrastructure::database::pool::init_pool` 创建连接池后自动执行。
- 连接级 PRAGMA：`foreign_keys=ON`、`journal_mode=WAL`、`synchronous=NORMAL`、`busy_timeout=5s`。
- 已建表：`schema_metadata`、`app_settings`、`books`、`book_files`、`book_chapters`、`reading_progress`、`reading_sessions`、`reading_goals`、`bookmarks`、`highlights`、`annotations`、`term_highlights`、`content_color_settings`、`reader_notes`、`document_folders`、`documents`、`writing_sessions`、`document_versions`、`document_assets`、`excerpts`、`notes`、`knowledge_cards`、`tags`、`entity_tags`、`relations`、`citations`、`attachments`、`pending_cleanup`、`search_history`、`backup_records`。
- `document_folders`、`documents`、`document_versions`、`document_assets` 已接入 M4 写作；`knowledge_cards`、`relations` 与 `attachments` 仍为**预留表**：仅建表，当前无读写代码。`search_history` 与 `backup_records` 同样未接入写库：全局搜索（`search_all`）与备份恢复已实现，但不记录搜索历史或备份记录。
- `0002`–`0027` 为增量 migration；`0010_writer_works.sql` 新增作品层，`0011_writer_work_groups.sql` 新增作品分组与隐藏字段，`0012_word_count_characters.sql` 按非空白字符重算已有文档字数，`0013_writer_fonts.sql` 新增字体元数据表，`0014_document_sort_order.sql` 新增章节排序字段，`0015_search_fts.sql` 新增 FTS5 搜索索引与触发器，`0016_writing_sessions.sql` 新增码字会话表，`0017_memos.sql` 新增独立备忘录表，`0018_memos_fts.sql` 新增备忘录 FTS 索引与触发器，`0019_writer_characters.sql` 新增角色分组与角色表，`0020_writer_characters_fts.sql` 新增角色 FTS 索引与触发器，`0021_character_profile.sql` 扩展角色档案字段并升级别名结构，`0022_character_appearances.sql` 新增出场统计表，`0023_character_relations.sql` 新增角色关系表，`0024_character_relation_labels.sql` 升级为双向称谓，`0025_outline_documents.sql` 增加大纲分类字段并按分类承载作品 / 分卷 / 章节 / 灵感 / 其他大纲，`0026_writer_foreshadows.sql` 新增作品伏笔表，`0027_writer_sounds.sql` 新增用户导入音效表。
- 测试：`cargo test` 中的 `migrations_create_core_tables` 在内存库执行迁移并检查 `books` 与 `schema_metadata`。
- 未建：AI 会话表（V1 不实现）；FTS5 索引表已由 `0015_search_fts.sql`、`0018_memos_fts.sql` 与 `0020_writer_characters_fts.sql` 建立。

## 10. SQLx 查询模式（S1-4 结论）

V1 **保持运行时查询**：`sqlx::query` / `sqlx::query_as` + `FromRow` 结构体，不使用编译期 `query!` 宏。

理由：

- 编译期宏需要构建时提供 `DATABASE_URL` 或提交 `.sqlx` 离线缓存，增加本地与 CI 的环境耦合。
- 现有 repository 已统一使用运行时查询；切换宏是一次大范围改造，没有即时的正确性收益。
- 通过「SQL 只出现在 repository + 每个 repository 用内存库跑集成测试」控制风险，成本更低。

约定：

- SQL 只写在 `infrastructure/database/repositories/`，application 与 command 不出现 SQL。
- 参数一律用 `bind`，不拼接字符串。
- 行结构体字段与 `SELECT` 列一一对应；时间保持 ISO 8601 文本，布尔保持 0/1。
- 新增或修改 repository 必须补内存库测试，覆盖成功、空结果与约束失败。
- schema 变更只走 migration，并同时更新测试。

重新评估触发条件：出现因 SQL 与 schema 漂移导致的线上/联调错误、协作人数增加需要编译期保障，或查询数量增长到难以人工核对。
