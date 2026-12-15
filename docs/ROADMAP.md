# 里程碑与实施顺序

> 状态：V1.0 基线
> 读者：全体开发
> 上游：[PRD.md](PRD.md)
> 下游：[ACCEPTANCE.md](ACCEPTANCE.md)
>
> 阅读器的范围与优先级见 [READER_SCOPE.md](READER_SCOPE.md)，本文只保留里程碑顺序。

## 实施顺序

不要一开始同时铺开所有功能。按以下顺序推进：

1. **工程骨架**：Tauri 2、Vue 3、TypeScript、基础 UI、IPC。
2. **本地资料库**：SQLite、migration、路径管理、文件存储。
3. **书籍导入**：先打通一个完整导入流程，再扩展格式。
4. **阅读器**：EPUB 与 PDF 分别实现，抽象统一定位接口。
5. **阅读标注**：进度、书签、高亮、批注、摘录。
6. **写作系统**：TipTap、文档持久化、自动保存。
7. **知识整理**：笔记、标签、引用与关系。
8. **搜索**：结构化搜索与中文全文检索。
9. **备份恢复**：在数据模型稳定后实现。
10. **发布打磨**：性能、错误处理、Windows 安装与升级。

## M0：工程初始化

> 进度：M0.1–M0.4 已完成（依赖、入口、Router、Pinia、Tailwind、IPC 往返、图标、SQLx、初始 migration、错误结构、日志、资料库目录、文件存储服务、DTO / events / tasks / protocol 分层）。M0.5–M0.6 待做。

- 初始化 Tauri 2 + Vue 3 + TypeScript + Vite。
- 配置 Tailwind CSS、Pinia、路由。
- 建立前后端目录结构。
- 配置 Rust 日志和统一错误处理。
- 建立 Windows 开发与打包流程。
- 配置 lint、format 和测试。
- M0 spike 记录见 [SPIKES.md](SPIKES.md)；中文 IME 与 Markdown 往返调整到 M4 阶段 5 作为门禁执行，不在 M0 阻塞；自定义节点、IPC 往返与 E2E 可行性按 SPIKES 现状继续跟踪。

**验收**：Windows 开发环境可启动，前后端 IPC 可通信。

## M1：数据库与资料库

> 进度：SQLite 连接池与初始 migration 已在 M0 完成。书籍、书籍文件与章节仓储的读取/写入/软删除已就绪，`books_get` / `books_update` / `books_delete` / `books_get_chapters` 已接通并有测试覆盖；`book_files` 与章节批量写入等待 M2 导入编排接入。S1-1 EPUB 引擎选型（V1 采用 epub.js，见 [ADR 0006](ADR/0006-epub-engine.md)）、S1-3 资源协议（见 [ADR 0007](ADR/0007-asset-protocol.md)）与 S1-4 SQLx 查询模式（见 [DATABASE.md](DATABASE.md) 第 10 节）已完成，S1-2、S1-5 待做。

- 建立 SQLite 连接池。
- 配置连接级 PRAGMA。
- 编写初始 migration。
- 实现书籍与文件元数据 repository。
- 实现资料库路径管理。
- 实现书籍列表与基础 UI。
- 完成 S1-1 EPUB 兼容性、S1-2 中文分词、S1-3 资源协议、S1-4 SQLx 校验、S1-5 WAL 备份五个 spike，见 [SPIKES.md](SPIKES.md)。

**验收**：数据库初始化稳定，书籍元数据可持久化。

## M2：书籍导入与阅读

> 进度：M2.1 EPUB 导入闭环已完成（见 [导入验证记录](validation/m2-import-epub/README.md)）；M2.2 最小 EPUB 阅读器已完成（见 [阅读器验证记录](validation/m2-reader-epub/README.md)）；M2.3 TXT / Markdown 导入与文本阅读已完成（见 [TXT 验证记录](validation/m2-txt-import/README.md)）；M2.4 PDF 导入与阅读已完成（见 [PDF 验证记录](validation/m2-pdf-import/README.md)）；M2.5 书签与最近阅读已完成（见 [书签验证记录](validation/m2-bookmarks-recent/README.md)）；书籍详情 / 元数据编辑 / 删除与任务中心已完成（见 [详情与任务验证记录](validation/m2-book-detail-tasks/README.md)）；首页总览重构已完成（见 [首页验证记录](validation/p1-home/README.md)）。M2 验收项已完成，下一步进入 M3 标注与知识整理。

- 实现文件选择和导入任务。
- 实现 EPUB、PDF、TXT、Markdown 解析与阅读。
- 实现目录、进度和最近阅读。
- 实现书签。
- 加入导入错误与进度反馈。

