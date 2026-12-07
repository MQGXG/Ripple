# 当前状态（AI / 开发者必读）

> 更新时间：2026-12-07
> 基线提交：`f37bb2c`
> 当前阶段：Windows V1；M3 已完成，M4 方案设计完成、待实现，M5 未开始
> 工作区状态：干净；阅读器收尾拆分已提交（页面动作 / 生命周期 / 切书 / 状态遮罩 / 搜索与书签派生）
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
| M4 写作系统 | 方案已定，待实现 | `WriterPage.vue` 仍为占位空状态；TipTap 未安装；无 document repository / service / command；`documents` 等表仅存在于初始 migration。V1 方案见 [WRITER.md](WRITER.md)、[DATABASE.md](DATABASE.md)、[IPC_API.md](IPC_API.md)、[FRONTEND.md](FRONTEND.md)：不新增 migration，先完成 repository / application / command，再接入编辑器；源码模式与 CodeMirror 延后 |
| M5 搜索、备份与发布 | 未开始 | 无全局搜索 service / command / FTS migration；无 backup service / command；`search_history`、`backup_records` 表尚未使用；Windows 安装包与升级验证未完成 |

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

- `documents`、`document_folders`、`document_versions`、`document_assets`：M4 使用；当前仍无业务实现，方案已定，待实现。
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

## 5. 验证基线

以下为 2026-12-07 在当前工作区的实际结果：

- 前端：43 个测试文件，252 个用例通过。
- Rust：148 个测试通过。
- `pnpm check:theme`：通过。
- `pnpm check:structure`：0 个错误，0 个提示。
- `pnpm check:layers`：0 个错误，0 个提示。

每次修改后以实际命令输出为准，不沿用本文件的旧结果。

## 6. 文档漂移提醒

- 本次已修正：基线提交、工作区状态、`ReaderPage.vue` 行数、M4 当前状态、`docs/TESTING.md` 测试文件数与 IPC 写作命令标记；并同步 PRD / ACCEPTANCE / BACKEND / RISKS / SECURITY / STORAGE / BACKUP / UI_GUIDELINES / ARCHITECTURE 的 M4 范围与边界。
- `docs/FRONTEND.md` 中的 `useWriterStore` 仍为规划；M4 首版使用 `WriterPage` + feature composable 管理页面状态，不提前引入全局 Store。
- 发现文档与代码不一致时，先指出，再更新文档；不要按过时文档改代码。

## 7. 维护规则

- 每个里程碑完成、重大重构完成或平台策略变化后更新本文件。
- 不写按日期的排障日记；历史细节交给 Git 和 `docs/validation/`。
- “规划中 / 后续 / 待接入”不等于已实现。
- 新增功能后同步更新对应专题文档、`ROADMAP.md` 与本文件。
