# 搜索设计

> 状态：M5 基础搜索已实现
> 读者：后端、前端开发
> 上游：[DATABASE.md](DATABASE.md)
> 下游：[IPC_API.md](IPC_API.md)

## 1. 搜索范围

已实现：

- 书籍标题、作者、描述。
- 书库章节标题。
- 写作章节标题与正文。
- 摘录内容与备注。
- 笔记标题与正文。
- 备忘录标题与正文。
- 角色名称、别名与简介。

尚未索引：

- 标签。
- 知识卡片。
- 书签、高亮与批注。
- 阅读进度与统计。

### 1.1 本书搜索

写作页右侧「全文搜索」按当前作品过滤：

- 调用 `search_all` 时传 `workId`，只查该作品的活动写作章节；
- 3 字及以上走 FTS5 trigram，1–2 字回退 LIKE；
- 结果按章节 `sort_order` 排序，`matchCount` 为正文命中次数估算；
- 结果只返回 `kind = document`，前端高亮片段中的命中词；
- 点击结果打开对应章节并定位首个匹配；
- 全局搜索仍使用不带 `workId` 的 `search_all`。

## 2. 结果结构

```ts
export interface SearchResult {
  kind: 'book' | 'chapter' | 'document' | 'excerpt' | 'note' | 'memo' | 'character'
  id: string
  title: string
  snippet: string
  bookId: string | null
  workId: string | null
  documentId: string | null
}
```

- `kind` 用于前端分组。
- `bookId` 用于打开书库详情。
- `workId` + `documentId` 用于打开写作页对应章节。
- 备忘录跳转到 `/writer/memos?memo=<id>` 并打开对应编辑弹窗。
- 角色跳转到 `/writer/works/<workId>?character=<id>`，切到侧栏角色标签并打开编辑弹窗。
- 摘录与笔记跳转到知微页。

## 3. 搜索体验

- 侧栏「搜索」进入 `/search`。
- 输入 250ms 防抖。
- 结果按写作章节、备忘录、角色、书籍、书库章节、摘录、笔记分组。
- 每组默认最多 20 条。
- 1–2 个字符与 3 个字符以上都能搜索。
- 空结果和错误状态有独立提示。

## 4. 中文检索策略

使用 SQLite FTS5 `trigram` tokenizer：

- 3 个字符及以上走 FTS5 子串匹配。
- 1–2 个字符回退到 `LIKE`。
- 暂不引入自定义 tokenizer 或应用层中文分词器。
- 后续如需提升 2 字查询性能，可增加二元 n-gram 索引或维护型分词字段。

## 5. 索引设计

按实体拆表：

- `search_books`
- `search_chapters`
- `search_documents`
- `search_memos`
- `search_characters`
- `search_excerpts`
- `search_notes`

每个 FTS 表保存 `entity_id` 及来源外键，查询时回表连接原表。

## 6. 一致性

- `books`、`book_chapters`、`documents`、`memos`、`writer_characters`、`excerpts`、`notes` 使用触发器同步 FTS。
- 插入写入，更新按旧 `rowid` 删除后重写，硬删除移除。
- 软删除不删除 FTS 行，查询时回表过滤 `deleted_at`。
- `0015_search_fts.sql`、`0018_memos_fts.sql` 与 `0020_writer_characters_fts.sql` 回填已有数据。
- 后续如索引漂移，可新增重建 migration 或维护命令。

## 7. 摘要

- 使用 FTS5 `snippet()` 截取命中片段。
- 摘要不修改原文。
- 前端按纯文本渲染，不使用 `v-html`。

## 8. 性能与限制

- 每次保存正文会触发 FTS 重索引，长章节需关注写入成本。
- 1–2 字查询是全表 `LIKE`，数据量大时可能变慢。
- 结果每组限制 20 条，暂未分页。
- 尚未索引标签、知识卡片与阅读标注。
- 搜索高亮尚未实现，先展示摘要。
