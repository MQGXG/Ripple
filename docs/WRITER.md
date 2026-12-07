# 写作与知识整理

> 状态：V1.0 基线；M4 实现中（基础链路已接入）
> 读者：前端、后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[DATABASE.md](DATABASE.md)、[IPC_API.md](IPC_API.md)、[FRONTEND.md](FRONTEND.md)

## 1. 富文本编辑器

TipTap 3 作为主要编辑器，V1 支持：

- 标题层级 H1–H3。
- 段落与文本格式：粗体、斜体、删除线、行内代码。
- 有序 / 无序列表。
- 引用块。
- 代码块。
- 链接。
- 图片。
- 分割线。
- 撤销与重做。
- 自动保存。
- Markdown 导入与导出。
- 排版设置：字体、字号、行高、行宽、段间距、首行缩进、稿纸横线与线型。
- 底部状态栏：保存状态、本章 / 全书字数、排版 / 打字机 / 专注开关。
- 专注模式（隐藏侧栏与工具栏，Esc 退出）与打字机模式（光标保持在编辑区中部）。

V1 不做：表格、任务列表、脚注、批注、协同编辑、AI 能力、源码模式双栏实时编辑。

编辑器扩展按功能拆分，避免在单个组件中维护所有扩展和业务逻辑。页面与业务层不直接依赖 TipTap API，统一通过 `EditorAdapter`。

### 1.1 EditorAdapter

`EditorAdapter` 负责：

- 挂载 / 销毁编辑器实例。
- 读取 TipTap JSON 与纯文本。
- 设置内容、聚焦、撤销 / 重做。
- 暴露格式命令：标题、粗体、斜体、删除线、列表、引用、代码块、链接、图片、分割线。
- 暴露选区变化与内容变化回调。
- 提供 `centerCursor()`，供打字机模式把光标行滚动到编辑区中部。
- 图片节点只存资料库相对路径，渲染时转换为 `asset` URL。

接口与实现分离：

- `editorAdapter.ts`：接口与工厂类型。
- `tiptapAdapter.ts`：唯一直接依赖 TipTap 的实现。
- `extensions/DocumentImage.ts`：图片节点与路径校验。
- `markdownConversion.ts`：Markdown 转换与损失警告。

### 1.2 依赖与许可证

V1 已安装：

- `@tiptap/vue-3` 3.35.2
- `@tiptap/starter-kit` 3.35.2（已包含 Link、Underline、UndoRedo 等）
- `@tiptap/pm` 3.35.2
- `@tiptap/extension-image` 3.35.2
- `@tiptap/extension-placeholder` 3.35.2
- `@tiptap/markdown` 3.35.2

全部为 MIT。不使用 TipTap Pro 扩展。`@tiptap/markdown` 目前为 Beta；基础转换与测试已接入，S0-2 的 20 个真实样本验证仍待完成。

V1 不安装 `@tiptap/extension-text-align`、`@tiptap/extension-highlight`、`@tiptap/extension-character-count`；不安装 CodeMirror。

## 2. Markdown 兼容策略

- 内部主要保存 TipTap JSON。
- 导入 Markdown 时转换为 TipTap JSON。
- 导出 Markdown 时将 TipTap JSON 转换为 Markdown。
- 对无法无损转换的格式明确提示或保留扩展数据。
- 不让 Markdown 源码和富文本 JSON 成为两个互相独立的「真相来源」。

### 转换边界

| 场景 | 规则 |
|---|---|
| 新建文档 | 存 TipTap JSON，`content_text` 与 `word_count` 由服务端从 JSON 派生 |
| 导入 .md | 前端 `EditorAdapter` 解析为 TipTap JSON，再由 `documents_create` 一次入库 |
| 导出 .md | 由 `EditorAdapter` 从 TipTap JSON 生成，再经受控文件命令写出 |
| 源码模式 | V1 不做；后续使用 CodeMirror 独立视图，切换时整体转换 |
| 无法双向往返 | 显式警告；不静默丢弃 |

不要让 TipTap 与 CodeMirror 同时对同一份内容做双向实时编辑；源码模式必须是独立视图，切换时整体转换。

### 2.1 支持子集与损失提示

V1 支持：标题、段落、粗体、斜体、删除线、行内代码、有序 / 无序列表、引用、代码块、链接、图片、分割线。

导入时对以下内容显式警告，不静默丢弃：

- 表格、任务列表、脚注。
- 原始 HTML、注释。
- 远程图片、无法解析的本地相对图片。
- 其他 V1 编辑器不支持的扩展语法。

