# ADR 0008：作品与备忘录的独立数据模型

- 状态：已接受（W1 升级）
- 日期：2026-12-07
- 相关：[WRITER.md](../WRITER.md)、[DATABASE.md](../DATABASE.md)、[ARCHITECTURE.md](../ARCHITECTURE.md)

## 背景

M4 首版把写作内容建模为「文档 + 文件夹」：`documents` 是章节/文章，`document_folders` 是分组。这个模型不足以支撑码字台需要的「作品 / 书籍」概念：

- 作品需要独立的标题、作者、简介、封面和排序；
- 作品下的章节需要与其它作品隔离；
- 码字台需要按作品汇总卷数、章数和字数；
- 备忘录是独立于章节的短文本，不能混入「全书字数」与章节目录。

## 决策

采用两个独立实体，而不是继续复用 `documents`：

1. **`writer_works` 作品表**：作品标题、作者、简介、封面相对路径、排序、软删除时间。
2. **`documents` / `document_folders` 增加 `work_id`**：章节与卷（文件夹）必须归属一个作品；旧数据在 migration 中归入默认作品「我的作品」。
3. **`memos` 备忘录表**（后续 migration 落地）：独立标题、内容 JSON、纯文本、字数、revision、分组、软删除时间；不复用 `documents`，避免污染全书字数与章节列表。

### 作品与卷

- 作品是顶级容器；`document_folders` 表示作品内的卷/分组，最多 3 层。
- `documents` 同时携带 `work_id` 与可选 `folder_id`；两者必须属于同一作品。
- 作品软删除后，其章节和卷保留，可恢复；本轮不做作品彻底删除。

### 备忘录

- 备忘录独立表，独立 service 与回收站；不参与作品字数统计。
- 编辑器仍通过 `EditorAdapter` 复用 TipTap，保存与 revision 规则与章节一致。

## 理由

- 作品与章节是一对多关系，独立表能表达作者、简介、封面等元数据，不需要把语义塞进文件夹。
- `work_id` 让章节列表、字数统计和回收站天然按作品隔离，避免前端过滤全量数据。
- 备忘录独立表可以拥有自己的分组和回收站，不会意外出现在章节列表或全书字数里。
- 相比「顶层文件夹 = 作品」的临时方案，独立表不会把 3 层文件夹深度与作品层级混在一起。

## 代价与风险

- 需要新增 migration，并修改 document / folder repository、application、DTO、command 与前端服务。
- 旧数据需要一次迁移；默认作品标题固定为「我的作品」，用户可重命名。
- 作品彻底删除、封面清理与备份恢复需要在后续补齐；本轮只实现软删除与恢复。
- 码字台的封面图片仍需走受控复制，不能由前端直接读任意路径。

## 影响

- 新增 `writer_works` 表与 `documents.work_id`、`document_folders.work_id`。
- 码字台是 `/writer` 默认页；章节写作位于 `/writer/works/:workId`。
- 现有 `documents_word_total` 改为按作品统计。
- 备忘录使用 `/writer/memos`，后续 migration 增加 `memos` 表。
