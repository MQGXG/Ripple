# 当前状态（AI / 开发者必读）

> 更新时间：2026-12-08
> 基线提交：`fe667c1`
> 当前阶段：Windows V1；M3 已完成，M4 主链路与 W1-A / W1-B / W1-C 已提交，进入 W2 前的收尾与手动冒烟（版本预览 / 大纲 / 剧本 / 增强包未开始），M5 未开始
> 工作区状态：干净；W1-A / W1-B / W1-C 已提交（`fe667c1`），尚未完成系统手动冒烟与 W1-D 备忘录
>
> 本文件只回答“现在做到哪”，不替代 [ROADMAP.md](ROADMAP.md) 与验证记录。
> 判断功能是否存在，以代码、migration 和测试为准；本文件与代码冲突时，先修正本文件。

## 1. 里程碑状态

| 里程碑 | 状态 | 说明 |
|---|---|---|
| M0 工程初始化 | 基本完成 | M0.1–M0.4 已完成，包含 Tauri 2、Vue 3、Vite、Tailwind、Pinia、Router、SQLx、初始 migration、统一错误、日志、资料库目录、文件存储、DTO / events / tasks / protocol 分层；M0.5–M0.6 在 ROADMAP 中仍标待做，具体项未展开 |
| M1 数据库与资料库 | 基本完成 | SQLite 连接池、WAL、migration、书籍 / 文件 / 章节 / 分组 repository、路径安全、两阶段文件导入。未完成：S1-2 中文分词、S1-5 WAL 一致性备份、FTS 索引 |
| M2 导入与阅读 | 完成 | EPUB / PDF / TXT / Markdown 导入、去重、进度保存与恢复、最近阅读、书签、书籍详情、元数据编辑、删除、封面、分组、任务中心、首页总览 |
| M3 标注与知识整理 | 完成 | 高亮、批注、摘录、摘录标签、摘录搜索、独立笔记、笔记标签、笔记引用摘录、来源回溯、阅读笔记、知微页 |
| M4 写作系统 | W1 已提交，待冒烟 | 已接入 document repository / application / DTO / command、前端 service / Zod、TipTap 3、Writer 页面、自动保存与 revision 冲突、文件夹、文档 CRUD、版本、图片、回收站、Markdown 导入导出。W1-A 完成切换 / 关窗 / 失焦保存保护；W1-B 已加状态栏、章节 / 回收站标签、排版设置（字体 / 稿纸横线）、三栏写作台、专注 / 打字机；W1-C 已加 `writer_works` 作品表、`writer_work_groups` 作品分组、码字台作品卡片墙、新建 / 编辑作品、封面、悬停统计、隐藏、排序页拖拽、批量操作、单文件 / 分章导出、彻底删除、TXT / MD / EPUB 整书导入、作品回收与按作品统计。写作页为隐藏全局导航的全屏工作台，左栏含章节 / 大纲 / 角色 / 伏笔标签，顶部支持目录折叠；「更多」抽屉提供系统时间、底部信息栏、码字速度、目录自动定位与稿纸线条设置；默认行宽升级为 1400。写作设置已合并为单抽屉分页（字体 / 光标 / 排版 / 稿纸 / 显示），支持 TTF / OTF 本地字体导入（最多 5 个，存于资料库 fonts/）、字体加粗、字间距、光标颜色、四种线条类型、自定义线条颜色与透明度。W2a 已实现版本全文预览、与当前正文对比和安全恢复；W2b 历史设置与 W2c 写作回放待实施，大纲属 W3，剧本与增强包属 W4 / W5，备忘录属 W1-D（未开始）。W1 收尾 P0 已修复：隐藏作品可从码字台进入写作页；章节目录按 `documents.sort_order` 稳定排序并支持侧栏拖拽，作品导出复用同一顺序；删除章节前先提交标题并 `flush` 正文。P1 已接入共享右键菜单、章节菜单与单章导出 TXT / MD。P2 已抽出共享 `useDragSort`，章节侧栏与作品排序页复用同一套拖拽逻辑。P3 已新增 `documents_tree` 轻量目录、侧栏虚拟滚动与本地搜索，整本导出改用目录接口并取消 500 章硬拒绝。P4a 已将码字台导入改为 Rust 解析 TXT / MD、按章节拆分，并在事务内创建作品、章节与初始版本；P4b 已补 EPUB spine 正文提取，图片与复杂样式降级为 warning；DOCX 导入已按 Heading 1 拆章并保留基础格式；写作页已支持把整本追加到现有作品末尾，排序从末尾继续。当前 W1 收尾缺口见第 4 节技术债。 |
| M5 搜索、备份与发布 | 部分完成 | 备份恢复已实现：完整 ZIP（SQLite 快照 + `library/` + SHA-256 清单）、恢复前校验、暂存后重启应用、当前数据安全副本；自动备份支持目录、频率、保留份数与最近备份时间，按 `ripple-auto-*.zip` 轮转；章节级 `.txt + .json` 快照支持开关、频率、保留与关闭/离开/删除前强制快照。全局搜索已实现：FTS5 trigram + 触发器、书名/章节/写作正文/摘录/笔记，1–2 字回退 LIKE。加密/增量备份、单章快照恢复 UI、`backup_records` 与 Windows 安装包仍待完成 |