警告在导入确认框中列出；用户可取消。导出时对当前 JSON 中不属于支持子集的节点 / 标记给出警告。

### 2.2 图片与外部链接

- Markdown 导入不抓取远程 `http(s)` 图片，避免网络请求与追踪；转为链接并警告。
- Markdown 导入不自动复制 Markdown 文件旁边的本地图片；转为链接并警告。图片需在编辑器中重新插入。
- 导出的 Markdown 图片使用资料库相对路径 `attachments/...`；界面提示图片未随 Markdown 打包。
- 链接只允许 `http` / `https` / `mailto`，拒绝 `javascript:`、`data:` 等协议。

### 2.3 文件读写边界

Markdown 转换在前端 feature service 完成，Rust 只负责受控文件读写：

- `documents_read_markdown`：读取用户选择的 `.md` / `.markdown`，≤ 5 MB，UTF-8。
- `documents_export_markdown`：写出 `.md` / `.markdown`，内容 ≤ 5 MB，父目录必须存在。

页面不直接拼 IPC；导入 / 导出由 feature service 编排。

## 3. 摘录

摘录保留来源信息：

- 来源书籍或文档。
- 章节或页码。
- 原文定位信息。
- 摘录文本。
- 用户补充说明。
- 创建时间与标签。

## 4. 笔记

笔记可以独立存在，也可以关联书籍、摘录、文档和知识卡片。

## 5. 引用

引用至少区分：

- 来源实体。
- 被引用实体。
- 引用类型。
- 引用文本或定位信息。
- 创建时间。

后续可扩展标准书目格式导入与导出，V1 优先确保来源可追溯。

## 6. 文档版本

### 6.1 版本产生

- 创建文档时写入版本 1，`change_summary = '初始版本'`。
- 用户手动创建快照：`change_summary` 使用用户输入，空则 `'手动快照'`。
- 自动快照：保存成功后，若距最近自动快照 ≥ 10 分钟，且内容与最近版本不同，写入 `change_summary = NULL` 的自动版本。首次保存必生成。
- 恢复版本：从指定版本复制内容，生成新版本，`change_summary = '恢复自版本 N'`，不覆盖历史。

### 6.2 版本号与保留

- 版本号从 1 开始，按 `MAX(version_number) + 1` 生成，`UNIQUE(document_id, version_number)` 兜底。
- 自动版本保留最近 **20 个**。
- 非自动版本（初始 / 手动 / 恢复）合计保留最近 **50 个**。
- 超出保留数量时按 `version_number` 从旧到新删除。
- `document_versions` 保存全量 `content_json` 与 `content_text`。

### 6.3 自动 / 手动版本的区分

不新增字段，使用 `change_summary` 约定：

- `NULL`：自动快照。
- 非空：初始版本、手动快照或恢复版本。

手动快照永远写入非空 summary，避免与自动版本混淆。此约定必须同时体现在数据库文档、repository 与测试中。

### 6.4 事务边界

- 保存正文：`content_json`、`content_text`、`word_count`、`revision`、`updated_at` 同一事务。
- 自动快照：保存提交后独立事务，best-effort；失败只记录警告，不丢正文。
- 手动快照：读取当前文档并校验 `revision`，插入版本，同一事务。
- 恢复版本：更新文档 + 插入新版本，同一事务；任何一步失败全部回滚。
- 恢复时必须带 `baseRevision`；旧 revision 返回 `DOCUMENT_REVISION_CONFLICT`。

## 7. 文档资源

- 文档内图片写入 `library/attachments/`，以 SHA-256 命名为 `attachments/<sha256>.<ext>`。
- 元数据写入 `document_assets`；同一文档同一路径只保留一行。
- 图片只允许 PNG / JPEG / WebP / GIF，≤ 10 MB，校验文件魔数；不执行 SVG。
- 内容 JSON 中图片 `src` 只保存 `attachments/` 开头的相对路径，渲染时再转换为 `asset` URL。
- 软删除文档时保留资源，保证恢复后图片仍可用。
- 彻底删除文档时收集 `document_assets.relative_path`，删除数据库行后按 `relative_path` 做引用计数；只有没有其他文档引用时才删除物理文件。
- 文件删除失败写入 `pending_cleanup`，不能只删数据库记录。
- 每次保存不立即回收图片：用户可能撤销，旧版本也可能引用；V1 只在彻底删除时清理。

## 8. 文档与文件夹

### 8.1 文件夹

