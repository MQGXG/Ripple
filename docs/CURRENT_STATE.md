# 当前状态（AI / 开发者必读）

> 更新时间：2026-12-07
> 基线提交：`65abc28`
> 当前阶段：Windows V1；M3 已完成，M4 / M5 未开始
> 工作区状态：阅读器拆分尚未提交（Header / Footer / RulerOverlay / TextBody / Viewport / 命令清单 / 面板状态）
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
| M4 写作系统 | 未开始 | `WriterPage.vue` 仅为占位空状态；TipTap 未安装；无 document repository / service / command；`documents` 等表仅存在于初始 migration |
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

- `documents`、`document_folders`、`document_versions`、`document_assets`：M4 使用，目前无业务实现。
- `knowledge_cards`、`relations`：知识卡片与关系尚未实现。
- `attachments`：通用附件仅建表，暂无读写代码。
- `search_history`：全局搜索未实现。
- `backup_records`：备份未实现。
- `tags` 目前随摘录 / 笔记写入，没有独立的标签 CRUD。

## 4. 已知技术债

- `src/features/reader/pages/ReaderPage.vue` 约 1920 行，超过 1500 行阈值；已拆出 `ReaderHeader`、`ReaderFooter`、`ReaderRulerOverlay`、`ReaderTextBody`、`ReaderViewport` 与命令/面板 composable，拆分仍在进行。
- `src-tauri/src/application/excerpts.rs` 966 行、`application/import.rs` 820 行、`infrastructure/parsers/epub.rs` 928 行，超过 800 行阈值。
- `tests/integration/` 为空，缺少集成测试；当前没有 E2E。
- 少量页面仍直接调用 `invokeCommand`，未完全收口到 feature service。
- `docs/validation/reader-refactor/smoke.md` 中大量手动冒烟项仍为“未测”。
- 前端仍有文件直接导入 `@tauri-apps/*`，平台适配层尚未集中。

## 5. 验证基线

以下为 2026-12-07 在当前工作区的实际结果：

- 前端：39 个测试文件，240 个用例通过。
- Rust：148 个测试通过。
- `pnpm check:theme`：通过。
- `pnpm check:structure`：0 个错误，4 个提示（超长文件）。
- `pnpm check:layers`：0 个错误，18 个提示（平台适配未收口）。

每次修改后以实际命令输出为准，不沿用本文件的旧结果。

## 6. 文档漂移提醒

- `README.md` 曾写“正在推进 M4 写作系统”，实际 M4 尚未开始。
- `docs/TESTING.md` 曾写“前端仅 5 个测试文件”，实际为 36 个。
- `docs/FRONTEND.md` 仍把部分 Store / composable 描述为“规划”，实际已有 `useReaderStore` 与阅读器 composable。
- 发现文档与代码不一致时，先指出，再更新文档；不要按过时文档改代码。

## 7. 维护规则

- 每个里程碑完成、重大重构完成或平台策略变化后更新本文件。
- 不写按日期的排障日记；历史细节交给 Git 和 `docs/validation/`。
- “规划中 / 后续 / 待接入”不等于已实现。
- 新增功能后同步更新对应专题文档、`ROADMAP.md` 与本文件。