**验收**：能导入并阅读首批支持格式，重启后恢复进度。

## M3：标注与知识整理

> 进度：M3.1 EPUB 高亮与批注已完成，见 [高亮验证记录](validation/m3-highlights/README.md)；M3.2 摘录与知微入口已完成，见 [摘录与知微验证](validation/reader-excerpts/README.md)；M3.3 摘录标签、知微筛选与摘录搜索已完成，见 [摘录标签验证](validation/reader-tags/README.md)；独立笔记、笔记标签与筛选已完成，见 [笔记验证](validation/reader-notes/README.md)；笔记引用摘录与来源回溯已完成，见 [引用验证](validation/reader-citations/README.md)。

- 实现高亮与批注。
- 实现摘录。
- 实现笔记与标签。
- 建立来源定位与关联关系。

**验收**：阅读内容可以转为可追溯的摘录和笔记。

## M4：写作系统

> 进度：M4.1 基础闭环与 M4.2 版本 / 图片 / 回收站主链路已实现并提交（`c9dadea`）；W1-A / W1-B / W1-C（`fe667c1`）及后续 P0–P4b、W2a / W2b / W2c-1、W1-D 备忘录、W1-E 角色、W1-F 伏笔与 W3 分类大纲第一期已提交；2026-12-11–12 又完成 DOCX 导出 / 导入增强、EPUB 导出、备忘录 DOCX / EPUB、分批导入、书库原文件导出、首页继续写作与 UI 缩放调整，当前基线 `d823407`（2026-12-14），发布准备改动已提交、工作区干净；系统真机冒烟与安装包验证待补。S0-1 / S0-2 正式样本、验证记录归档与最终验收待补。M4 首版未新增 migration；作品层、作品分组、字数口径、字体、章节排序、码字会话、备忘录、角色与大纲在后续阶段先后新增 `0010`–`0014`、`0016`–`0026` migration（其中 `0015` 为搜索 FTS，属 M5）。源码模式与 CodeMirror 仍延后。

- 集成 TipTap 3，封装在 `EditorAdapter` 后；源码模式与 CodeMirror 延后。
- 实现文档与文件夹 CRUD、移动、软删除、恢复与彻底删除。
- 实现自动保存、保存状态与 `revision` 乐观并发控制。
- 实现基础版本历史：初始版本、手动快照、10 分钟自动快照、恢复生成新版本。
- 实现 Markdown 导入与导出，无法转换的语法显式提示。
- 实现文档图片写入 `library/attachments/` 与 `document_assets`，彻底删除时按引用计数清理。

**验收**：文档可创建、编辑、保存、重新打开，内容不丢失；版本可恢复；Markdown 与图片主路径可用。

### M4 后续升级（W1–W5）

> 排期只表示顺序，不等于已承诺交付。W3 需要 ADR + migration；W4 需要 ADR；W5 统一走设置开关，默认关闭。

| 阶段 | 内容 | 状态 |
|---|---|---|
| W1-A | 自动保存数据安全：切换文档 / 关窗 / 失焦 / 恢复前 flush，旧请求不污染新文档 | 已实现并提交（`fe667c1`），待手动冒烟 |
| W1-B | 写作台完成度：三栏布局、状态栏、目录标签与折叠、排版设置、稿纸横线、专注 / 打字机 | 已实现并提交（`fe667c1`），待手动冒烟 |
| W1-C | 码字台：作品卡片墙、作品 CRUD、封面、卷 / 章 / 字数统计、作品分组、隐藏、排序页拖拽、批量、单文件 Markdown / Word（.docx）与分章 Markdown 导出、单章 TXT / Markdown / Word 导出、作品彻底删除、TXT / MD / EPUB / DOCX 整书导入（按章节拆分）、追加到现有作品 | 已实现并提交（`fe667c1`），DOCX 导出为后续新增，待手动冒烟 |
| W1-D | 备忘录：独立 `memos` 表、条目列表、富文本编辑器、备忘录回收 | 已实现，待真机冒烟；设计见 [ADR 0009](ADR/0009-writer-knowledge-domain.md) |
| W1-E | 角色：独立分组 / 角色表、别名识别开关、富文本简介、一句话简介、自定义属性、设定章节绑定、高亮色、标签、组内排序、回收站、全局搜索、写作页侧栏面板、正文高亮、出场统计与 2D 关系图 | 已实现，待真机冒烟；设计见 [ADR 0009](ADR/0009-writer-knowledge-domain.md) |
| W1-F | 伏笔：独立 `writer_foreshadows` 表、未埋 / 已埋 / 已回收状态、埋下与回收位置锚点、侧栏面板与正文右键菜单、统一回收站第四分区 | 已实现并提交（`dc29ce1`），待真机冒烟；ADR 0009 中的 `type` 字段与标签关联未落地 |
| W2 | 版本全文预览 + 行级 diff + 安全恢复；历史设置、占用统计与自动清理；帧回放 | 部分完成：W2a / W2b / W2c-1 已实现；W2c-2 / W2c-3 逐字回放未开始 |
| W3 | Beat / 大纲模式；新增 ADR 与 migration | 第一期已落地：`documents.outline_kind` 分类大纲 + 侧栏大纲页签，见 [ADR 0011](ADR/0011-outline-documents.md)；树形大纲与剧本结构见 [ADR 0010](ADR/0010-script-mode-and-structure-view.md)（提议） |
| W4 | 剧本模式：`project_type` + slugline + decoration，仍存普通段落 | 未开始；适用电影 / 电视 / 竖屏短剧 / 连续剧，边界与数据模型见 [ADR 0010](ADR/0010-script-mode-and-structure-view.md)（提议） |
| W5 | 增强包：写作氛围、AI 创作、内容组织与统计、手机预览、i18n | 未开始 |