## 2. 路线图之外的已完成能力

当前阅读器已明显超出 ROADMAP 的 M2 / M3 最小范围，额外完成：

- 阅读统计：阅读会话、时长、字数、页数、速度、目标、热力图、书籍统计。
- 阅读背景：全局背景与按书覆盖。
- 内容上色：术语组、分类开关、导入导出。
- 阅读器内搜索。
- 独立阅读窗、伴读窗、全局快捷键。
- 阅读尺、自动滚动、段落模式、RSVP 快读。
- 阅读器命令层、排版设置、章节规则。

这些能力不能反过来作为“多平台已完成”的依据；窗口、快捷键、资源协议仍是 Windows 桌面实现。

## 3. 未完成或尚未使用的数据能力

- `documents`、`document_folders`、`document_versions`、`document_assets`：M4 已接入，仍有手动冒烟与边缘用例待补。
- `knowledge_cards`、`relations`：知识卡片与关系尚未实现。
- `attachments`：通用附件仅建表，暂无读写代码。
- `search_history`：全局搜索未实现。
- `backup_records`：备份未实现。
- `tags` 目前随摘录 / 笔记写入，没有独立的标签 CRUD。

## 4. 已知技术债

- `tests/integration/` 为空，缺少集成测试；当前没有 E2E。
- `docs/validation/reader-refactor/smoke.md` 中大量手动冒烟项仍为“未测”。
- 平台适配已集中到 `src/platform/`，页面不再直接调用 `invokeCommand`；`check:layers` 无提示。
- 后端超长文件已拆分：excerpts / import / epub 的内联测试移入独立测试模块，epub URL 工具独立为 `epub_url.rs`。
- `ReaderPage.vue` 当前 **1400 行**，低于 1500 行阈值，仍有约 100 行缓冲；`check:structure` 无提示。后续若继续加阅读器功能，建议先抽出 locator 桥接。
- 写作目录已按 `documents.sort_order` 稳定排序，并支持侧栏拖拽重排（`documents_reorder`）；作品导出复用同一顺序。排序字段由 `0014_document_sort_order.sql` 增加并回填。
- 活动章节目录已改用 `documents_tree` 轻量接口，侧栏虚拟滚动 + 本地搜索，单作品上限 10000 章；回收站仍使用 `documents_list` 单次 500 条。
- 版本历史只展示摘要与 200 字预览，没有全文预览或行级 diff；版本全文属 W2，需新增 `documents_get_version` 类命令。
- 写作前端测试已补 `WriterPage` P0 组件测试，覆盖隐藏作品进入、删除前提交标题与 flush；`WriterDeskPage`、导入流程与 E2E 仍缺组件 / 集成测试。
- 备份恢复已实现完整 ZIP + 清单 + SHA-256 + 重启恢复；自动备份只在应用打开时运行且为全量复制，章节级 `.txt + .json` 快照已实现但尚无单章恢复 UI，也未做加密/增量。
- 全局搜索已实现 FTS5 trigram + 触发器；1–2 个字符回退 LIKE，标签、知识卡片与阅读标注尚未索引，正文每次保存会触发 FTS 重索引，长章节需关注写入成本。

## 5. 验证基线

2026-12-08 全量基线（W1 P0–P4b、DOCX/追加导入、M5 备份与搜索）：

