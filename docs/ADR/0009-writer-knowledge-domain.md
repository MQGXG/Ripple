# ADR 0009：写作知识域的数据结构与分层

- 状态：部分实施（备忘录、角色与伏笔切片已落地；大纲第一期按 [ADR 0011](0011-outline-documents.md) 以文档 + 分类落地，树形结构延后；伏笔的 `type` 字段与标签关联未落地）
- 日期：2026-12-09
- 相关：[WRITER.md](../WRITER.md)、[DATABASE.md](../DATABASE.md)、[ARCHITECTURE.md](../ARCHITECTURE.md)、[ADR 0008](0008-writer-works-and-memos.md)

## 背景

写作页左栏「章节 / 大纲 / 角色 / 伏笔」四个标签现已全部接入；本 ADR 记录知识域实体分表与分层方向，脑图仍未实现。对标写作工具普遍提供「大纲 / 角色 / 伏笔 / 脑图 / 备忘录」等设定类功能。

现有可复用资产：

- 预留但未使用的 `knowledge_cards` 表、`notes` 表；
- `tags` + `entity_tags` 多态标签；
- `relations` 多态关系、`citations` 引用；
- `excerpts` / `reader_notes` 的 `source_locator_json` 与重定位逻辑；
- `EditorAdapter`（TipTap）富文本；
- `document_folders` 的树形结构；
- 列表虚拟滚动、`useDragSort`、`ContextMenu`、`TextPromptDialog` 等 UI 组件。

核心风险：为了"通用"把多个实体塞进同一张 `kind` 表，会产生大量可空列与按类型分叉的 SQL，后期难维护。**数据要按实体清晰分离，复用只发生在方法与基础设施层。**

## 决策

### 1. 实体分表，只有横切关注点共享

| 实体 | 独立表 | 关键字段 | 说明 |
|---|---|---|---|
| 备忘录 | `memos` | `title`、`content_json`、`content_text`、`revision`、`deleted_at` | 已实现；V1 不分组、不排序，字段按实际需求落地，短文本独立回收，不参与作品字数 |
| 角色 | `writer_characters` + `writer_character_groups` + `character_appearances` + `character_relations` | `work_id`、`name`、`tagline`、`aliases_json`、`attributes_json`、`profile_document_id`、`color`、`intro_json`、`group_id`、`sort_order`、`deleted_at`、`revision` | 已实现；分组独立表，名称不区分大小写唯一，解散分组不删除角色；出场统计与关系各自独立表 |
| 伏笔 | `writer_foreshadows` | `work_id`、`title`、`description`、`status`、`planted_locator_json`、`recovered_locator_json`、`sort_order`、`deleted_at`、`revision` | 已实现；状态流转 + 两个位置锚点。`type` 字段与 `entity_tags` 标签关联本期未落地 |
| 大纲节点 | `writer_outline_nodes` | `work_id`、`parent_id`、`kind`、`title`、`content_json`、`content_text`、`chapter_id?`、`sort_order`、`deleted_at` | 树形，`parent_id` 自引用 |
| 脑图 | 不建表 | 由大纲树、角色与角色关系派生 | 只是视图，不单独存数据 |

**共享的仅限既有横切表**，且不复用 `notes` / `knowledge_cards` 存放写作实体，避免知微与写作领域互相污染：

- `tags` + `entity_tags`：`entity_type` 区分 memo/character/foreshadow/outline。
- `relations`：角色↔章节、伏笔↔章节等横切引用；角色之间的关系不写入该表，使用独立的 `character_relations`。
- `citations`：引用与来源。
- `attachments`：附件。

### 2. 统一纵向切片

每个实体走同一条分层，结构可预期：

```text
src-tauri/src/
  domain/memo.rs / character.rs / foreshadow.rs / outline.rs
  infrastructure/database/repositories/
                            memo_repository.rs / character_repository.rs
                            foreshadow_repository.rs / outline_repository.rs
  application/memos.rs / characters.rs / foreshadows.rs / outline.rs
  commands/memos.rs / characters.rs / foreshadows.rs / outline.rs
  dto/memo.rs / character.rs / foreshadow.rs / outline.rs
```

> 备忘录落地时沿用现有 `domain` / `application` / `commands` / `dto` 平铺结构，没有再建 `writer/` 子目录；后续实体保持同一约定即可，不为目录美观额外迁移。

```text
src/features/writer/
  services/       memos.ts / characters.ts / foreshadows.ts / outline.ts
  composables/    useWriterMemos.ts / useMemoAutoSave.ts / useWriterCharacters.ts
                  useWriterForeshadows.ts / useWriterOutline.ts
  pages/          WriterMemosPage.vue
  components/     WriterDeskTabs.vue / WriterCharactersPanel.vue
                  WriterForeshadowsPanel.vue / WriterOutlinePanel.vue
  components/shared/
                  WriterPanelShell.vue / WriterEntityList.vue
                  WriterTagEditor.vue / WriterLocatorPicker.vue
```

命令统一为 `memos_list / memos_get / memos_create / memos_update / memos_rename / memos_delete / memos_restore / memos_purge`（与 `documents_*` 命名一致）；各实体拥有独立 repository，不共享 SQL。