W5 的语言清单固定为 `zh-CN`、`en`、`zh-Hant`、`ja`、`ko`、`ru` 六种一起上；V1 只显示 `zh-CN`，但 W1 先埋轻量 `t()`，避免之后整体重构。AI 能力必须可选、默认关闭，离线写作与保存不依赖 AI；手机预览只是预览面板，不代表移动端支持。

**W1 收尾 P0 与剩余缺口**

- 已修复：章节目录按 `documents.sort_order` 稳定排序并支持侧栏拖拽，作品导出复用同一顺序；隐藏作品可从码字台进入写作页；删除章节前先提交标题并 `flush` 正文。
- 已修复：共享右键菜单与单章导出 TXT / MD / DOCX；通用 `useDragSort`；`documents_tree` 轻量目录、侧栏虚拟滚动与本地搜索，整本导出取消 500 章硬拒绝。
- 已修复：写作导入 TXT / MD / EPUB / DOCX 由 Rust 解析、按章节拆分，并在事务内创建作品、章节与初始版本；写作页可把整本追加到现有作品末尾。
- 剩余：写作导入的 PDF；回收站单次最多 500 条；Markdown 单文件导出上限 5 MB（DOCX 导入导出另有单文件 / 总量上限）；活动目录单作品上限 10000 章；`WriterDeskPage` 导入流程与 E2E 仍缺测试。

## M5：搜索、备份与发布

- 统一搜索：**已实现 FTS5 trigram + 触发器**，覆盖书籍、书库章节、写作章节、备忘录、角色、摘录与笔记；1–2 字回退 LIKE。
- 中文检索策略：当前使用 trigram；二元索引、标签与阅读标注索引仍待补；知识卡片按 [ADR 0012](ADR/0012-knowledge-cards-deferred.md) 延后，不进入 V1 索引范围。
- 备份、校验和恢复：**已实现完整备份与恢复**（SQLite 快照 + `library/` + SHA-256 清单 + 重启应用 + 安全副本）；自动备份支持目录、频率、保留份数与最近备份时间，按 `ripple-auto-*.zip` 轮转；章节级 `.txt + .json` 快照支持开关、频率、保留与关闭/离开/删除前强制快照。加密、增量与单章快照恢复 UI 未实现。
- 端到端测试：未完成。
- Windows 安装包和发布检查：**发布准备中**。版本已升至 `1.0.0`，[RELEASE.md](RELEASE.md) 记录门禁、安装 / 升级 / 卸载验证与手动冒烟清单；`pnpm tauri build --no-bundle` 已产出 `ripple.exe`，Inno Setup 7 品牌化安装包可通过 `pnpm installer` 生成，但 MSI / NSIS 安装包因构建机下载 WiX 超时尚未产出，也未在干净环境完成安装验证。

**验收**：核心工作流完整，备份可恢复，Windows 安装包可交付。

## 周期估算

由一名熟悉 Vue、Rust 和 Tauri 的开发者完成：

| 口径                                         | 估算           |
| -------------------------------------------- | -------------- |
| 乐观（顺利、UI 简化）                        | 18–26 个工作日 |
| 现实（含阅读器兼容、中文搜索、备份恢复打磨） | 30–45 个工作日 |

该数字仅用于排期起点，不是交付承诺。EPUB/PDF 兼容性、中文搜索和备份恢复可能显著增加工作量。