- 支持最多 3 层嵌套，`parent_id` 关联父文件夹。
- 创建、重命名、删除；V1 不做拖拽排序与跨层移动。
- 同一父级下名称大小写不敏感去重；重名返回 `DOCUMENT_FOLDER_NAME_CONFLICT`。
- 删除文件夹时，**其子树内所有文档移动到未分组**，然后删除文件夹；返回 `movedDocuments` 数量。
- 选择“移动到未分组”而不是“禁止删除非空文件夹”的理由：与书库分组删除行为一致，不阻断用户整理，也不会丢失文档。

### 8.2 文档

- 创建、重命名、列表、移动、软删除、恢复、彻底删除。
- 标题 1–200 字符，默认 `无标题文档`。
- 列表支持：全部 / 未分组 / 指定文件夹、回收站、标题关键词、limit。
- 文档移动只改 `folder_id`，不递增 `revision`；重命名只改标题，不递增 `revision`。
- 软删除只写 `deleted_at`；恢复清除 `deleted_at`；彻底删除要求文档已在回收站。
- `documents.folder_id` 已有 `ON DELETE SET NULL`，但应用层仍显式移动文档，避免依赖隐式级联。

### 8.3 数据库结论

`0010_writer_works.sql` 新增 `writer_works` 表，并给 `documents`、`document_folders` 增加 `work_id`；旧数据归入默认作品「我的作品」。版本自动 / 手动仍通过 `change_summary` 约定区分。

### 8.4 作品与码字台

- 码字台是 `/writer` 默认页；作品卡片展示封面、标题、作者、卷数（根文件夹）、章数与总字数。
- 作品分组以独立卡片展示；点击分组筛选组内作品，分组卡片菜单支持隐藏、改名、解散。
- 作品与分组都支持隐藏；默认不显示隐藏项，更多菜单「显示隐藏」后显示并带标记。隐藏不等于删除。
- 排序支持默认顺序、最近更新、创建时间、名称；默认顺序使用共享 `order_index`。码字台「作品排序」页支持把作品与分组混合拖拽，松开鼠标即保存。
- 批量操作支持选择多部作品后隐藏、移入回收站、移动到分组。
- 导出作品支持两种方式：单文件 Markdown，以及「作品名/0001-章节.md」的分章文件夹；分章导出带 `0000-目录.md`。
- `writer_works_purge` 彻底删除回收站中的作品，同时清理章节图片与封面文件。
- 「导入书籍」和拖拽支持 `.md` / `.markdown` / `.txt`，按单章导入为新作品；EPUB / PDF 仍走书库导入，因为书库章节只存定位信息，不存正文。
- 云同步仍不在 V1 范围；码字台只显示「本地保存」，不伪造同步状态。
- 新建 / 编辑作品：标题必填（≤ 40），作者名 ≤ 40，简介 ≤ 600；封面可选，复制到 `library/covers/works/`。
- 作品卡片点击进入 `/writer/works/:workId` 的章节写作页；「返回码字台」回到卡片墙。
- 作品可以软删除与恢复；本轮不做作品彻底删除，章节与卷始终保留。恢复作品时同时清除隐藏标记。
- 没有封面时使用竖排书名占位，不生成假图片。
- 章节目录和字数统计都按当前作品隔离；跨作品移动文档会被 application 层拒绝。

## 9. 自动保存与并发

### 9.1 自动保存

- 内容变化后 **1000ms 防抖**，连续输入时最多 **5000ms** 强制保存一次。
- 保存队列串行执行，同一时间只允许一个保存请求；保存期间的新修改标记为 dirty，完成后再保存。
- 失焦、切换文档、离开路由、关闭窗口前触发 flush。
- 保存状态：`idle` / `dirty` / `saving` / `saved` / `error` / `conflict`。
- 保存失败不得清空编辑器内容；保留 dirty 状态并提供重试。

### 9.2 乐观并发

- 每次成功保存 `revision + 1`。
- 保存请求携带 `baseRevision`；后端使用 `UPDATE ... WHERE id = ? AND revision = ? AND deleted_at IS NULL`。
- 影响行数为 0 时：文档不存在 / 已删除返回 `DOCUMENT_NOT_FOUND`，否则返回 `DOCUMENT_REVISION_CONFLICT`，`details.currentRevision` 给出当前值。
- 冲突后停止自动保存，提示用户选择“重新加载最新版本”或“复制本地内容为新文档”；不静默覆盖。

### 9.3 字数与纯文本

