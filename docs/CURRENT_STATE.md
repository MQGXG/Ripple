# 当前状态（AI / 开发者必读）

> 更新时间：2026-12-07
> 基线提交：`8dbea8c`
> 当前阶段：Windows V1；M3 已完成，M4 主链路已提交并进入 W1 写作台升级（版本预览 / 大纲 / 剧本 / 增强包未开始），M5 未开始
> 工作区状态：W1-A / W1-B / W1-C 存在未提交改动（自动保存切换保护、状态栏、目录标签与折叠、三栏布局、写作设置抽屉、字体导入、光标颜色、排版与稿纸横线、专注 / 打字机、作品层、码字台分组 / 隐藏 / 拖拽排序 / 批量 / 导出 / 彻底删除 / md-txt 导入、封面悬停统计）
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
| M4 写作系统 | W1 升级中 | 已接入 document repository / application / DTO / command、前端 service / Zod、TipTap 3、Writer 页面、自动保存与 revision 冲突、文件夹、文档 CRUD、版本、图片、回收站、Markdown 导入导出。W1-A 完成切换 / 关窗 / 失焦保存保护；W1-B 已加状态栏、章节 / 回收站标签、排版设置（字体 / 稿纸横线）、三栏写作台、专注 / 打字机；W1-C 已加 `writer_works` 作品表、`writer_work_groups` 作品分组、码字台作品卡片墙、新建 / 编辑作品、封面、悬停统计、隐藏、排序页拖拽、批量操作、单文件 / 分章导出、彻底删除、md/txt 拖拽导入、作品回收与按作品统计。写作页为隐藏全局导航的全屏工作台，左栏含章节 / 大纲 / 角色 / 伏笔标签，顶部支持目录折叠；「更多」抽屉提供系统时间、底部信息栏、码字速度、目录自动定位与稿纸线条设置；默认行宽升级为 1400。写作设置已合并为单抽屉分页（字体 / 光标 / 排版 / 稿纸 / 显示），支持 TTF / OTF 本地字体导入（最多 5 个，存于资料库 fonts/）、字体加粗、字间距、光标颜色、四种线条类型、自定义线条颜色与透明度。版本全文预览与行级 diff 属 W2，大纲属 W3，剧本与增强包属 W4 / W5，备忘录属 W1-D（未开始） |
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

## 5. 验证基线

以下为 2026-12-07 在当前工作区的实际结果：

- 前端：52 个测试文件，310 个用例通过。
- Rust：199 个测试通过。
- `pnpm check:theme`：通过。
- `pnpm check:structure`：0 个错误，0 个提示。
- `pnpm check:layers`：0 个错误，0 个提示。

每次修改后以实际命令输出为准，不沿用本文件的旧结果。

## 6. 文档漂移提醒

- 本次已修正：基线提交、工作区状态、`ReaderPage.vue` 行数、M4 当前状态、测试基线、IPC 写作命令状态；并同步 PRD / ACCEPTANCE / BACKEND / RISKS / SECURITY / STORAGE / BACKUP / UI_GUIDELINES / ARCHITECTURE / DEPENDENCIES 的 M4 实现状态。
- `docs/FRONTEND.md` 中的 `useWriterStore` 仍为规划；M4 首版使用 `WriterPage` + feature composable 管理页面状态，不提前引入全局 Store。
- 写作前端模块清单已按实际代码更新为 `useWriterWorkspace` / `useWriterAutoSave` / `useWriterTypography` / `useWriterFonts` / `useWriterViewSettings` / `useWriterSidebarFolds`，不再列出未实现的 `FolderTree.vue`、`DocumentList.vue`、`useWriterDocuments.ts` 等。
- 发现文档与代码不一致时，先指出，再更新文档；不要按过时文档改代码。

## 7. 维护规则

- 每个里程碑完成、重大重构完成或平台策略变化后更新本文件。
- 不写按日期的排障日记；历史细节交给 Git 和 `docs/validation/`。
- “规划中 / 后续 / 待接入”不等于已实现。
- 新增功能后同步更新对应专题文档、`ROADMAP.md` 与本文件。