### 3. 方法级复用

- 伏笔的"埋下 / 回收位置"复用阅读侧 locator 与重定位逻辑。
- 标签统一走 `entity_tags` service；关系走 `relations` service。
- 富文本统一走 `EditorAdapter`。
- 列表、虚拟滚动、拖拽、右键菜单、新建弹窗抽取为共享组件。
- 软删除、回收站、`revision` 乐观锁、排序抽为共享 helper/trait，各实体复用**行为**，不共享**表**。
- 先完成第一个实体（备忘录）作为样板，出现真实重复后再抽公共方法，不提前造框架。

### 4. 迁移、检索与备份

- 一个实体一个 migration，不改旧 migration。
- 大纲树形模型与关系属于独立设计决策，落地前以 [ADR 0010](0010-script-mode-and-structure-view.md) 为准（提议中）。
- 新实体必须接入 FTS 触发器与全局搜索，否则不可搜。
- 全量备份包含数据库快照，新表自动纳入。

## 理由

- 每个实体的字段、约束、生命周期独立，分表比"万能表 + 可空列"更清晰。
- 纵向切片一致，新增实体、加字段、改搜索都只动局部。
- 复用基础设施与方法模板，既避免重复代码，又不牺牲数据边界。

## 代价与风险

- 需要新增多个 migration，且以"样板切片"先行。
- `relations` / `entity_tags` / `citations` 为多态关联，必须在 application 层校验目标存在性、`work_id` 归属、`status` 与元数据。
- 过早抽象仍可能反噬，因此共享 helper 必须在第二个实体出现重复后再抽。
- 大纲/脑图属于结构族，不能与卡片族混做一表。

## 实施顺序

1. 本 ADR + 实体 / 字段 / 命令清单（纯设计）。
2. ✅ 备忘录完整纵向切片（表 → repository → application → command → DTO → 前端 service → composable → 页面 → 测试），作为样板。
3. ✅ 角色完整纵向切片（表 → repository → application → command → DTO → 前端 service / composable / 侧栏面板与弹窗 → 测试）。
4. ✅ 伏笔纵向切片：`0026_writer_foreshadows.sql` → `ForeshadowRepository` → `ForeshadowService` → `foreshadows_*` commands / DTO → 前端 service / composable / `WriterForeshadowPanel` / `WriterForeshadowDialog` → 测试。共享列表 / 标签 / locator / revision helper 仍按「第二个实体出现重复后再抽」观察，未提前抽象。
5. 大纲：按 [ADR 0010](0010-script-mode-and-structure-view.md) 确认结构后再 migration（树形）。
6. 脑图：最后作为大纲视图实现，不新增数据模型。

## 影响

- 备忘录切片已落地：`0017_memos.sql`、`MemoService` / `MemoRepository`、`memos_*` commands、前端 `/writer/memos` 瀑布流卡片墙（页码分页）与编辑弹窗、`useWriterMemos` / `useAutoSave`，并抽出了文档与备忘录共用的自动保存核心。弹窗复用不含图片的 `WriterToolbar`，并支持单条 Markdown / TXT 导出与单文件导入新建。
- 备忘录已按第 4 条接入全局搜索：`0018_memos_fts.sql` 新增 `search_memos`、触发器与存量回填，搜索结果可经 `?memo=<id>` 回到编辑弹窗。
- 角色切片已落地：`0019_writer_characters.sql` 新增分组与角色表，`0020_writer_characters_fts.sql` 接入全局搜索；`0021_character_profile.sql` 增加一句话简介、别名识别开关、自定义属性、设定章节绑定与正文高亮色，`0022_character_appearances.sql` 记录角色 × 章节出场统计，`0023_character_relations.sql` 新增按角色对去重的无向关系表。后端 `CharacterService` / `CharacterAppearanceService` / `CharacterRelationService` 与对应 repository 分层；前端使用 `WriterCharacterPanel` + `WriterCharacterDialog` + `WriterCharacterAppearancesDialog` + `WriterCharacterRelationsDialog`，写作编辑器通过 `useWriterCharacterHighlights` 标注正文，搜索可经 `?character=<id>` 打开编辑弹窗。
- 伏笔切片已落地：`0026_writer_foreshadows.sql` 新增独立表，`ForeshadowService` / `ForeshadowRepository` 与其 repository 分层，`foreshadows_*` commands / DTO 覆盖列表、创建、更新、软删除、恢复与彻底删除；前端使用 `WriterForeshadowPanel` + `WriterForeshadowDialog`，正文右键菜单提供「伏笔」入口并以当前选区预填埋下位置，软删除进入统一回收站第四分区。
- **实现差异**：本期未落地 `type` 字段与 `entity_tags` 标签关联；位置锚点只存 `{ documentId, documentTitle, from, to, text }`，应用层校验文档存在且属于当前作品，未做阅读侧 locator 的持久化重定位。后续若需要类型分类或标签筛选，应按新 migration 增加字段并同步 application / DTO / 前端，不修改 `0026`。
- 本决策不改变 [ADR 0008](0008-writer-works-and-memos.md) 的“备忘录独立表”结论，反而统一强化“实体独立”的方向。