- `content_text` 与 `word_count` 由服务端从 TipTap JSON 派生，前端不传。
- 文本提取：文本节点拼接；块级节点之间换行；硬换行转 `\n`；图片取 alt 文本。
- 字数统计：按**非空白字符**计数，中文字符、标点、数字和字母都各算 1 个字；空白与换行不计。与参考写作软件的“本章字数”口径一致。
- 内容 JSON ≤ 10 MB；派生文本 ≤ 2,000,000 字符。

### 9.4 写作台交互（W1 升级）

- 版面采用「左目录 + 中间正文 + 右侧设置抽屉」；章节写作页隐藏全局导航，顶部只保留一行可横向滚动的格式工具栏，左侧显示「返回码字台 / 目录 / 作品名」，文档级操作放在工具栏右端。
- 左目录顶部使用「章节 / 大纲 / 角色 / 伏笔」标签；大纲、角色、伏笔后续接入，当前以禁用态明确标注。目录可折叠，顶部工具栏提供「目录」开关。
- 章节标题直接位于正文版心上方，与正文共用 `--writer-content-width`，不再占用固定页头。
- 底部状态栏显示保存状态、本章字数、全书字数，以及排版 / 打字机 / 专注开关。
- 本章字数在前端实时统计，算法与 Rust `count_words` 保持一致；保存后仍以服务端 `word_count` 为准。
- 全书字数由 `documents_word_total(workId)` 汇总当前作品内未删除章节；保存、导入、恢复、删除后同步刷新。
- 目录使用「章节 / 回收站」标签；文件夹支持折叠，折叠状态写入 `ui.writer.sidebarFolds`，默认全部展开。
- 排版设置写入 `ui.writer.typography`，包含字体（系统黑体 / 宋体）、字号、行高、行宽（默认 1400，接近参考软件的宽版面）、段间距、首行缩进、稿纸横线、线型、线宽与线条颜色；只影响编辑视图，不修改文档 JSON、版本或导出内容。
- 「更多」抽屉写入 `ui.writer.view`，包含显示系统时间、隐藏底部信息栏、实时码字速度、书籍目录自动定位；码字音效、屏幕常亮、摸鱼提醒、章节拆分与稿费统计暂未接入，不显示不可用开关。
- 稿纸横线由行高生成，颜色取语义 token；支持实线与虚线、普通 / 加粗、边框色 / 强调色 / 柔和色 / 墨色，浅色、深色与皮肤下都由 token 决定。
- 打字机模式把光标所在行滚动到编辑区中部；专注模式隐藏左侧目录、顶部工具栏与右侧抽屉，按 Esc 或状态栏按钮退出。
- 这些偏好属于本地 UI 状态，不进入备份的业务数据，也不作为跨平台同步内容。

## 10. M4 实施拆分与验收

### M4.1 基础闭环

1. repository：文件夹、文档、版本、资源、pending_cleanup。
2. application：文档 / 文件夹 CRUD、保存与 revision、文件夹删除移动文档。
3. DTO + commands + IPC 契约。
4. 前端 service / Zod / EditorAdapter。
5. Writer 页面：文件夹树、文档列表、编辑器、保存状态。
6. Markdown 导入 / 导出。

**验收**：创建文件夹与文档、编辑全部 V1 格式、自动保存、重启恢复、Markdown 导入导出；浅色 / 深色 / 皮肤 / 150% 缩放可用。

### M4.2 版本、图片与回收站

1. 初始版本、手动快照、10 分钟自动快照、版本恢复。
2. 图片上传、`document_assets`、相对路径渲染。
3. 软删除、恢复、彻底删除；按引用计数清理资源；`pending_cleanup`。
4. revision 冲突、保存失败、窗口关闭 flush 等边缘测试。

**验收**：版本可恢复；彻底删除后资源按引用计数清理；文件删除失败进入 `pending_cleanup`；恢复文档后图片仍可用。

### M4.3 作品层与码字台

1. `writer_works` 表与 `work_id` 迁移；旧数据归入默认作品。
2. 作品 repository / application / command；卷数、章数、字数聚合。
3. 码字台卡片墙、新建 / 编辑作品弹窗、作品回收与恢复。
4. 章节页按作品加载目录与字数；跨作品移动拒绝。
5. 作品封面受控复制与清理。

**验收**：作品可创建、编辑、进入写作、软删除与恢复；切换作品时章节和字数不串；旧数据升级后仍能在码字台看到。

**遗留**：作品彻底删除、作品级导出与备份恢复尚未实现；备忘录在下一轮加入。
