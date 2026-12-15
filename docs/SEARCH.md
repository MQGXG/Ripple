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
- 输入防抖：3 字及以上 250ms，1–2 字 400ms（短词走后端 `LIKE` 全表扫描，稍长的间隔减少无效请求）。
- 前端 `searchAll` 传 `limit = 50`，与 Rust 侧 `MAX_LIMIT` 对齐；该上限是**每类**上限，不是总条数。
- 结果不铺成三栏等宽 grid，也不做主从预览：左侧是 180px 的 sticky 类别目录，右侧是宽结果流，按入口**分段**展示，用 `lg:grid-cols-[180px_minmax(0,1fr)]`。
- 目录按产品语汇的 **5 个入口**组织：写作章节、备忘录、角色、书库、摘录与笔记，加上「全部」共 6 个导航项；后端 7 个 `kind` 由前端 `groupDefs` 映射归到这些入口（书库 = `book` + `chapter`，摘录与笔记 = `excerpt` + `note`），不改 IPC 契约与数据库。目录即筛选器，选中一个入口时结果流只显示该段。
- `sticky` 放在左侧 grid item **自身**并配 `self-start`，粘性范围才是整个长列表；若把 sticky 放在 item 的子元素上，item 高度只有内容高度，滚动一小段就会带走。窄窗口（`< lg`）目录变为横向 chips，仍是同一套 DOM。
- 右侧按入口分段，段头显示入口名与该段**总条数**；条目仍由 `visibleItems` 切成段，段头数字不受分批渲染影响。结果顺序先按 `groupOrder` 稳定排序，保证同一入口的条目连续。
- 每行显示类别图标、标题、命中数、精确类别名、两行摘要（命中词按纯文本分片高亮）与打开箭头；摘要限宽 `max-w-[72ch]`，避免宽栏里拉成难以扫读的长条；↑ ↓ 选择、Enter 打开、Esc 清空。
- 列表复用 `useScrollBatch` 分批渲染：首屏 30 条，滚动到末尾自动追加，也可点「继续显示」显式加载；行用 `[content-visibility:auto]` 与 `[contain-intrinsic-size:auto_88px]`，屏外行不参与布局与绘制，DOM 数量不随结果总量增长。分段后是嵌套 `v-for`，`v-memo` 会触发 `vue/valid-v-memo`（该指令不允许出现在 v-for 内部），因此不在这里使用；选中态变化只影响已挂载的那批行。
- 某一类触及每类上限时提示「换个更具体的词能看到更多」，不假装结果已穷尽。
- 1–2 个字符与 3 个字符以上都能搜索；空结果、加载中与错误状态有独立提示。
- **空态是「检索台」**：输入框是单一容器，不套第二层卡片；空态与结果态共用同一个 `lg:grid-cols-[180px_minmax(0,1fr)]` 骨架，左目录始终在位，输入后布局不跳变。空态目录不带计数、点击为预选范围（`pendingGroup`），右栏列出 5 个入口「能搜到什么」，点一行即预选该入口并聚焦输入框，搜索完成后按预选范围筛选。不把提示文字居中放在空白屏上。
- 输入框只有一个清空入口：页面自己的 `×` 按钮（带 `aria-label`）与 Esc。`main.css` 关闭 WebView2 下 `input[type='search']` 的原生 `searchfield` 外观与 `::-webkit-search-cancel-button`，否则会出现系统蓝色 X 与页面清空按钮并排；同时把 `input[type='search']:focus-visible` 排除全局 outline，焦点态由容器的 `focus-within` 边框与 `--shadow-focus` 表达，不再叠成「框中框」。回归断言见 `tests/frontend/search-input-native-appearance.test.ts`。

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

- 使用 FTS5 `snippet()` 截取命中片段；`LIKE` 回退时用 `substr` 截取命中位置附近文本。
- 摘要不修改原文。
- 前端按纯文本分片渲染，命中词用 `<mark>` 标记；不拼接 HTML、不使用 `v-html`。

## 8. 性能与限制

- 每次保存正文会触发 FTS 重索引，长章节需关注写入成本。
- 1–2 字查询是全表 `LIKE`，7 类各自 `ORDER BY … LIMIT`，数据量大时可能变慢；若要真正翻遍几千条命中，需要后端分页或二元 n-gram 索引（改公开 IPC 契约或新增 migration），当前未实现。
- 提高 `limit` 只增加输出条数，不改变 `ORDER BY … LIMIT` 的扫描与排序成本；因此前端取每类上限 50，并用分批渲染把挂载的 DOM 恒定在首屏 30 条 + 滚动追加，行级用 `[content-visibility:auto]` 避免屏外行参与布局。目录计数、分段与段头总数都由同一份结果集在前端计算，不额外发起查询。
- 结果每类最多 50 条（Rust `MAX_LIMIT`），后端不分页；触及上限时前端明确提示换词。
- 尚未索引标签、知识卡片与阅读标注。