- 前端：70 个测试文件，363 个用例通过。
- Rust：223 个测试通过。
- `pnpm typecheck`、`pnpm lint`、`pnpm build`：通过。
- `pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`：0 个错误，0 个提示。
- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`：通过。

2026-12-08 P0 定向验证：新增 `writer-workspace-reorder`、`writer-sidebar-drag`、`writer-work-export-order`、`writer-page-p0` 4 个前端测试文件（10 个用例），覆盖拖拽排序、导出顺序、隐藏作品进入、删除前提交标题与 flush；`cargo test --lib document` 35 个通过。

2026-12-08 P1 定向验证：新增 `context-menu`、`writer-sidebar-menu`、`writer-chapter-export`、`writer-chapter-export-dialog`、`writer-work-card-menu` 5 个前端测试文件（14 个用例），并补 `documents_export_text` Rust 测试。

2026-12-08 P2 定向验证：新增 `use-drag-sort` 测试文件（5 个用例），覆盖顺序计算、列表隔离、canDrag、拖到自身与高亮清理；章节侧栏与作品排序页迁移后原拖拽测试保持通过。

2026-12-08 P3 定向验证：新增 `documents_tree` 轻量目录、`writer-sidebar-virtual` 虚拟列表与 `writer-work-export-folder` 分批导出测试；`documents` Rust 测试 13 个通过；整本导出改用目录接口，取消 500 章硬拒绝，分章导出按 20 章分批写入，上限 5000 个文件 / 200 MB。

2026-12-08 P4a 定向验证：新增 `writer_import` Rust 测试（TXT / Markdown / GB18030 / 事务提交 / 回滚）与 `writer-import` 前端 service 测试；码字台导入改为整书解析、章节拆分与事务落库。

2026-12-08 P4b 定向验证：新增 EPUB spine 正文提取测试（目录标题、段落、脚本过滤、图片 warning）与 EPUB 写作导入测试；`epub.rs` 拆出 `epub_content.rs`，避免单文件超过 800 行。

2026-12-08 DOCX 导入定向验证：新增 DOCX 标题/加粗/图片 warning/无标题单章测试与写作导入测试；`docx.rs` 独立解析 `word/document.xml`，不执行宏或外部关系。

2026-12-08 追加导入定向验证：新增 `writer_import_append` 事务追加测试、非法章节回滚测试与前端 append service 测试；写作页工具栏可把整本追加到当前作品末尾。

2026-12-08 M5 备份恢复定向验证：新增 `backup` Rust 测试（创建、检查、准备恢复、应用待恢复包、安全副本、非法目标路径）与 `settings-backup` 前端 service 测试；设置页可创建完整 ZIP 并从备份恢复。

2026-12-08 M5 全局搜索定向验证：新增 `search` Rust 测试（1–2 字 LIKE、3 字 trigram、更新触发器、软删除过滤、超长查询）与 `search-service` 前端 service 测试；侧栏新增搜索入口与 `/search` 页面。

2026-12-08 自动备份定向验证：新增自动备份命名与保留轮转 Rust 测试、`settings-backup` 自动备份映射测试与 `backup-preferences` 归一化测试；设置页支持目录、频率、保留份数与最近备份时间。

2026-12-08 章节快照定向验证：新增 `document_snapshots` Rust 测试（TXT+JSON、节流、强制快照、保留清理）与前端 snapshot service 测试；自动保存成功后节流快照，关闭/离开/删除前强制快照。

每次修改后以实际命令输出为准，不沿用本文件的旧结果。

## 6. 文档漂移提醒

- 本次已修正：基线提交、工作区状态、M4 / W1 状态、写作技术债、定向测试结果；并同步 `WRITER.md`、`FRONTEND.md`、`ROADMAP.md`、`ADR/0008-writer-works-and-memos.md` 与 `DATABASE.md` 的写作现状。
- `docs/FRONTEND.md` 中的 `useWriterStore` 已标注为规划；M4 使用 `WriterPage` + feature composable 管理页面状态，不提前引入全局 Store。
- 写作前端模块清单已按实际代码更新为 `useWriterWorkspace` / `useWriterAutoSave` / `useWriterTypography` / `useWriterFonts` / `useWriterViewSettings` / `useWriterSidebarFolds`，组件清单同步为 `WriterSettingsPanel.vue` 等现有文件，不再保留 `WriterTypographyPanel.vue`、`WriterMorePanel.vue`。
- `WRITER.md` 已修正作品彻底删除、首次快照与图片导出提示三处与代码不一致的表述；章节排序、隐藏作品进入、删除前保存、右键菜单、单章导出、通用拖拽、长目录、整书导入（TXT / MD / EPUB / DOCX）与追加续写已按 P0–P4b 及导入增强修复并同步。剩余限制为活动目录 10000 章上限、回收站 500 条、单文件导出 5 MB、版本全文预览，以及写作导入暂不支持 PDF。
- `ROADMAP.md` 已修正 W1 仍写「待提交」以及「V1 不新增 migration」的旧说法：W1 已提交，作品层、分组、字数口径、字体与章节排序分别对应 `0010`–`0014` migration。
- 发现文档与代码不一致时，先指出，再更新文档；不要按过时文档改代码。

## 7. 维护规则

- 每个里程碑完成、重大重构完成或平台策略变化后更新本文件。
- 不写按日期的排障日记；历史细节交给 Git 和 `docs/validation/`。
- “规划中 / 后续 / 待接入”不等于已实现。
- 新增功能后同步更新对应专题文档、`ROADMAP.md` 与本文件。
