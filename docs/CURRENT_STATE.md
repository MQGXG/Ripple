# 当前状态（AI / 开发者必读）

> 更新时间：2026-12-15
> 基线提交：`d823407`
> 当前阶段：Windows V1 发布准备（1.0.0）；M2 / M3 完成，M4 主链路与 W1–W3 第一期完成，M5 搜索、完整备份恢复、自动备份与章节快照已实现；剩余 W3 树形大纲 / 脑图、W4 剧本、W5 增强包、M5 加密 / 增量备份与单章快照恢复 UI，以及系统真机冒烟与安装包安装 / 升级 / 卸载验证
> 工作区状态：2026-12-15 多轮改动尚未提交；项目许可证已切换为 GPL-3.0-only（ADR 0016）；系统手动冒烟与安装包验证仍未完成
>
> 本文件只回答“现在做到哪”，不替代 [ROADMAP.md](ROADMAP.md) 与验证记录。
> 判断功能是否存在，以代码、migration 和测试为准；本文件与代码冲突时，先修正本文件。

## 1. 里程碑状态

| 里程碑              | 状态              | 说明                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------------- | ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M0 工程初始化       | 基本完成          | M0.1–M0.4 已完成，包含 Tauri 2、Vue 3、Vite、Tailwind、Pinia、Router、SQLx、初始 migration、统一错误、日志、资料库目录、文件存储、DTO / events / tasks / protocol 分层；M0.5–M0.6 在 ROADMAP 中仍标待做，具体项未展开                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| M1 数据库与资料库   | 基本完成          | SQLite 连接池、WAL、migration、书籍 / 文件 / 章节 / 分组 repository、路径安全、两阶段文件导入。未完成：S1-2 中文分词（当前用 trigram）、S1-5 WAL 一致性备份；FTS 索引已由 `0015_search_fts.sql` 建立                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| M2 导入与阅读       | 完成              | EPUB / PDF / TXT / Markdown / Word（.docx，转 EPUB）导入、去重、进度保存与恢复、最近阅读、书签、书籍详情、元数据编辑、删除与回收站、封面、分组、任务中心、首页总览                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| M3 标注与知识整理   | 完成              | 高亮、批注、摘录、摘录标签、摘录搜索、独立笔记、笔记标签、笔记引用摘录、来源回溯、阅读笔记、知微页                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| M4 写作系统         | W1–W2c-1（含 W1-D、W1-E）与 W3 分类大纲第一期已实现，待冒烟 | 已接入 document repository / application / DTO / command、前端 service / Zod、TipTap 3、Writer 页面、自动保存与 revision 冲突、文件夹、文档 CRUD、版本、图片、回收站、Markdown 导入导出。W1-A 完成切换 / 关窗 / 失焦保存保护；W1-B 已加状态栏、章节 / 回收站标签、排版设置（字体 / 稿纸横线）、三栏写作台、专注 / 打字机；W1-C 已加 `writer_works` 作品表、`writer_work_groups` 作品分组、码字台作品卡片墙、新建 / 编辑作品、封面、悬停统计、隐藏、排序页拖拽、批量操作、单文件 Markdown / Word（.docx）、分章导出、彻底删除、TXT / MD / EPUB 整书导入、作品回收与按作品统计。写作页为隐藏全局导航的全屏工作台，左栏含章节 / 大纲 / 角色 / 伏笔标签，顶部支持目录折叠；「更多」抽屉提供系统时间、底部信息栏、码字速度、目录自动定位与稿纸线条设置；默认行宽升级为 1400。写作设置已合并为单抽屉分页（字体 / 光标 / 排版 / 稿纸 / 显示），支持 TTF / OTF 本地字体导入（不限数量与大小，存于资料库 fonts/）、字体加粗、字间距、光标颜色、四种线条类型、自定义线条颜色与透明度。W2a 已实现版本全文预览、与当前正文对比和安全恢复（恢复前自动保存当前正文快照）；W2b 已实现历史设置、占用统计与自动版本清理，W2c-1 已实现帧回放（时间轴、播放、跳转、只读可复制预览），W2c-2 / W2c-3 逐字回放暂缓，大纲属 W3，剧本与增强包属 W4 / W5，W1-D 备忘录已实现独立 `memos` 表、`/writer/memos` 瀑布流卡片墙与页码分页、大尺寸弹窗编辑（含不含图片的富文本工具栏）、单条 Markdown / TXT 导出、单文件导入、回收站与自动保存，待真机冒烟。W1-E 角色切片已实现 `writer_character_groups` / `writer_characters` 独立表、分组 CRUD、角色 CRUD 与乐观锁、组内排序、回收站、标签关联、FTS 接入与写作页「角色」侧栏面板，待真机冒烟。W1 收尾 P0 已修复：隐藏作品可从码字台进入写作页；章节目录按 `documents.sort_order` 稳定排序并支持侧栏拖拽，作品导出复用同一顺序；删除章节前先提交标题并 `flush` 正文。P1 已接入共享右键菜单、章节菜单与单章导出 TXT / MD / DOCX。P2 已抽出共享 `useDragSort`，章节侧栏与作品排序页复用同一套拖拽逻辑。P3 已新增 `documents_tree` 轻量目录、侧栏虚拟滚动与本地搜索，整本导出改用目录接口并取消 500 章硬拒绝。P4a 已将码字台导入改为 Rust 解析 TXT / MD、按章节拆分，并在事务内创建作品、章节与初始版本；P4b 已补 EPUB spine 正文提取，图片与复杂样式降级为 warning；DOCX 导入已按 Heading 1 拆章，并支持 Title 标题、前言保留、列表编号与外部链接；写作页已支持把整本追加到现有作品末尾，排序从末尾继续。当前写作缺口见第 4 节技术债。 |
| M5 搜索、备份与发布 | 部分完成          | 备份恢复已实现：完整 ZIP（SQLite 快照 + `library/` + SHA-256 清单）、恢复前校验、暂存后重启应用、当前数据安全副本；自动备份支持目录、频率、保留份数与最近备份时间，按 `ripple-auto-*.zip` 轮转；章节级 `.txt + .json` 快照支持开关、频率、保留与关闭/离开/删除前强制快照。全局搜索已实现：FTS5 trigram + 触发器、书名/章节/写作正文/备忘录/角色/摘录/笔记，1–2 字回退 LIKE；写作页已提供按作品的全文搜索面板。加密/增量备份、单章快照恢复 UI、`backup_records` 与 Windows 安装包（含 Inno Setup 7 品牌化安装向导）已进入 1.0.0 发布准备（见 [RELEASE.md](RELEASE.md)），待干净环境安装验证                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |

## 2. 路线图之外的已完成能力

当前阅读器已明显超出 ROADMAP 的 M2 / M3 最小范围，额外完成：

- 阅读统计：阅读会话、时长、字数、页数、速度、目标、热力图、书籍统计。
- 码字统计：写作会话、今日 / 近 7 天 / 本月字数、码字时长、速度、连续天数、热力图、日历、时段与作品字数排行。
- 阅读背景：全局背景与按书覆盖。
- 应用外观：四种预设皮肤之外，可选择本地图片作为整个应用背景，并可更换或移除；阅读器与码字台各自支持「跟随应用外观 / 独立」两类外观，独立时可分别设置本页配色、浮层与侧栏颜色及 0%–100% 不透明度，码字台另支持独立背景图。
- 内容上色：术语组、分类开关、导入导出。
- 阅读器内搜索。
- 独立阅读窗、伴读窗、全局快捷键。
- 阅读尺、自动滚动、段落模式、RSVP 快读。
- 阅读器命令层、排版设置、章节规则。

这些能力不能反过来作为“多平台已完成”的依据；窗口、快捷键、资源协议仍是 Windows 桌面实现。

## 3. 未完成或尚未使用的数据能力

- `documents`、`document_folders`、`document_versions`、`document_assets`：M4 已接入，仍有手动冒烟与边缘用例待补。
- `knowledge_cards`、`relations`：V1 不开放（见 [ADR 0012](ADR/0012-knowledge-cards-deferred.md)），表结构保留为后续扩展点，当前无读写代码。
- `attachments`：通用附件仅建表，暂无读写代码。
- `search_history`：表已建，全局搜索已实现但暂不写入搜索历史。
- `backup_records`：表已建，备份恢复已实现但暂不写入备份记录。
- `tags` 目前随摘录 / 笔记 / 角色写入，只有 `tags_list` 使用统计，没有独立的标签 CRUD。

## 4. 已知技术债

- `tests/integration/` 为空，缺少集成测试；当前没有 E2E。
- `docs/validation/reader-refactor/smoke.md` 中大量手动冒烟项仍为“未测”。
- 平台适配已集中到 `src/platform/`，页面不再直接调用 `invokeCommand`；`check:layers` 无提示。
- 后端超长文件已拆分：excerpts / import / epub 的内联测试移入独立测试模块，epub URL 工具独立为 `epub_url.rs`。
- `ReaderPage.vue` 当前 **1450 行**，已抽出 `useReaderLocatorBridge`、`useReaderStoreSync`、`useReaderPdfEffects`；`WriterPage.vue` 当前 **1500 行**，均未超过 1500 行阈值（`WriterPage.vue` 恰好等于上限，继续加功能必须先拆分）。写作页表面样式已收到 `useWriterAppearance`，后续若继续加阅读器或写作功能，建议继续拆分页面编排 composable。
- `application/characters.rs` 已拆出 `character_inputs.rs`（输入校验与错误构造），当前 **470 行**；`check:structure` 现为 0 错误、0 提示。
- 前端产物中 `ReaderPage` 约 1.03 MB、`documentMarkdown` 约 527 kB，构建仅告警；epub.js / pdf.js 仍随阅读器分包加载，后续可按需拆分。
- 搜索与备份的 SQL 已从 application 下沉到 `search_repository.rs` / `backup_repository.rs`；`check:layers` 新增“application 不得直接编写 SQL”规则，CI 已启用 `STRICT_STRUCTURE=1` 与 `STRICT_LAYERS=1`。
- 备份恢复的目录重命名重试从 10 次 × 50ms 提升到 40 次 × 100ms，修复 Windows 全量测试中 `os error 5` 的偶发失败。
- 写作目录已按 `documents.sort_order` 稳定排序，并支持侧栏拖拽重排（`documents_reorder`）；作品导出复用同一顺序。排序字段由 `0014_document_sort_order.sql` 增加并回填。
- 活动章节目录已改用 `documents_tree` 轻量接口，侧栏虚拟滚动 + 本地搜索，单作品上限 10000 章；统一回收站浮层通过 `documents_list` 按章节 / 大纲分别请求，每类单次最多 500 条。
- 版本历史已支持全文预览、与当前正文的行级对比与安全恢复；恢复前会自动保存当前正文快照。仍缺版本全文搜索与容量超限的自动清理。
- 写作前端测试已补 `WriterPage` P0 组件测试，覆盖隐藏作品进入、删除前提交标题与 flush；`WriterDeskPage`、导入流程与 E2E 仍缺组件 / 集成测试。
- 备份恢复已实现完整 ZIP + 清单 + SHA-256 + 重启恢复；自动备份只在应用打开时运行且为全量复制，章节级 `.txt + .json` 快照已实现但尚无单章恢复 UI，也未做加密/增量。
- 全局搜索已实现 FTS5 trigram + 触发器；1–2 个字符回退 LIKE。备忘录已由 `0018_memos_fts.sql` 接入 `search_memos`，标签、知识卡片与阅读标注尚未索引；正文每次保存会触发 FTS 重索引，长章节需关注写入成本。
- 备忘录（W1-D）已实现独立表、瀑布流页面、弹窗富文本工具栏（不含图片）、单条 Markdown / TXT 导出、单文件导入、全局搜索与页面组件测试；仍缺端到端（E2E）覆盖，回收站与自动保存的组件级断言也仅覆盖主路径。
- 角色（W1-E）已实现独立表、分组、标签、FTS、侧栏面板、档案增强（一句话简介 / 别名识别开关 / 属性 / 设定章节绑定 / 高亮色）、写作编辑器正文高亮、按章节出场统计与 2D 角色关系图；角色卡片展示高亮色点、标签胶囊（最多两个，其余折叠为 `+N`）与「出场 N 次 · 涉及 N 章」，单击打开只读详情 `WriterCharacterDetailDialog`（头像与出场概况、一句话简介、分组、别名识别、标签、属性、设定大纲、高亮色，以及出场记录 / 角色关系联动），详情内「编辑角色」才进入表单、保存后回到详情，右键菜单与 `＋` 新建仍直接编辑；已支持右键菜单（编辑 / 打开设定大纲 / 出场记录 / 删除），出场记录可点击跳转对应章节，角色档案可在绑定已保存后直接打开设定大纲，绑定选择器支持搜索与状态提示，编辑弹窗的分组改为独立选择弹窗并支持原地新建分组；关系称谓已升级为双向（A 对 B / B 对 A），关系卡片展示双向称谓与描述，图上称谓贴近被称呼的一方。仍缺伏笔联动、角色卡片导出、3D 关系 / 脑图与 E2E，拖拽排序的失败回滚仅有 service / composable 级覆盖。
- 大纲（W3 第一期）已实现：`documents.outline_kind` 承载作品 / 分卷 / 章节 / 灵感 / 其他分类，「角色设定」由角色绑定的大纲文档自动汇总；侧栏「大纲」标签提供分类筛选、计数、字数与更新时间，新建时选择标题与分类并直接进入编辑；大纲删除后进入统一回收站浮层的「大纲」分区，可恢复或彻底删除，章节回收站不再混入大纲；章节与大纲是两个独立集合，章节视图只按 `outline_kind IS NULL` 判断，绑定角色不会改变章节归属，大纲文档不计入全书字数与作品统计。树形大纲、脑图与剧本结构尚未实现。
- 章节 / 大纲 / 角色 / 伏笔回收站已统一为写作页浮层 `WriterTrashDialog`：侧栏「⋯ → 回收站」、大纲面板右上角「回收站」、角色面板「更多 → 回收站」、伏笔面板「回收站」都打开同一浮层并预选类型；浮层按「章节 / 大纲 / 角色 / 伏笔」分区显示计数，支持恢复与二次确认彻底删除，恢复后只刷新对应模块。原有的章节侧栏回收站视图、大纲面板内回收站与角色面板内回收站已移除。
- 伏笔（W1-F）已实现独立 `writer_foreshadows` 表、`unplanted / planted / recovered` 状态、状态筛选与搜索、埋下 / 回收正文位置锚点、乐观锁更新与统一回收站第四分区；正文右键菜单提供剪切 / 复制 / 粘贴 / 全选 / 伏笔，选「伏笔」会切到侧栏伏笔页签并以当前选区预填埋下位置。位置锚点只校验文档存在且属于当前作品；ADR 0009 中的 `type` 字段与标签关联本期未落地。
- 剧本模式与大纲树 / 脑图尚未实现；树形与剧本结构方向记录在 [ADR 0010](ADR/0010-script-mode-and-structure-view.md)（提议），第一期分类大纲的实现依据见 [ADR 0011](ADR/0011-outline-documents.md)。角色与伏笔继续按 `work_id` 共用，不建剧本专用副本。
- DOCX 导出已覆盖单章、多章合并与整本作品，但格式 warning 只能在 Rust 渲染后、文件写出时汇总，界面在导出完成后提示，无法像 Markdown 一样在导出前确认；Microsoft Word 已实际打开验证通过，WPS 未安装、尚未验证。页眉页脚、页码、目录域、脚注、批注、公式、文本框与分栏不在 V1 范围。

## 5. 验证基线

2026-12-15 项目许可证由 MIT OR Apache-2.0 切换为 GPL-3.0-only（配置与文档，未改业务代码、IPC 契约与数据库）：

- 新增 [ADR 0016](ADR/0016-license-policy-gpl.md)，将 [ADR 0013](ADR/0013-license-policy.md) 标记为已被取代；目标为防止衍生作品闭源分发，GPLv3 与现有 Apache-2.0 等依赖兼容。
- 根目录 `LICENSE` 与 `src-tauri/LICENSE` 改为 GNU GPL v3 全文（与 gnu.org 官方文本 SHA-256 一致），删除 `LICENSE-MIT` / `LICENSE-APACHE`。
- `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 的 license 字段改为 `GPL-3.0-only`；`LICENSE` 仍作为 Tauri `licenseFile`。
- 同步 README、THIRD_PARTY_NOTICES、DEPENDENCIES、RELEASE、AGENTS 与 ADR 0005：明确项目自身为 GPL-3.0-only，第三方依赖继续按宽松许可审计并禁止 GPL / AGPL 依赖。
- 验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（154 文件 / 867 用例）、`pnpm build`（仅既有 >500 kB 分包告警）、`pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`、`cargo fmt --check`、`cargo test`（372 通过 / 1 忽略）、`cargo clippy --all-targets -- -D warnings` 全部通过。
- 旧版本已按 MIT / Apache-2.0 发布的代码仍受旧许可约束，本次变更仅对后续版本生效。

2026-12-15 系统数据 / 旧资料库清理增加 Windows 删除重试（后端 + 文档，未改 IPC 契约与数据库）：

- CI 失败用例：`application::system_migration::tests::schedules_old_system_cleanup_without_touching_library` 断言旧 `database` 目录已删除失败。根因是 Windows 上 SQLite 连接池关闭后 WAL / 数据库文件句柄可能延迟释放或被杀毒软件短暂占用，单次 `remove_dir_all` 偶发失败，清理标记保留、目录仍在。
- 修复：`location.rs` 新增 `remove_dir_all_with_retry`（20 次 × 100ms，`NotFound` 直接视为成功），`run_system_cleanup` 与 `run_library_cleanup` 均复用；与备份恢复的 `rename_with_retry` 同一处理思路。
- 验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 通过（本地复跑确认；CI 需重新触发确认）。

2026-12-15 修复作品排序与章节拖拽在桌面端无法拖动（纯前端 + 文档，未改 IPC 契约与数据库）：

- 根因：`useDragSort` 依赖 HTML5 `dragstart` / `dragover` / `drop`；Windows WebView2 在 Tauri 启用原生文件拖放（默认 `dragDropEnabled: true`）时会拦截页面 HTML5 拖拽事件，因此排序页与章节侧栏拖拽在真机不生效。
- 修复：重写 `src/composables/useDragSort.ts` 为指针事件实现（pointerdown / pointermove / pointerup，5px 拖动阈值，`document.elementFromPoint` 命中 `[data-drag-sort-id]`，拖动时禁止文本选择、结束时拦截误触点击、可注入 `onDragMove` 做边缘自动滚动），保持只派发新顺序、由调用方持久化与失败回滚的契约。
- 接入：`WriterSortPage` 网格卡片与列表行、`WriterSidebar` 章节行改为 `data-drag-sort-id` + `@pointerdown`，移除 `draggable` 与 HTML5 事件；侧栏自动滚动改为 `onDragMove`；`WriterWorkCover` 图片标记 `draggable="false"`；排序页列表行补 `select-none`。
- 测试：重写 `tests/frontend/use-drag-sort.test.ts`（指针拖拽、阈值点击不排序、实例隔离、canDrag、拖回自身、样式恢复与点击拦截），更新 `writer-sidebar-drag.test.ts` 与 `writer-desk-layout.test.ts`（排序页列表指针拖拽调用 `reorderWriterDesk`）。
- 验证：前端 154 个测试文件 / 867 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。
- 说明：`WriterCharacterPanel` 的角色 / 分组拖拽仍为独立 HTML5 实现，尚未迁移到指针事件；真机若同样无法拖动需按同一方式处理。

2026-12-15 码字台列表视图、作品排序与回收站返回体验修复（纯前端 + 文档，未改 IPC 契约与数据库）：

- 视图偏好抽到 `useDeskLayout`（`ripple.writer.desk.layout`），码字台与作品排序页共用；作品排序页新增网格 / 列表切换按钮，列表视图显示类型、封面或分组标记、标题、作者、已隐藏标记与拖拽手柄，修复从列表进入排序页后被迫显示封面网格的问题。
- 作品回收站视图顶部新增可见的「返回码字台 / 作品回收站 / 总数」栏（带图标），不再只能通过「更多操作 → 返回码字台」返回；更多菜单文案改为「作品回收站」，回收站沿用当前视图与排序。
- 码字台切换视图 / 排序 / 分组时滚动回到顶部；新增列表视图下排序、写作入口进入作品、回收站返回与排序页视图同步测试。
- 验证：前端 154 个测试文件 / 865 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 书库导入入口位置调整（纯前端，未改 IPC 契约与数据库）：

- 书库网格视图的「＋ 导入书籍」虚线卡片从作品列表末尾移到首位，列表视图的导入按钮移到列表顶部，与码字台「新建作品」入口位置保持一致；不改变导入功能与拖放导入。
- 验证：`typecheck`、`lint`、`test`（154 文件 / 861 用例）、`build`、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 码字台分组改顶部筛选栏与网格 / 列表视图（纯前端 + 文档，未改 IPC 契约与数据库）：

- 分组重做：新增 `WriterGroupChip.vue`（胶囊筛选 + `⋯` 菜单改名/隐藏/解散 + 右键菜单）；移除 `WriterWorkGroupCard.vue`；码字台不再把分组作为封面卡片混入作品网格。顶部筛选栏提供「全部 / 未分组 / 各分组」+ 计数与「＋ 新建分组」，分组筛选可直接切换；隐藏分组同时隐藏其组内作品（`显示隐藏` 后一起出现），隐藏当前分组自动回到全部。
- 视图切换：新增列表视图 `WriterWorkRow.vue`（缩略封面、标题、作者、分组、卷/章/字数、更新时间、写作入口、作品菜单、批量选择、回收站恢复/彻底删除），顶部增加网格 / 列表图标按钮并持久化到 `localStorage`（`ripple.writer.desk.layout`）；排序、筛选、分批加载、批量模式与新建入口在两种视图中保持一致。
- 分组选择弹窗 `WriterWorkGroupPicker` 增加作品数量（含未分组）与按名称搜索；折叠「更多操作」中重复的新建分组入口，只保留筛选栏入口。
- 测试：更新 `docs/WRITER.md` 8.4、`docs/UI_GUIDELINES.md` 5.10；新增 `tests/frontend/writer-desk-layout.test.ts` 覆盖分类栏计数、隐藏分组语义、筛选直切、视图切换记忆、列表行操作与分组弹窗搜索。
- 验证：前端 154 个测试文件 / 861 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 码字台进入作品恢复上次章节（前端 + Rust 设置白名单 + 文档，未改 IPC 契约与数据库）：

- 现状核对：书库进入阅读器时 `ReaderPage` 已在 `afterOpen` 调用 `restoreProgress()`，按 `reading_progress.locator_json` 恢复 TXT/Markdown 章节与章内偏移、EPUB CFI/章节、PDF 页码；书库卡片点击按既定设计先打开书籍详情浮层，点「继续阅读」或卡片「阅读」进入并恢复。首页「继续写作」通过 `?document=` 打开最近章节。
- 码字台缺口：作品卡片进入 `/writer/works/:workId` 未带 `?document=` 时不打开任何章节，只显示空状态。新增 `src/features/writer/services/lastDocuments.ts`：解析/记录 `{ workId: documentId }` 映射（`ui.writer.lastDocuments`，最多 200 部作品），`pickResumeDocument` 优先上次章节、其次最近更新章节。
- `WriterPage` 打开流程：优先 `?document=`，无效/缺失时恢复上次章节，仍无则回退最近更新章节；监听 `activeDocument` 变化写入记录。`src/services/settings.ts` 与 `src-tauri/src/application/settings.rs` 白名单新增 `ui.writer.lastDocuments`。
- 测试：新增 `tests/frontend/writer-last-document.test.ts`（解析、记录、上限裁剪、恢复优先级）；Rust `saves_allowed_key` 增加新键断言。
- 验证：前端 153 个测试文件 / 855 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`（0 错误 0 提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（372 通过，1 忽略；首轮备份恢复用例 `os error 5` 为既有 Windows 文件占用抖动，复跑通过）通过。真机 `pnpm tauri dev` 待冒烟：书库继续阅读恢复位置、码字台进入作品恢复上次章节（含删除回退）。

2026-12-15 界面提示文案精简（纯前端 + 文档，未改 IPC 契约与数据库）：

- 侧边栏空状态统一收敛为「还没有摘录 / 笔记 / 标注 / 角色 / 章节 / 作品 / 备忘录 / 分组 / 分卷」等短句，移除「点右上角 ＋ 新建」「选中正文后…」等操作指引类长文案；移除高亮词页签的「点击词条定位，编辑按钮改色」提示。
- 阅读设置与写作设置面板移除重复的 `description` / `hint` 说明段落，以及「光标说明」「网格线说明」「后续（暂未接入）」等开发说明区块；外观分类说明精简为一句。
- 设置、搜索、统计、任务、书库、首页、知微摘录、回收站等页面移除或压缩大段解释性文案（尤其是设置页「跟随与独立」长段落、数据/关于页脚注、搜索页键盘与范围说明）；保留空状态、格式限制与不可恢复警告等必要信息。
- 同步调整受影响测试：`settings-tabs.test.ts`、`search-page-layout.test.ts`、`writer-characters-panel.test.ts`、`writer-settings-panel.test.ts`。
- 验证：前端 152 个测试文件 / 850 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 阅读器摘录 / 笔记 / 批注编辑流程统一（纯前端 + 文档，未改 IPC 契约与数据库）：

- 编辑态收口：`ReaderSidebar` 删除本地 `detailEditing`，详情编辑与列表内联编辑统一由 `useReaderExcerpts` / `useReaderNotes` / `useReaderAnnotations` 的 `editingId` 与草稿驱动；新增 `edit` / `cancelEdit`（摘录、标注、笔记），详情编辑失败时保留草稿与错误，保存成功（含批注）后自动退出编辑并清空草稿。
- 流程调整：点「回到原文」只执行定位，不再把摘录 / 标注切换进编辑态；`useReaderExcerpts.remove` / `useReaderAnnotations.remove` 增加可注入的 `confirmDelete` 与二次确认（默认 `window.confirm`，与笔记一致）；列表内联编辑与详情编辑均补「取消」按钮；`useReaderNotes` 记录 `lastCreatedId`，`ReaderSidebar` 在新建笔记后自动补齐批次并滚动到新条目。
- 解耦：阅读状态逻辑继续留在 `composables`，仅通过注入回调（`confirmDelete`、`applyLocator`、`open*Sidebar`）与平台能力交互，组件不直接依赖 Tauri 或具体存储；`useResizableWidth` 仅依赖标准 `window` 指针事件与 `localStorage`，便于后续 Web / 其他平台复用。
- 测试：更新 `reader-annotations.test.ts`、`reader-excerpts.test.ts`、`reader-notes.test.ts`、`reader-sidebar.test.ts`，覆盖编辑回填、取消、定位不进编辑、删除确认、新笔记滚动定位与详情错误显示。
- 验证：前端 152 个测试文件 / 850 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 阅读器批注保存与同类编辑状态修复（纯前端，未改 IPC 契约与数据库）：

- 根因：`useReaderAnnotations.saveAnnotation` 保存成功后没有清理 `editingId` / `annotationDraft`，列表内联批注框与详情编辑态常驻不收起；`ReaderSidebar` 详情态「编辑」对高亮会先清空草稿，导致已有批注打开编辑就被清空；新建批注 / 摘录或进入编辑时目标卡片可能位于分批渲染范围外或视口外，输入框不可见也不聚焦；详情态保存错误只在列表分支渲染，详情内看不到错误。
- 修复：`saveAnnotation` 成功后清理编辑态与草稿；详情编辑高亮时回填首条批注内容；`ReaderSidebar` 增加 `data-editing-card` 标记与 `revealEditingCard`，进入编辑态自动补齐分批、滚动到目标卡片并聚焦 textarea；详情态新增按条目类型显示 `detailError`。
- 同类核对：`useReaderExcerpts.saveNote` / `useReaderNotes.save` 已在成功后清理 `editingId` 与草稿；`useReaderNotes.remove` / `useReaderExcerpts.remove` 已清理删除项编辑态；详情保存失败关闭编辑态、摘录/高亮无确认删除、`select` 定位原文同时进入编辑态等问题未改动，待确认流程后再处理。
- 测试：`reader-annotations.test.ts` 增加保存后清理编辑态与更新已有批注断言；`reader-sidebar.test.ts` 增加详情回填批注、自动补齐批次并聚焦、详情错误显示用例。
- 验证：前端 152 个测试文件 / 841 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。

2026-12-15 侧栏可拉伸、图标按钮与重复入口整理（纯前端 + 文档，未改 IPC 契约与数据库）：

- 新增 `src/composables/useResizableWidth.ts` 与 `src/components/ui/SidebarResizeHandle.vue`：指针拖动或方向键调整宽度，宽度在最小 / 最大之间钳制并写入 `localStorage`，监听 `pointerup` / `pointercancel` 结束。
- 接入可拉伸：`ReaderSidebar`（260–480，默认 320，并向 `ReaderPage` 同步左侧留白）、`ReaderSettingsPanel`（280–480，默认 336）、`WriterSidebar`（240–420，默认 288）、`WriterSettingsPanel`（280–440，默认 320）、`WorkSearchPanel` / `FindReplacePanel`（260–480，默认 320）、`VersionHistoryPanel`（260–560，默认 288）；阅读器设置面板的 `w-[21rem]` 固定宽度移除，随宽度状态变化。
- 图标与入口整理：阅读器侧栏页签改为 3×2 网格全部可见；关闭、卡片动作（查看全文 / 回到原文 / 编辑 / 删除）、批注删除、书签删除、高亮词编辑删除改用 `ReaderIcon`（新增 `edit`、`trash`）；写作页侧栏与面板的 `＋` / `⋯` / 展开折叠 / 文件夹与角色分组操作 / 删除 / 关闭改用 `WriterNavIcon`（新增 `plus`、`edit`、`close`、`chevron-right`）；移除伏笔页签头部与面板重复的「新建伏笔」（保留面板搜索栏入口）、移除章节 `⋯` 菜单重复的「新建章节」、移除 `WriterSidebar` 不再使用的 `createForeshadow` 事件。
- 文档：`docs/UI_GUIDELINES.md` 5.8 / 5.10 记录侧栏宽度限制与按钮图标约定。
- 测试：新增 `tests/frontend/resizable-width.test.ts`（钳制、持久化、左右侧拖动、方向键）；更新 `reader-sidebar.test.ts`（按 `aria-label` 查找图标按钮）、`writer-sidebar-menu.test.ts`（伏笔头部不再重复新建）、`writer-foreshadow-panel.test.ts` / `writer-outline-panel.test.ts`（图标按钮按 `aria-label` 查找）。
- 验证：前端 152 个测试文件 / 837 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过；Rust 侧未改动。真机 `pnpm tauri dev` 待冒烟：各侧栏 / 面板拖拽与方向键调宽、最小最大宽度停靠与重启记忆、图标按钮提示、阅读器 3×2 页签、伏笔单个新建入口。

2026-12-15 回收站浮层尺寸与可访问性（前端 + 文档，未改 IPC 契约与数据库）：

- `BookTrashDialog.vue`：`max-w-2xl` → `max-w-3xl`，`max-h-[80vh]` → `max-h-[86vh]` 并补 `overflow-hidden`；新增 `role="dialog"` / `aria-modal` / `aria-labelledby="book-trash-title"` 与 Esc 关闭。
- `WriterTrashDialog.vue`：`max-w-[720px]` → `max-w-[860px]`，列表行距与内边距略放松（`space-y-1.5`、`px-3 py-2.5`）。
- 测试：新增 `tests/frontend/book-trash-dialog.test.ts`（对话框语义与 Esc 关闭、两浮层尺寸上限静态校验）。
- 验证：前端 151 个测试文件 / 833 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers` 通过。真机 `pnpm tauri dev` 待冒烟：书库回收站与写作页统一回收站在 960×640 / 1280×800 / 1920×1080 下的宽度、高度与长列表滚动观感。

2026-12-15 书库与码字台封面网格自适应（前端 + 文档，未改 IPC 契约与数据库）：

- 根因：`LibraryPage`、`WriterDeskPage`、`WriterSortPage` 网格列数在 `xl` 封顶 5 列且无宽度上限，封面 `width: 100%` + `aspect-ratio: 3/4` 随窗口放大无限膨胀（2560 窗口单卡约 435–480px），列数断点基于视口而非内容区，侧栏开关时卡片忽大忽小。
- 新增 `src/styles/main.css` 的 `.cover-grid`：`repeat(auto-fill, minmax(min(100%, 170px), 220px))`，列数按内容区可用宽度自动增减，单卡收敛在 170–220px。
- `LibraryPage.vue`、`WriterDeskPage.vue`、`WriterSortPage.vue` 改用 `.cover-grid` + 各自间距；`LibraryBookCard` / `WriterWorkGroupCard` 的 `contain-intrinsic-size` 估算值对齐新尺寸。
- 文档：`docs/UI_GUIDELINES.md` 5.10 / 5.11 记录卡片网格约束。
- 测试：新增 `tests/frontend/cover-grid.test.ts` 静态守卫 `.cover-grid` 定义与三个页面不再使用 `xl:grid-cols-5`。
- 验证：前端 150 个测试文件 / 831 个用例通过；`typecheck`、`lint`、`build`（仅既有 >500 kB 分包告警）、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（372 通过，1 忽略）通过。真机 `pnpm tauri dev` 待冒烟：960 / 1280 / 1920 / 2560 窗口下书库、码字台、排序页列数与卡片尺寸，侧栏展开 / 收起 / 隐藏切换，浅 / 深 / 皮肤与 100–175% 缩放。

2026-12-15 Markdown 书库渲染（前端 + 文档，未改 IPC 契约与数据库）：

- 根因：书库 `.md` 导入与 `.txt` 共用 `parse_text`，阅读器 `ReaderTextBody` 按空行切段后以 `whitespace-pre-wrap` 原样输出；标题 `#`、表格管道符、代码围栏、引用与不换行长行都按纯文本显示，且只有 `第N章` / `Chapter N` 能拆章。
- 新增 `src/features/reader/services/markdownReader.ts`：一至六级标题、粗体 / 斜体 / 删除线、行内代码、围栏代码块、有序 / 无序 / 嵌套 / 任务列表、GFM 表格、引用、分割线、链接、转义与图片占位；每个可见片段携带原文字符偏移，`_` 只在不位于单词内部时参与强调，避免 `team_files_tree` 被误判。
- 新增 `markdownSegments.ts`、`useReaderMarkdownBlocks.ts`、`ReaderMarkdownBody.vue`、`ReaderMarkdownInline.vue`：按高亮 / 搜索区间切分片段，表格与代码块横向滚动，Markdown 正文不使用首行缩进。
- 章节：`chapterRules.ts` 新增 `splitMarkdownChapters`，取「出现次数 ≥ 2 的最浅标题层级」作为章节层级；文档开头单独的一级标题视为书名，首个章节标题之前内容保留为「前言」；无标题时回退 TXT 规则。`useReaderEngine` 记录 `textFormat`，章节规则面板只对 TXT 生效。
- 偏移兼容：`useReaderSelection` 优先用 `[data-run-start]` 计算选区起止，`useReaderLocatorBridge` 改为按 `[data-text-start]` 定位；高亮、摘录、搜索仍按原文字符偏移存储，Markdown 标记不进入偏移。
- 测试：新增 `tests/frontend/reader-markdown.test.ts`（解析、偏移、表格、列表、代码块、引用、切分与章节）与 `reader-markdown-body.test.ts`（渲染标签、偏移属性、高亮填充、任务列表）；用桌面真实文档 `团队文档接口文档.md` 做临时探针，逐 run 校验 `content.slice(start, end) === text` 后删除探针。
- 验证：前端 149 个测试文件 / 828 个用例通过；`typecheck`、`lint`、`build`（ReaderPage 1,056.79 kB，沿用既有 >500 kB 告警）、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（372 通过，1 忽略）通过。真机 `pnpm tauri dev` 冒烟待补：Markdown 书籍标题 / 表格 / 代码块 / 列表观感，选区高亮与摘录偏移，浅 / 深 / 皮肤与 100–175% 缩放，长表格与代码块横向滚动。

2026-12-14 封面拖拽添加（纯前端 + 文档，未改 IPC 契约）：

- 书库书籍详情页、书库书籍详情浮层、码字台作品编辑弹窗的封面区域支持直接拖入图片设为封面；拖入时显示强调色描边与「松开设为封面」提示，仅接受 PNG / JPG / WebP（≤ 10 MB 仍由后端魔数校验），非图片给出提示。
- 新增 `src/platform/dragDrop.ts`（Tauri 原生文件拖放物理像素 → CSS 像素统一转换）、`src/composables/useFileDropZone.ts`（局部拖放区与悬停状态）、`src/utils/coverImage.ts`（封面扩展名判断）；`LibraryPage.vue` 与 `WriterDeskPage.vue` 同步改为使用平台封装，并在指针位于封面局部拖放区时隐藏整页导入遮罩、跳过书籍/作品导入，避免与封面拖拽冲突。
- 错误提示统一走 `notify.error`；书籍详情浮层封面操作失败不再覆盖详情内容。
- 测试：新增 `tests/frontend/cover-drag-drop.test.ts`、`tests/frontend/platform-file-drop.test.ts`，覆盖局部区域命中/离开/禁用/卸载注销、封面浮层拖拽更新、非图片拒绝、作品弹窗拖拽与提交、像素坐标换算；真机 `pnpm tauri dev` 通过 `tauri://drag-*` 事件冒烟验证三处封面拖拽及书库整页导入避让。
- 验证：前端 144 个测试文件 / 788 个用例通过；`typecheck`、`lint`、`build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（372 通过，1 忽略）通过。

2026-12-14 EPUB 滚动阅读向上回章修复（前端 + 文档，未改 IPC 契约）：

- 根因：WebView2 / Chromium 自动滚动锚定与 epub.js continuous manager 的 `counter()` 双倍补偿，向上 `prepend` 章节后 `scrollTop` 被多推一份章节高度，表现为回不到上一章或回弹到当前章末尾。
- 修复：`readerAdapter.ts` 在滚动模式下对滚动容器设置 `overflow-anchor: none`，并移除无效的手写 `manager.prepend` 兜底；新增 `tests/frontend/reader-scroll-anchor.test.ts` 回归用例；CDP 真机验证 Word 转 EPUB 与直导 EPUB 均连续向上跨章无回跳。
- 清理无用兜底与旧兼容：删除 `rendition.spread()` 冗余二次调用、`paletteMode` 与 `version < 2` 首行缩进兼容、旧版 `localStorage` 键迁移及对应旧测试，`settings.ts` 与偏好规范化只保留当前字段校验；`docs/STORAGE.md`、`docs/READER.md` 同步。
- 文档：`AGENTS.md` 新增「根因、兜底与兼容红线（开发者与 Agent 通用）」，`docs/ARCHITECTURE.md` 同步工程约束，`docs/READER.md` 第 21 节补充滚动锚定说明。
- 验证：前端 142 个测试文件 / 783 个用例通过；`typecheck`、`lint`、`build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（372 通过，1 忽略）通过。

2026-12-14 文档基线同步与全量复核（基线 `d823407`，仅文档改动）：

- 同步 CURRENT_STATE、ROADMAP、ACCEPTANCE 与 [AGENTS.md](../AGENTS.md) 的阶段、基线与技术债数据：按 `check:structure` 口径 `ReaderPage.vue` 1450 行、`WriterPage.vue` 1500 行、`application/characters.rs` 470 行；工作区已干净并与 `origin/main` 同步。
- 复核：前端 139 个测试文件 / 769 个用例通过；Rust 360 通过（1 个手工冒烟用例默认忽略）；`pnpm typecheck`、`pnpm lint`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 通过。
- 构建告警：`ReaderPage` 1,026.89 kB、`documentMarkdown` 527.10 kB 超过 500 kB，与既有告警一致。
- 并行运行 `pnpm test` 与 `cargo test` 时，vitest 曾出现一次用例全过但退出码 1，单独复跑正常；按 Windows 资源竞争抖动记录，不改变基线结论。
- 真机 `pnpm tauri dev` 冒烟与 Windows 安装包安装 / 升级 / 卸载验证仍未完成，发布门禁未闭合。

2026-12-14 侧栏取色与跟随浓度对齐（阶段 2f：纯前端 + 文档，未改 IPC 契约）：

- 根因：`ReaderSidebar.vue` 根节点用 `bg-canvas`，在 `.chrome-scope` 下取 `--ripple-chrome`（浮层色），导致阅读设置「侧边栏颜色 / 不透明度」对目录侧栏完全无效，反而由「浮层颜色」控制侧栏；`WriterSidebar.vue` 用 `bg-sidebar/50`，Tailwind 二次透明度使 100% 实际只有 50%，与 UI 标称 0%–100% 不符。
- 跟随浓度：删除 `useReaderPreferencesBridge.ts` 的 `MIN_READER_SCRIM_ALPHA = 0.72` 与 `scrimColor()`，跟随外观时遮罩直接用 `rgbaColor(应用纸色, appearanceScrim)`，与设置页「背景浓度」同源，与码字台跟随模式（应用外壳背景直接透出）口径一致。
- 修改：`ReaderSidebar.vue`、`WriterSidebar.vue` 根节点统一为 `bg-sidebar`；`useReaderPreferencesBridge.ts`；`SettingsPage.vue` 说明文案；`docs/READER.md`、`docs/UI_GUIDELINES.md`、`docs/validation/chrome-opacity/README.md` 去掉 72% 下限表述；`tests/frontend/reader-preferences-bridge.test.ts` 改遮罩断言。
- 防回归：新增 `tests/frontend/chrome-scope-mapping.test.ts`，源码级校验 `.chrome-scope` 的 token 映射、两侧栏根节点 `bg-sidebar` 且不含 `bg-sidebar/50` / `bg-canvas`、桥接层不含遮罩下限。
- 验证：139 个测试文件 / 769 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`（仅既有 >500 kB 分包告警）、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（360 通过，1 个手工冒烟默认忽略）通过。真机 `pnpm tauri dev` 冒烟待补，清单见 [验证计划](validation/chrome-opacity/README.md)：两种大类 × 浅 / 深 / 皮肤 × 浮层与侧栏不透明度 100% / 50% / 0% × 背景浓度 10% / 50% / 90% × 100–175% 缩放，重点看阅读器侧栏是否响应侧栏颜色、码字台侧栏 100% 是否实心、跟随模式两页背景浓度是否一致。

2026-12-13 外观大类收敛 + 浮层 / 侧栏自定义（阶段 2e：纯前端，未改 IPC 契约）：

- 收敛根因：阶段 2c / 2d 留下 `chromeTone`（浮层单独跟随应用）与 `inheritAppearanceBackground` / `followAppearanceBackground`（背景单独开关）两个分维度开关，与「一个大类统管四项」冲突，也允许出现跟随外观却混用本页背景的组合。本轮删除这些字段，只保留 `appearanceMode` 一类二选一。
- 偏好层：阅读器删除 `paletteMode`、`chromeTone`、`inheritAppearanceBackground`，改为 `appearanceMode: 'follow' | 'independent'` + `appearanceSide: 'light' | 'dark'`，新增 `chromeColor` / `sidebarColor`（`string | null`，空值从本页配色派生）与 `chromeOpacity` / `sidebarOpacity`（0–1）；写作页删除 `followAppearanceBackground`、`chromeTone`，同样保留 `appearanceMode` 与浮层 / 侧栏字段。旧 `paletteMode: 'light' | 'dark'` 迁移为 `independent` + 对应侧，`'follow'` 保持跟随。
- 跟随语义：纯镜像且不可逐项覆盖。阅读器 `readerThemeVars` 只返回正文底色，正文色板改用新增 `src/theme/appPalette.ts` 的 `resolveAppReaderPalette()` 对齐应用语义 token，背景取应用背景图并叠加 `max(appearanceScrim, 0.72)` 遮罩；写作页根节点样式为空，应用外壳背景直接透出。
- 独立语义：四项都归本页。阅读器用 `appearanceSide` + 4 套阅读配色 + 自定义背景色 / 正文色 + 阅读器背景图；写作页用稿纸色推导明暗侧 + 自定义稿纸底色 / 浓度 / 正文色 + `ui.writer.background`。两侧浮层 / 侧栏各有颜色与不透明度，`chromePaletteVars()` 在独立时才注入 `--ripple-chrome*`。
- token：删除 `tokens.css` 的 `--ripple-app-*` 段与 `appChromeVars()`，保留 `--ripple-chrome*` 与 `.chrome-scope`；`appPalette.ts` 加入 `check-theme.mjs` 白名单。
- UI：阅读设置「配色」新增「外观分类」与独立时的「明暗侧」，独立才显示阅读配色 / 自定义背景色 / 自定义正文色 / 浮层 / 侧栏控件；「背景」页跟随时显示「跟随设置 · 外观」说明，独立才显示 `ReaderBackgroundPanel`。写作设置「更多 → 外观」同步为一个大类，独立才显示两项颜色与两项不透明度，跟随时背景图分区显示说明。
- 前端：改 `chromeVars.ts`、新增 `appPalette.ts`、`tokens.css`、`readerPreferences.ts`、`useReaderPreferencesBridge.ts`、`readerPalettes.ts`、`writerPalettes.ts`、`useWriterViewSettings.ts`、`useWriterAppearance.ts`、`ReaderPage.vue`、`WriterPage.vue`、`ReaderSettingsPanel.vue`、`WriterSettingsPanel.vue`、`colorMath.ts`、`check-theme.mjs`；同步 `chrome-vars.test.ts`、`reader-preferences-bridge.test.ts`、`reader-settings-panel.test.ts`、`reader.test.ts`、`writer-appearance.test.ts`、`writer-view-settings.test.ts`、`writer-settings-panel.test.ts`。
- 验证：138 个测试文件 / 766 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`（仅既有 >500 kB 分包告警）、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（360 通过，1 个手工冒烟默认忽略）通过。真机 `pnpm tauri dev` 冒烟待补，清单见 [验证计划](validation/chrome-opacity/README.md)：两种大类 × 浅 / 深 / 皮肤 × 浮层与侧栏不透明度 100% / 50% / 0% × 应用背景与本页背景 × 100–175% 缩放，重点看跟随时四项是否纯镜像、独立时四项是否完全不受应用外观影响。

2026-12-13 码字台独立背景图（阶段 2b：**改公开 IPC 契约**）：

- 新增 5 条 `writer_background_*` 命令与 `ui.writer.background` 设置键（后者与 `ui.appearance.background` 同属专用命令维护，被 `settings_get_all` 返回但不在 `settings_set` 白名单内）。Rust 侧新增 `domain/writer_background.rs`、`application/writer_background.rs`、`dto/writer_background.rs`、`commands/writer_background.rs` 并在 `lib.rs` 注册；复用 `application/image_upload.rs` 的 `validate_image_source` 做魔数校验，图片托管 `library/backgrounds/writer-<uuid>.<ext>`，更换 / 移除 / reset 走 `remove_or_queue` 清理。
- 领域模型与阅读器对称但只有应用级一套：`enabled` + `light` / `dark` 两侧 slot（`relativePath`、`opacity` 0.05–1、`fill`、`blur` 0–24）；`save` 归一化、`get` 裁剪丢失文件并把 `enabled` 收敛为「确实有图」。错误码 `WRITER_BACKGROUND_INVALID`。
- 前端契约层：`Commands` 5 条、新增 `WriterBackgroundSchema` 与 `WriterBackground` 类型、IPC fixture `writer_background.json`（`dto/contract.rs` 与 `ipc-fixtures.test.ts` 双向校验）；`ipc.test.ts` 自动比对 `lib.rs` 注册与前端命令集。
- 前端装配：新增 `src/theme/backgroundLayer.ts`（阅读器与码字台共用 `backgroundSlotStyle()`，`readerBackground.ts` 改为 re-export）、`src/features/writer/services/writerBackground.ts`（单例状态、load/save/chooseImage/clearImage/reset/preview）、`WriterBackgroundPanel.vue`、`WriterBackgroundLayer.vue`；`useWriterAppearance` 负责加载背景状态并按明暗侧选图，写作页根节点加 `relative overflow-hidden` 与背景层组件，写作设置「更多 → 显示 → 背景图」提供亮 / 暗侧、启用开关、透明度、填充、模糊与恢复默认。设置页「跟随与独立」补上三处背景图各自独立。
- 结构约束：`WriterPage.vue` 保持 **1499 行**（低于 1500 阈值），背景层渲染收进薄组件、装配逻辑收进 composable。
- 验证：137 个测试文件 / 764 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（360 通过，1 个手工冒烟默认忽略）通过。构建仅有既有的 >500 kB 分包告警。真机 `pnpm tauri dev` 冒烟待补：选图 / 更换 / 移除 / 恢复默认、亮暗侧切换、透明度与模糊观感、与设置 · 外观背景图叠加时的正文对比度，以及浅 / 深 / 皮肤 + 100–175% 缩放。

2026-12-13 浮层与侧栏透明度（阶段 2d：纯前端，未改 IPC 契约）：

- 根因：`chromeOpacity` 只派生 `--ripple-surface` / `--ripple-muted`，而阅读器顶栏、底栏、侧栏、设置 / 搜索 / 更多菜单与写作页工具栏、目录、状态栏直接用 `bg-canvas` / `bg-sidebar`，所以滑杆对实际浮层无效；`chromeTone = 'app'` 时还移除 `data-reader-theme` / `data-writer-theme`，导致 TXT / Markdown 与编辑器正文失去 `--ripple-text`。
- token 分层：`tokens.css` 新增 `--ripple-surface-base` / `--ripple-muted-base` / `--ripple-sidebar-base` 与浮层专用 `--ripple-chrome*`；`main.css` 新增 `.chrome-scope`，把语义 token 重映射到浮层值并映射 `--color-chrome`；`:root` 新增 `--ripple-app-*` 应用外壳基准色，供 `appChromeVars()` 在页面内引用而不被局部 token 覆盖。
- 派生：`chromePaletteVars()` 改为输出 `--ripple-chrome*`（含侧栏、文字、边框、强调色），正文 `--ripple-canvas` / `--ripple-surface` / `--ripple-text` 保持不透明；新增 `appChromeVars()` 生成「浮层跟随应用外观」的 token。`readerPaletteCssVars()` / `writerPaletteCssVars()` 传入本页边框与 on-accent。
- 装配：21 个常驻浮层容器加 `chrome-scope`（阅读器顶栏 / 底栏 / 侧栏 / 设置 / 搜索 / 更多 / 选区浮条 / 段落浮条 / 自动滚动条；写作页工具栏 / 格式浮条 / 目录 / 设置抽屉 / 状态栏 / 版本历史 / 全文搜索 / 查找替换 / 空章节顶栏）。模态对话框、全屏快读与加载遮罩不接 `chrome-scope`，保持不透明。`chromeOpacity` 范围放宽到 0%–100%，两种浮层来源下都可调；阅读设置的滑杆不再只在「跟随本页」显示，写作页跟随外观模式下也显示。
- 修正：浮层切「跟随应用外观」不再移除 `data-*-theme`，正文与术语色保持本页配色；写作页背景侧别只按纸面明暗推导，不再被浮层开关带偏；写作页背景层不再盖住目录侧栏与状态栏（中部容器与工具栏 / 状态栏补 `relative`）。
- 前端：改 `tokens.css`、`main.css`、`chromeVars.ts`、`readerPalettes.ts`、`writerPalettes.ts`、`useReaderPreferencesBridge.ts`、`useWriterAppearance.ts`、`ReaderPage.vue`、`ReaderHeader.vue`、`ReaderFooter.vue`、`ReaderSidebar.vue`、`ReaderSettingsPanel.vue`、`ReaderSearchPanel.vue`、`ReaderMoreMenu.vue`、`ReaderSelectionToolbar.vue`、`ReaderParagraphBar.vue`、`ReaderAutoScrollBar.vue`、`WriterPage.vue`、`WriterToolbar.vue`、`WriterFormatBar.vue`、`WriterSidebar.vue`、`WriterStatusBar.vue`、`WriterSettingsPanel.vue`、`FindReplacePanel.vue`、`VersionHistoryPanel.vue`、`WorkSearchPanel.vue`；同步 `chrome-vars.test.ts`、`writer-appearance.test.ts`、`reader-settings-panel.test.ts`、`writer-settings-panel.test.ts`、`writer-view-settings.test.ts`、`reader-preferences-bridge.test.ts`。
- 验证：137 个测试文件 / 765 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`（仅既有 >500 kB 分包告警）、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（首轮 359 通过 / 1 失败，复跑 360 通过；失败用例属既有 Windows 文件占用抖动）通过。真机 `pnpm tauri dev` 冒烟待补，清单见 [验证计划](validation/chrome-opacity/README.md)：浮层与侧栏不透明度 100% / 50% / 0% 三档，浅 / 深 / 皮肤，应用背景图与码字台背景图两种来源下背景是否透出，正文与术语色是否仍跟随本页配色。

2026-12-13 浮层配色统一与独立跟随（阶段 2c：纯前端，未改 IPC 契约）：

- 根因核实：阅读器 20 多个浮层全在 `<section>` 根节点内且只用语义 token，机制上已统一；码字台独立配色原先只注入 `<main>`（1266 行），`WriterToolbar`、`WriterSidebar`、各类对话框在其外，`WriterSettingsPanel` / `WriterStatusBar` 用未被覆盖的 `--ripple-sidebar`，且 `writerPaletteCssVars()` 只覆盖 7 个变量，导致浮层仍取全局主题色。应用外壳 `<aside>` 是第三套作用域，只跟随设置·外观。
- A 补齐：`tokens.css` 的 `:root` / dark 共用选择器扩展到 `[data-writer-theme]`；新增 `src/theme/chromeVars.ts` 的 `chromePaletteVars()` 从本页纸色派生 `--ripple-sidebar`、`--ripple-ink`、危险色、选区与浮层次级表面；`readerPaletteCssVars()` / `writerPaletteCssVars()` 接收 `chromeOpacity` 并合并派生值。码字台注入点上移到写作页 `<section>` 根节点，`useWriterAppearance()` 增加 `themeSide`。
- B 独立跟随：两侧偏好新增 `chromeTone`（跟随本页 / 跟随应用外观）与 `chromeOpacity`（60%–100%），写在已有 `ui.reader.preferences` / `ui.writer.view` JSON 内，Rust 白名单与命令未动。跟随本页时根节点带 `data-reader-theme` / `data-writer-theme` 重放全套 token；跟随应用外观时 `chromeThemeSide` / `themeSide` 置空、根节点只保留内联纸面底色，浮层回到全局主题，正文仍由 `readerContentStyle` 与排版样式的具体色值控制。阅读设置「配色」与写作设置「更多 → 显示」各加分段开关与浓度滑块；跟随外观模式下的码字台不显示无效开关。
- 前端：改 `tokens.css`、`chromeVars.ts`（新增）、`readerPalettes.ts`、`writerPalettes.ts`、`readerPreferences.ts`、`useReaderPreferencesBridge.ts`、`ReaderPage.vue`、`useWriterAppearance.ts`、`WriterPage.vue`、`ReaderSettingsPanel.vue`、`WriterSettingsPanel.vue`、`SettingsPage.vue`、`scripts/check-theme.mjs`；新增 `tests/frontend/chrome-vars.test.ts`，并给 5 个既有测试文件补归一化、桥接、面板交互用例。
- 验证：135 个测试文件 / 751 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 通过，1 个手工冒烟默认忽略）通过。构建仅有既有的 >500 kB 分包告警。真机 `pnpm tauri dev` 冒烟待补：浅 / 深 / 皮肤、100–175% 缩放，重点看浮层跟随应用外观时顶栏 / 抽屉与正文配色的对比、浮层浓度低于 100% 时背景图透出、码字台工具栏与目录侧栏是否与纸面同色。写作台独立背景图（需新增 `writer_background_*` 命令与设置键）仍属阶段 2b，未实施。

2026-12-13 码字台独立配色 + 阅读器自定义正文色（阶段 2a：纯前端，未改 IPC 契约）：

- 两侧能力对等：阅读器原本已有 4 套配色、跟随 / 浅 / 深、自定义背景色与不透明度、独立背景图，本轮补上「自定义正文色」（`customTextEnabled` / `customTextColor`），由 `deriveCustomTextPalette()` 重推次要文字、标题与边框；与自定义背景色可叠加，选择预设配色会同时清掉两项。
- 码字台新增独立外观：`ui.writer.view` 扩展 `appearanceMode`（跟随 / 独立）、`paletteId`、自定义稿纸底色与浓度（20%–100%）、自定义正文色；预设与派生集中在新增的 `src/theme/writerPalettes.ts`（宣纸 / 青禾 / 夜墨 / 雪白），`useWriterAppearance()` 在写作页 `<main>` 局部覆盖语义 token 并生成纸色层，编辑器、标题、工具栏、状态栏与设置抽屉一起跟随，应用外壳不受影响。`check-theme.mjs` 白名单同步加入该文件。
- 设置页「跟随与独立」文案改为三处作用域说明；写作设置「更多 → 外观」按模式显示跟随开关或独立配色的卡片 / 取色器 / 浓度滑块；跟随模式才显示「显示应用背景图」。
- 前端：改 `useWriterViewSettings.ts`、`useWriterAppearance.ts`（新增）、`WriterPage.vue`、`WriterSettingsPanel.vue`、`SettingsPage.vue`、`readerPreferences.ts`、`readerPalettes.ts`、`useReaderPreferencesBridge.ts`、`ReaderSettingsPanel.vue`、`scripts/check-theme.mjs`；新增 `tests/frontend/writer-appearance.test.ts`，同步 4 个既有测试文件（归一化断言、模式切换、取色器、桥接正文色）。
- 验证：134 个测试文件 / 737 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 通过，1 个手工冒烟默认忽略）通过。构建仅有既有的 >500 kB 分包告警。
- 真机 `pnpm tauri dev` 冒烟待补：浅 / 深 / 皮肤、100–175% 缩放，重点看独立配色下正文对比度、纸色浓度低于 100% 时背景图透出、写作抽屉与工具栏的局部 token 是否一致。写作台独立背景图（需新增 `writer_background_*` 命令与设置键）仍属阶段 2b，未实施。

2026-12-13 外观跟随关系清晰化（阶段 1：纯前端 + token + 已有设置项，未改 IPC 契约）：

- 三处作用域显式化：设置·外观仍是唯一色值来源；阅读页根节点新增 `data-reader-theme`，由 `tokens.css` 的 `:root, [data-reader-theme='light']` / `[data-theme='dark'], [data-reader-theme='dark']` 重放全套语义 token、术语色、书册材质、阴影与 `color-scheme`，再由 `readerPaletteCssVars()` 覆盖阅读配色；术语高亮色改从阅读页根节点取（TXT、EPUB iframe、PDF 文本层三个入口同步），修掉「深色主题 + 阅读器独立浅色」时术语色 / 书册 / 原生控件混搭。
- 遮罩语义化：删除 `useAppearance.ts` 里 4 个硬编码 rgba，改为 `color-mix(in srgb, var(--ripple-canvas) var(--appearance-scrim), transparent)`；`--appearance-scrim` 单独定义在 `:root` 并由 `watchEffect` 写 html 内联值，预设皮肤保持 18% / 38% 原浓度，自定义背景由新设置「背景浓度」（10%–90%，默认 50%，写在同一 `ui.appearance` JSON）决定。写作台 `<main>` 去掉 `bg-canvas/55` 第二层遮罩，自定义背景可见度从约 18%–22% 提升到可调；阅读器继承背景图时遮罩与全局同源但不低于 72% 纸色。
- 写作台显式化：`ui.writer.view` 新增 `followAppearanceBackground`（默认 true），写作设置「更多 → 外观」提供真实开关与当前外观摘要（主题 / 皮肤 / 浓度）；关掉后码字台只用 token 纸色。设置页「外观」新增浓度滑块与「跟随与独立」说明，区分阅读器可独立、写作台始终跟随主题与配色。
- 前端：改 `tokens.css`、`useAppearance.ts`、`useReaderPreferencesBridge.ts`、`useReaderTermActions.ts`、`termHighlights.ts`、`readerAdapter.ts`、`pdfReader.ts`、`ReaderPage.vue`、`SettingsPage.vue`、`useWriterViewSettings.ts`、`WriterPage.vue`、`WriterSettingsPanel.vue`；新增 `tests/frontend/appearance-strength.test.ts`、`reader-theme-scope.test.ts`，并同步 5 个既有测试文件（mock、归一化断言、新用例）。
- 验证：133 个测试文件 / 729 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`（0 错误 0 提示）、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 通过，1 个手工冒烟默认忽略）通过。真机 `pnpm tauri dev` 冒烟待补：浅 / 深 / 皮肤、100–175% 缩放、背景浓度滑块与阅读器继承背景的对比度。

2026-12-12 阅读器按需继承应用外观背景：

- 阅读设置「背景」页新增「使用应用外观背景」开关，默认开启，仅在「配色模式 = 跟随外观」且应用外观已有背景图时显示；阅读器本书 / 全局背景图与「自定义背景色」优先，未启用时以应用背景图作为底层并叠加约 72% 阅读配色遮罩。选择浅色 / 深色时阅读页保持独立配色，不继承应用背景图。EPUB / TXT / PDF 共用该背景层，正文与阅读配色仍由阅读设置独立控制。自定义背景色新增 5%–100% 不透明度，降低后应用背景图从下方透出。
- 前端：新增 `inheritAppearanceBackground` 与 `customBackgroundOpacity` 阅读偏好及归一化；`useReaderPreferencesBridge` 增加应用背景解析、遮罩样式与优先级，自定义背景色以半透明遮罩叠加在应用背景图之上；`ReaderSettingsPanel` 增加「使用应用外观背景」开关与背景色不透明度滑块。
- 验证：131 个测试文件 / 719 个用例通过；`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 通过，1 个手工冒烟默认忽略）通过。真机 `pnpm tauri dev` 冒烟待补。

2026-12-12 外观自定义整体背景：

- 设置页「皮肤」新增「自定义」卡片，可选择 PNG / JPG / WebP（≤ 10 MB）作为整个应用背景，支持更换、移除与恢复默认；图片托管在 `library/backgrounds/`，相对路径由后端写入 `ui.appearance.background`。书库、码字台、备忘录、排序页、写作工作台与标题栏改为透明或半透明表面，背景贯穿主窗口；阅读页默认保留独立背景，可在阅读设置中按需继承应用自定义背景图。设置页同时拆分为外观 / 备份与恢复 / 数据与存储 / 关于本机四个 tab；「数据与存储」覆盖应用数据根、系统数据根、数据库、资料库全部子目录（书籍 / 附件 / 封面 / 背景 / 字体 / 音效 / 导出）、缓存、备份、日志与导入临时目录，显示递归大小、系统盘 / 资料库盘剩余空间和低空间提示，并支持打开系统文件管理器或复制路径，打开位置只接受后端白名单。资料库可复制到空目录并校验后写入 `library-root.json`，重启后生效；可选择保留旧资料库，或写入 `library-cleanup.json` 在重启后后台清理。系统数据根可迁移数据库、缓存、备份与日志：数据库使用 `VACUUM INTO` 快照，备份整体复制，缓存 / 日志 / 导入临时文件重建，写入 `system-root.json` 后重启；可选择保留旧系统数据，或写入 `system-cleanup.json` 在重启后清理，资料库不随系统数据迁移。
- 前端：128 个测试文件，695 个用例通过；新增 `tests/frontend/appearance-background.test.ts`、`tests/frontend/settings-tabs.test.ts`、`tests/frontend/library-migration.test.ts`、`library_migration.json`、`system_migration.json` 与 `appearance_background.json` IPC fixture 契约用例。
- Rust：356 个测试（355 通过，1 个手工冒烟默认忽略）；新增 `application::system`、`application::storage_migration`、`application::system_migration`、目录大小统计、`library-root.json` / `library-cleanup.json` / `system-root.json` / `system-cleanup.json` 读写与 `storage_info` / 两类迁移 fixture 契约。
- `pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`、`pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 均通过；主题与皮肤真机手动冒烟待补。

2026-12-12 全量基线（发布准备 0.1.0，基线 `bfd83d9` + 本轮治理）：

- 前端：118 个测试文件，640 个用例通过。
- Rust：325 个测试通过，1 个手工冒烟用例默认忽略；全量 `cargo test` 不再复现备份恢复 `os error 5`。
- `pnpm typecheck`、`pnpm lint`、`pnpm test`、`pnpm build`：通过。
- `pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`：全部通过，0 错误 0 提示。
- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`：通过。
- 构建告警：`ReaderPage`、`documentMarkdown`、`pdf.worker` 产物超过 500 kB，仅告警，不阻塞构建。
- 本轮完成：备份重命名重试、搜索 / 备份 SQL 下沉 repository、`check:layers` SQL 规则、CI 严格模式、`ReaderPage` 拆分、`characters.rs` 拆分、版本号 0.1.0 与 `docs/RELEASE.md`。

2026-12-10 全量基线（W1 P0–P4b、DOCX/追加导入、M5 备份与搜索、W1-D 备忘录、W1-E 角色、W3 分类大纲第一期）：

- 前端：106 个测试文件，581 个用例通过。
- Rust：253 个测试通过。
- `pnpm typecheck`、`pnpm lint`、`pnpm build`：通过。
- `pnpm check:theme`、`pnpm check:structure`、`pnpm check:layers`：0 个错误，1 个提示（`application/characters.rs` 818 行）。
- `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`：通过。
- 构建告警：`ReaderPage`、`documentMarkdown`、`pdf.worker` 产物超过 500 kB，仅告警，不阻塞构建。

2026-12-11 文档同步复核（基线 `dc29ce1`）：全量门禁重跑通过——前端 110 个测试文件 / 604 个用例通过，Rust 256 个测试通过；`pnpm typecheck`、`pnpm lint`、`pnpm build`、`pnpm check:theme`、`pnpm check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 通过；`pnpm check:structure` 为 0 个错误、1 个提示（`application/characters.rs` 818 行）。

2026-12-11 DOCX 导出验证：新增 `domain/document_render.rs` 中间模型、`infrastructure/export/tiptap.rs`（TipTap JSON → `RenderDocument`）与 `infrastructure/export/docx/*`（手写 OOXML：包结构、样式、编号、图片、XML 转义），`application/document_export.rs` 按有序 `documentIds` 读取章节并写文件，新增 `documents_export_docx` command / DTO 与前端 `documentDocx` service。单章、多章合并、整本作品三个入口都支持 `.docx`；正文宋体、标题黑体，章节标题 Heading 1、正文标题顺延一级，图片从资料库 `attachments/` 嵌入，链接只保留 `http` / `https` / `mailto`，无法完整表达的内容以 `warnings` 在导出后提示。实现不新增依赖，继续使用现有 `zip` / `quick-xml`。验证：Rust 新增 DOCX 包结构、图片、转义与章节顺序 / 分页用例；前端新增 DOCX service、单章与多章 composable、整本导出用例；生成的样例已用 Microsoft Word 实际打开（无修复提示，标题 / 正文样式、宋体 / 黑体、表格、图片、超链接与中文均正常）；WPS 未安装，尚未验证。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（113 文件 / 616 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（273 用例通过，1 个手工冒烟用例默认忽略）。

2026-12-11 DOCX 导出第一批优化验证：有序列表改为每个列表独立 `numId` 并写入 `startOverride`，Word 中多个有序列表不再跨列表连续编号，`start` 属性生效；列表项续段增加与列表文字对齐的缩进。整本 / 多章导出新增 `volumeTitles`，根文件夹作为卷标题（Heading 1），章节标题降为 Heading 2，正文标题继续顺延；无卷作品保持章节 Heading 1。图片高度按一页正文可用高度收敛，竖长图不再溢出页面。章节改为 `get_many` 分批批量读取，避免长篇逐章查询；导出文件先写同目录临时文件再替换目标，并对无权限 / 文件被占用 / 磁盘空间不足给出明确提示。新增导出→导入回环测试，确认章节标题、顺序与正文可保留。Word 实际打开验证：第二个有序列表从 1 开始、`start=5` 列表显示 5、续段缩进对齐；全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（113 文件 / 618 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（281 用例通过，1 个手工冒烟用例默认忽略）。

2026-12-11 DOCX 导出细节优化验证：表格首行文字加粗并增加浅灰底纹，表格行设置 `cantSplit` 避免跨页断行；文本节点内的换行与制表符转为 `w:br` / `w:tab`，不再原样写入 `w:t`。新增换行 / 制表符与表头样式测试。全量验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（305 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 621 用例）；`pnpm check:structure` 为 0 个错误、1 个提示（`application/characters.rs` 818 行）。

2026-12-11 DOCX 导入 P0 修复验证：`parse_docx` 改为只处理 WordprocessingML 命名空间，避免公式、图表等 `m:t` / `a:t` 混入正文；`Title` 样式不再当作章节，而是作为文档标题回退，`Heading 1` 前的内容（作者、简介、序言）保留为「前言」章节。粗体 / 斜体 / 删除线改为读取 `w:val`，`w:val="0"` / `false` / `off` 不再被误判为开启。`word/document.xml` 解析错误与未闭合结构直接返回失败，不再静默截断。新增 `word/numbering.xml` 解析，导入时区分有序 / 无序列表并保留层级；新增 `document.xml.rels` 解析，外部 `http` / `https` / `mailto` 链接输出为 Markdown 链接，自定义协议降级为纯文本并 warning。解析器拆分为 `docx/mod.rs`、`body.rs`、`links.rs`、`numbering.rs`，单文件保持低于 800 行。补充前言、Title、格式开关、命名空间、列表、超链接与损坏 XML 测试。全量验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（287 用例通过，1 个手工冒烟用例默认忽略）；前端未改，沿用 113 文件 / 618 用例基线。

2026-12-12 字体导入限制放开：移除 `MAX_IMPORTED_FONTS` / `MAX_FONT_BYTES` 与 `WRITER_FONT_LIMIT` 错误码，导入数量与单文件大小不再设固定上限；新增 `infrastructure/filesystem/disk.rs`（Windows `GetDiskFreeSpaceExW`），复制前按资料库磁盘可用空间校验，并把磁盘满错误映射为友好提示。备份跳过 `library/fonts/`，恢复时保留本机已有字体；写作设置「字体」页的导入字体列表改为限高滚动并新增名称搜索，避免字体过多把后续设置一直往下推。同步更新写作设置文案与文档。全量验证：`cargo test`（326 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（120 文件 / 655 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-12 书库与码字台长列表分批渲染：`books_list` 不再截断 500 本，repository 移除 `LIMIT`，新增 510 本无截断测试；书库与码字台使用共享 `useScrollBatch`，首屏 80 条、滚动接近底部自动追加，搜索 / 分组 / 排序 / 视图切换时回到第一批；卡片加 `content-visibility: auto` 与 `contain-intrinsic-size`，封面 `<img>` 加 `loading="lazy"` / `decoding="async"`，作品排序页同步启用。新增 `useScrollBatch` 单测与仓库无截断测试。全量验证：`pnpm test`（121 文件 / 659 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（327 用例通过，1 个手工冒烟用例默认忽略；`applies_pending_restore_and_keeps_safety_copy` 首轮在 Windows 上出现过一次 `os error 5` 文件占用失败，单独重跑与全量重跑均通过）。真机 `pnpm tauri dev` 尚未冒烟。

2026-12-12 码字音效与特效：写作设置新增「更多」页签中的码字反馈。音效使用 Web Audio 合成钢琴 / 泉水 / 水滴 / 剑气 / 木鱼 / 打字机六种音色，支持音量与播放速度；特效提供彩纸纷飞 / 墨韵涟漪 / 星河流光 / 心意气泡 / 字影回声，使用独立固定覆盖层渲染，不修改正文、版本或导出内容。只对插入文本触发，粘贴、拖拽不触发；输入法拼音阶段也会反馈，避免 compositionend 不再派发事务时整段中文没有反馈。系统减少动态效果时缩短动画时长但不会完全隐藏，避免用户主动开启后误以为失效。新增 `ui.writer.feedback` 设置键、`useWriterFeedbackSettings` / `useWriterTypingFeedback` / `useWriterFeedbackController`、`typingSound` 与 `WriterTypingEffects`。用户可导入 WAV / OGG / MP3 短音效：新增 `0027_writer_sounds.sql`、`writer_sounds` 表、domain / repository / application / command / DTO 与前端 service；按文件头校验、SHA-256 去重、单条 ≤ 15 秒、≤ 20 MB，文件存 `library/sounds/` 并随完整备份保留。未引入新依赖，未接入音效包 / 代码插件。全量验证：`pnpm test`（128 文件 / 695 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 用例通过，1 个手工冒烟用例默认忽略）。真机 `pnpm tauri dev` 尚未冒烟，需重点验证实际音量 / 延迟、输入法、导入音频解码与深浅色 / 皮肤下的特效颜色。

2026-12-11 DOCX 导入第二批修复验证：解析 `word/styles.xml`，用样式名与 `outlineLvl` 识别真实 Word 的 Title（styleId 可能是 `a3`）与 Heading 1（styleId 可能是 `1`）；目录单字段 / 复杂字段结果跳过并 warning；文本框内容跳过，避免覆盖外层段落；只有标题、没有正文的章节改为保留；超过 5000 章截断并 warning；有序列表读取 `w:start` / `w:startOverride` 保留起始编号，列表项续段按 `w:ind` 或 List Paragraph 样式保留缩进；表格转为 GFM Markdown 表格，合并单元格与嵌套表格给出 warning；标题支持 `styles.xml` 的 `basedOn` 继承，无 Heading 1 时回退到最浅标题级别；脚注 / 尾注 / 批注 / altChunk / OLE 对象给出 warning；下划线、上标 / 下标、颜色、字号、高亮以及段落对齐、缩进、间距等未支持格式聚合为 warning；新增真实 Word 生成的 `tests/fixtures/docx/word-sample.docx` 回归测试，覆盖 Title、前言、粗体、有序列表与超链接。DOCX 图片通过 `attachments/__docx_import__/` 占位符在提交时提取到资料库 `attachments/<sha256>.<ext>`、登记 `document_assets`，`sourcePath` 由前端传入，失败时清理本次新建附件；同时存在 H1 卷标题与 H2 章节标题时，导入返回每章 `volumeTitle`，commit / append 为卷创建根 `document_folders` 并挂载章节。全量验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（303 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 621 用例）；`pnpm check:structure` 为 0 个错误、1 个提示（`application/characters.rs` 818 行）。

2026-12-11 DOCX 导出结构选项：整本作品导出新增 `coverPage` / `includeToc` / `pageNumbers`，分别插入封面分页、目录域与页脚 PAGE 页码；目录写入 `w:updateFields`，Word 打开后可更新。新增 footer / settings 包部件、内容类型与关系，正文 `sectPr` 引用页脚。Word 实测打开无修复提示，`TablesOfContents=1`，页脚包含 PAGE 域。全量验证：`cargo test`（306 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 623 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 DOCX 导出排版选项：整本导出新增 `headerTitle` / `marginTwips` / `bodySizeHalfPoints` / `lineSpacing`；页眉独立 `word/header1.xml`，页面边距动态写入 `sectPr`，图片与表格宽度按实际版心计算，`styles.xml` 动态写入正文字号与行距。导出弹窗增加页眉、页边距、正文字号与行距设置。Word 实测打开无修复提示，页眉显示作品标题，页边距 36pt，页脚 PAGE 域与目录域正常。全量验证：`cargo test`（307 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 623 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 首页继续写作视觉卡片：新增 `WriterWorkCover` 共享组件，写作台作品卡与首页共用封面 / 竖排书名占位；「继续写作」改为左侧作品封面、右侧作品与章节信息，和「继续阅读」保持一致；首页小封面使用 `compact` 模式，缩小竖排书名并隐藏品牌 / 作者，避免长书名被裁切。全量验证：`cargo test`（325 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（118 文件 / 639 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 首页继续写作：新增 `documents_recent`（最近更新的活动章节，联合作品标题，过滤删除章节、删除 / 隐藏作品与大纲节点）；首页「继续写作」从固定空状态改为优先展示最近章节，直接跳转 `/writer/works/:workId?document=:documentId`；没有章节时回退到最近更新的作品，完全没有作品才显示空状态。新增 `pickContinueWriting` 与前后端测试。全量验证：`cargo test`（325 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（118 文件 / 639 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 书库单本导出：新增 `books_export_file` 与 `BookExportService`，把书籍托管的原文件（EPUB / PDF / TXT / MD）原样复制到用户选择的位置；源路径只从数据库读取，目标扩展名必须与源格式一致，目标目录不能位于资料库内，复制走临时文件原子替换。书籍详情页与详情浮层增加「导出原文件」。抽取 `export_file::copy_atomic_with_code` 与带错误码的路径校验。全量验证：`cargo test`（324 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（117 文件 / 635 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作 EPUB 导出与备忘录 DOCX/EPUB：新增 `infrastructure/export/epub`（EPUB 3 打包、XHTML 渲染、图片收集）与 `application/epub_export` / `documents_export_epub`，整本作品可导出 `.epub`，分卷写入导航、图片从资料库打包、失败项返回 warning。备忘录新增 `memos_parse_file` / `memos_export_docx` / `memos_export_epub`：支持导入 DOCX（多章合并、图片占位符移除并提示），导出 DOCX / EPUB。抽取 `application/export_file` 共用导出路径校验与原子写入，DOCX 导出同步改用。前端作品导出增加 EPUB 选项，备忘录导入过滤与导出菜单增加 Word / EPUB。未新增第三方依赖。全量验证：`cargo test`（319 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（116 文件 / 632 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入分批阶段 4：移除旧一次性导入入口 `writer_import_prepare / commit / append` 及其 DTO、前端 service、类型、schema 与对应测试；`writer_import_finish` 通过 `writer-import://progress` 报告章节创建进度；应用启动时清理超过 24 小时的 `import-sessions` 目录；前端分批编排订阅 finish 进度。Rust 侧 `prepare` / `commit` / `append` 仅作为内部实现或测试入口保留。全量验证：`cargo test`（310 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（115 文件 / 625 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入分批阶段 4（部分）：`writer_import_finish` 通过 `writer-import://progress` 报告章节创建进度；应用启动时清理超过 24 小时的 `import-sessions` 目录；前端分批编排订阅 finish 进度。旧一次性 `writer_import_prepare / commit / append` 仍保留，待清理。全量验证：`cargo test`（310 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（115 文件 / 627 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入分批阶段 3：码字台导入与写作页追加导入切换到 `begin → read_batch → 转换 → stage_batch → finish`，由 `importWriterBook` 统一编排；warning 确认移到全部暂存之后、finish 之前，取消或失败清理会话。旧一次性 `writer_import_prepare / commit / append` 仍保留用于兼容与测试，下一步清理。新增分批编排测试。全量验证：`cargo test`（310 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（115 文件 / 627 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入分批阶段 2：新增 `writer_import_stage_batch` / `writer_import_finish`；章节按批写入 `staged.jsonl`（单批 ≤ 50 章、累计 ≤ 5000 章），finish 读取暂存并调用现有一次性事务完成新建 / 追加，成功后才删除会话。前端新增 stage / finish service、类型与 schema，UI 仍走旧一次性命令。新增暂存与 finish 集成测试。全量验证：`cargo test`（310 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 624 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入分批阶段 1：新增 `writer_import_begin` / `writer_import_read_batch` / `writer_import_cancel` 与 `ImportSessionStore`；`begin` 解析一次源文件，把章节预览写入应用数据目录 `import-sessions/<sessionId>/preview.jsonl` 并记录偏移，读取按 50 章 / 2 MB 分批，取消删除会话目录。会话目录不进入资料库备份。提交仍使用现有一次性事务；阶段 2 再做暂存提交。全量验证：`cargo test`（309 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 624 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-11 写作导入进度与取消：`convertWriterImportChapters` 改为异步分片，每 10 章让出事件循环并报告进度；WriterDeskPage / WriterPage 增加导入浮层、进度文案与取消按钮，取消后不再提交；提交阶段通过 `writer-import://progress` 事件报告每章创建进度；抽取 `useAppendImport` 与共享 `WriterImportOverlay`，WriterPage 保持低于 1500 行。预览与提交仍一次性读取全部章节，IPC 分批后续再做。全量验证：`cargo test`（307 用例通过，1 个手工冒烟用例默认忽略）、`pnpm test`（114 文件 / 623 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`。

2026-12-10 W1-F 伏笔验证：新增 `0026_writer_foreshadows.sql`、`ForeshadowRepository` / `ForeshadowService`、`foreshadows_*` commands / DTO，前端新增 `foreshadows` service、`useWriterForeshadows`、`WriterForeshadowPanel` / `WriterForeshadowDialog` 与 `useWriterEditorMenu` / `useWriterForeshadowMenu`；写作页侧栏「伏笔」页签、状态筛选、埋下 / 回收位置锚点与正文右键菜单（剪切 / 复制 / 粘贴 / 全选 / 伏笔）已接通，统一回收站增加「伏笔」第四分区。为控制页面长度，抽离 `WriterEditorEmptyState` / `WriterEditorContextMenu`，`WriterPage` 降至 1485 行，`check:structure` 只剩既有的 `application/characters.rs` 提示。Rust 新增 2 个伏笔 service 用例；前端新增 `writer-foreshadow-panel`（8 个）、`writer-editor-menu`（3 个）与回收站伏笔分区、侧栏伏笔页签用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（110 文件 / 604 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（256 用例）。

2026-12-10 W3 统一回收站验证：新增写作页浮层 `WriterTrashDialog`，侧栏「⋯ → 回收站」、大纲面板「回收站」、角色面板「更多 → 回收站」共用同一浮层并按入口预选「章节 / 大纲 / 角色」页签；浮层按分区并行加载并显示计数，恢复 / 彻底删除后只刷新对应模块并通知外层。移除章节侧栏回收站视图、大纲面板内回收站与角色面板内回收站，`useWriterWorkspace` / `useWriterCharacters` 中相关状态与接口一并删除。`WriterPage` 的回收站开关与刷新编排抽到 `useWriterTrash`，单章导出抽到 `useChapterExport`，页面降至 1462 行，`check:structure` 恢复只剩既有的 `application/characters.rs` 提示。新增 `writer-trash-dialog`、`writer-chapter-export-composable` 用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（108 文件 / 591 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（254 用例）。

2026-12-10 W3 回收站分区验证：`documents_list` 新增 `scope`（`chapter` / `outline`），`DocumentRepository::list` 按范围追加 `outline_kind` 条件；章节回收站固定传 `scope=chapter`，只列章节；大纲面板新增独立「回收站」，通过 `scope=outline` 加载并提供恢复 / 彻底删除。省略 `scope` 的旧调用仍返回全部文档，保持兼容；此前「大纲删除后到章节回收站恢复」的行为已被本条替换。Rust 新增 `recycle_bin_lists_are_scoped_by_chapter_and_outline`；前端大纲面板新增回收站用例（共 5 个），工作区回收站断言补充 `scope`。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（106 文件 / 582 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（254 用例）。

2026-12-10 W3 大纲删除入口验证：`WriterOutlinePanel` 增加列表右键菜单，当前提供「删除大纲」，确认后调用 `documents_delete` 软删除，当时从章节回收站恢复（后续改为独立大纲回收站，见上一条）；删除后刷新列表，若删除的是当前打开文档则由 `WriterPage` 清空编辑器，避免自动保存写回已删除记录。前端新增右键删除用例，大纲面板共 4 个用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（106 文件 / 581 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`。

2026-12-10 W3 章节与大纲解耦修正：章节视图（目录 / 列表 / 容量 / 全书字数 / 作品统计）改为只按 `outline_kind IS NULL` 判断，角色绑定不再影响章节归属；`documents_outline_list` 只返回 `outline_kind` 非空的文档，绑定只把条目归为 `character`。角色档案的设定大纲选择器改读大纲文档并标注分类，「新建角色设定大纲」创建 `outline_kind = other` 的大纲文档；旧数据中绑定到章节的角色保留绑定，但界面提示该章节已不再是设定文档，需改选或新建大纲文档。Rust 测试调整为验证旧章节绑定不影响章节列表、大纲只收大纲文档；前端新增「新建角色设定大纲会创建大纲文档并绑定」用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（106 文件 / 580 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（253 用例）。

2026-12-10 W1-E 角色分组与章节刷新验证：`WriterCharacterDialog` 的「角色分组」由原生下拉改为独立选择弹窗（未分组 / 已有分组勾选 / 新建分组），弹窗内可直接创建分组并自动选中，创建后通过 `groupsChanged` 通知面板刷新分组；`WriterPage` 在角色变更后同时执行 `workspace.loadDocuments()`，修复绑定或解绑设定大纲后章节目录仍显示旧列表的问题；绑定弹窗补充「设定大纲复用普通文档，绑定后从章节目录移到角色设定」说明。前端新增「角色分组弹窗可选择与新建分组」用例，角色面板共 13 个用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（106 文件 / 579 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`。

2026-12-10 W3 大纲第一期验证：新增 `0025_outline_documents.sql`（`documents.outline_kind` + CHECK + 索引），后端 `documents_create` 支持 `outlineKind` 并新增 `documents_outline_list`；章节视图（目录 / 列表 / 容量校验 / 全书字数 / 作品统计）只按 `outline_kind IS NULL` 判断，角色绑定不影响章节归属，大纲文档不计入字数，回收站保留。前端启用侧栏「大纲」标签，新增 `WriterOutlinePanel`（分类筛选 / 计数 / 字数 / 更新时间 / 单击打开）与 `WriterOutlineDialog`（标题 + 分类，创建后直接编辑），「角色设定」由角色绑定文档自动汇总；列表不显示云同步状态。新增 ADR 0011，并更新 ADR 0009 / 0010 的状态。测试：Rust 新增 `outline_documents_are_separated_from_chapters` 覆盖分类派生、旧章节绑定不影响章节列表、字数排除与非法分类；前端新增 `writer-outline-panel.test.ts`（3 用例）与侧栏大纲标签用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（106 文件 / 578 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（253 用例；`application::backup::tests::applies_pending_restore_and_keeps_safety_copy` 在 Windows 上偶发 `os error 5` 文件占用失败，属既有备份测试抖动，与本轮改动无关）。

2026-12-10 W1-E 角色定向验证：新增 `0019_writer_characters.sql`、`0020_writer_characters_fts.sql`、`CharacterService` / `CharacterRepository` / `CharacterGroupRepository`、`characters_*` / `character_groups_*` commands 与 DTO；前端新增 `characters` service、`useWriterCharacters`、`WriterCharacterPanel` / `WriterCharacterDialog`，写作页侧栏「角色」标签与 `?character=<id>` 深链，全局搜索新增角色分组。Rust 覆盖分组 CRUD / 解散分组 / 角色 CRUD / 乐观锁冲突 / 排序校验 / 回收站 / 彻底删除 / FTS 与软删除过滤；前端覆盖侧栏标签切换与插槽替换、角色面板分组 / 搜索 / 新建 / 删除 / 回收站恢复。

2026-12-10 W1-E 角色增强验证：新增 `0021_character_profile.sql`（一句话简介 / 别名识别开关 / 自定义属性 / 设定文档绑定 / 高亮色）、`0022_character_appearances.sql`、`0023_character_relations.sql`；后端新增 `CharacterAppearanceService` / `CharacterRelationService`、出场扫描命令与关系 CRUD 命令；前端扩展 `WriterCharacterDialog`（分区表单、设定章节选择器、属性结构复制 / 应用、角色联动入口）、新增 `WriterCharacterAppearancesDialog` / `WriterCharacterRelationsDialog` / `useWriterCharacterHighlights`，写作编辑器按角色名与识别别名高亮正文。Rust 覆盖识别别名扫描 / 重新扫描覆盖 / 关系无向去重 / 自反与跨作品校验；前端覆盖角色高亮适配器与角色面板扩建。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（104 文件 / 563 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（250 用例）。

2026-12-10 W1-E 角色交互补全验证：`CharacterDetailDto` 补 `introPreview`（与摘要契约一致，按 120 字符截断）；`WriterCharacterPanel` 增加角色卡片右键菜单（编辑 / 打开角色设定大纲 / 出场记录 / 删除）与「设定」绑定标记，出场记录列表可点击跳转章节；`WriterCharacterDialog` 的设定大纲选择器支持标题搜索、空态与「保存后可打开」提示，绑定已保存时提供「打开」入口，弹窗内也可直接打开大纲；`WriterPage` 复用章节打开流程。前端定向测试 4 个新增用例覆盖菜单项显隐、打开大纲事件、出场记录跳章与未保存绑定不提供打开入口。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（104 文件 / 567 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（252 用例）。

2026-12-10 W1-E 角色关系双向称谓验证：新增 `0024_character_relation_labels.sql`，把 `character_relations.label` 升级为 `from_label` / `to_label` 并回填旧数据；后端 domain / repository / application / DTO / command 同步收紧校验（两个称谓至少填一个），按角色 ID 规范排序时同步交换称谓，避免方向错位。前端 `WriterCharacterRelationsDialog` 改为双向称谓输入（动态显示「A 对 B」与「B 对 A」）、新增关系预选当前角色与另一角色、未填称谓时禁用保存、关系卡片展示双向称谓 / 描述 / 编辑删除入口，图上称谓按字符宽度绘制并贴近被称呼的一方。测试新增 `writer-character-relations.test.ts`（4 用例）覆盖预选与禁用、双向保存、卡片信息、图上标签朝向；Rust 关系测试覆盖排序交换后的称谓方向与「至少一个称谓」校验。

2026-12-10 W1-E 角色列表信息补全验证：`useWriterCharacters` 新增 `appearances` / `loadAppearances` / `appearanceOf`，进入面板时并行读取 `characters_appearances_overview`，失败降级为空表且不覆盖角色列表错误；未扫描角色按 0 次 / 0 章展示。`WriterCharacterPanel` 卡片新增标签胶囊（最多两个，其余折叠 `+N`，完整标签在 title）与独立可点的「出场 N 次 · 涉及 N 章」行；`WriterCharacterAppearancesDialog` 扫描成功后 emit `refreshed`，面板据此刷新统计。前端用例新增「卡片展示标签胶囊与出场统计，未扫描时按 0 计」，共 10 个角色面板用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（105 文件 / 572 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（252 用例；其间出现 1 次未能复现的单例失败，随后连续 9 次全量通过）。

2026-12-10 W1-E 角色只读详情验证：修复「单击角色直接进入编辑」与「单击列表误进出场记录」两处交互。新增 `WriterCharacterDetailDialog`，布局对齐角色详情稿：头像 + 名称 + 出场概况，依次展示一句话简介、角色分组、别名（参与 / 不参与正文识别）、自定义标签、自定义属性、设定大纲（解析标题并可直接打开）、正文高亮色，并把「出场记录」「角色关系」收进底部联动行；列表卡片的出场统计改为随卡片一起进入详情，出场记录只保留右键菜单与详情入口。详情内「编辑角色」复用已加载详情切换 `WriterCharacterDialog` 表单，保存后回到详情；右键菜单与 `＋` 新建仍直接编辑。详情加载失败保留弹窗并显示错误，Esc 可关闭。前端用例新增 2 个（只读优先于编辑且不触发出场记录请求、保存后回到详情），角色面板共 12 个用例。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（105 文件 / 574 用例）、`pnpm build`、`check:theme`、`check:structure`（仅 `application/characters.rs` 818 行提示）、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（252 用例）。

2026-12-10 W1-E 角色高亮色自定义验证：角色编辑弹窗的「正文高亮颜色」在原有 8 色预设与「默认」之外，复用 `WriterColorPicker`（HSV 取色器 + 十六进制输入 + 同款预设）支持任意 `#RRGGBB` 自定义颜色，选色后即时回显当前色值；后端 `normalize_color` 原本就校验 7 位十六进制，无需改动。前端用例在「保存后回到详情」中断言取色器可写入 `#123456` 并进入 `updateCharacter` 参数。全量验证：`pnpm typecheck`、`pnpm lint`、`pnpm test`（105 文件 / 574 用例）、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（252 用例）。

2026-12-09 W1-D 备忘录定向验证：新增 `0017_memos.sql`、`0018_memos_fts.sql`、`MemoService` / `MemoRepository`、`memos_*` commands 与 `/writer/memos` 页面；列表支持 `limit` / `offset` 分页与 `total`，页面为瀑布流卡片墙 + 每页 20 条页码分页 + 大尺寸编辑弹窗。弹窗复用不含图片的 `WriterToolbar` 富文本工具栏，并通过 `memoFiles` 支持单条 Markdown / TXT 导出与单文件导入新建。备忘录同时接入 `search_memos`，全局搜索新增备忘录分组并可经 `?memo=<id>` 回到编辑弹窗。Rust 侧覆盖创建 / 列表过滤 / 分页 / 乐观锁冲突 / 重命名 / 软删除 / 恢复 / 彻底删除 / 非法输入 / FTS 检索与软删除过滤，前端覆盖 service、`useWriterMemos` 分页与回退、`useAutoSave`、备忘录文件导入导出、`WriterMemosPage` 组件交互及 IPC fixture 契约。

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

2026-12-08 正文格式工具栏视觉定向验证：`WriterToolbar` 的符号按钮换成 18px 线性 SVG 图标，按钮高度从 28px 提到 32px 并补 `aria-label` 与焦点环；新增 `writer-toolbar` 前端测试（4 个用例），覆盖图标数量、命令调用、撤销/重做禁用与链接态。

2026-12-08 顶部导航图标定向验证：新增 `WriterNavButton` / `WriterNavIcon`，把码字台、目录、搜索、查找、章节历史、字体、排版、更多、删除统一为「16px 线性图标 + 10px 文字」按钮，并补 `aria-pressed`、危险态与空状态栏复用；新增 `writer-nav-button` 前端测试（5 个用例）。

2026-12-08 版心宽度定向验证：行宽上限从 1600px 提到 4000px，设置大于窗口宽度时由 `--writer-gutter` 自动铺满并保留 24px 最小边距；排版面板滑杆与归一化共用 `WRITER_CONTENT_WIDTH_RANGE`，`writer-typography` 补上界收敛断言。

2026-12-08 底部状态栏定向验证：移除与顶部设置重复的「排版」入口，保留「打字机」「专注」；新增 `writer-status-bar` 前端测试（2 个用例），覆盖入口集合与切换事件。

2026-12-09 章节分组定向验证：顶部原生下拉改为「移到…」按钮 + `WriterFolderPicker` 层级弹层，分卷 / 文件夹分级展示并标注「当前」，与侧栏「全部 / 未分组 / 分卷」筛选在命名和职责上分开；新增 `writer-folder-picker` 前端测试（3 个用例）。

2026-12-09 自绘标题栏定向验证：主窗口改为 `decorations: false`，新增 `WindowTitleBar` / `WindowControlIcon`，标题栏颜色跟随语义 token；拖动与双击最大化使用 `data-tauri-drag-region="deep"`，最小化 / 最大化 / 关闭走 Tauri 窗口 API，并补充 `default` capability 的窗口控制权限；新增 `window-title-bar` 前端测试（4 个用例）。浏览器开发模式与独立阅读窗不渲染自绘标题栏。

2026-12-09 码字统计定向验证：新增 `writing_sessions` 表、`WritingStatsService` / repository / command 与统计页「码字统计」视图；写作页 `useWriterSessionStats` 按实际输入累计时长与新增字数，每 60 秒或离开写作页写入，隐藏窗口与超过 2 分钟的空档不计时。新增 `writer-session-stats` 前端测试（4 个用例）与 `writing_stats` Rust 测试（2 个用例）。

2026-12-09 宽屏布局定向验证：统计页与知微页取消固定窄栏，改为与主内容同宽；统计页周期图表与概览在宽屏并排，热力图 / 日历居中，作品排行 2–3 列；知微摘录 / 笔记 2–3 列，笔记编辑区限制可读宽度；搜索页分组改为 2–3 列流式排列，长分组默认预览 6 条并可展开，展开后结果区域固定最大高度并内部滚动。新增 `search-page-layout` 前端测试（2 个用例），覆盖预览、展开 / 收起与换词重置。

2026-12-09 富文本格式栏定向验证：写作页顶部工具栏把粗体、标题、列表、引用、代码、链接、图片、分割线收进「格式」入口，点击后在工具栏下方浮出，不改变正文布局；点击外部、Esc 或打开其他浮层时收起；撤销 / 重做保持常驻。新增 `writer-format-bar` 前端测试（4 个用例），`writer-toolbar` 调整为 6 个用例，覆盖默认收起、展开后命令转发、链接态、Esc / 外部点击与浮层互斥。

2026-12-09 敏感词库定向验证：新增完全本地的敏感词检测：内置分类示例词库（色情低俗 / 暴力血腥 / 赌博违禁 / 违法犯罪）、自定义词（最多 500，支持单条添加与 txt 批量导入）、逐词或整体停用；Aho-Corasick 一次扫描全文，ProseMirror 装饰渲染半透明底色高亮，状态栏显示命中数量并可打开词库弹窗，实时检测默认关闭。词库弹窗采用两栏布局：左侧实时检测、词库来源（平台 / 云端标注未接入）与标记颜色（8 色调色板 + 自定义取色器），右侧本地自定义词与内置默认词库面板；txt 导入弹窗忽略空行、`#` 与 `//` 注释，支持换行 / 逗号 / 顿号 / 分号分隔，单词上限 128 字符。设置写入 `ui.writer.sensitiveWords`，Rust 白名单同步加入；未引入第三方词表，参考项目的 AGPL 代码与词表均未复用。新增 matcher、词库状态、词库弹窗与导入弹窗测试，扩展 adapter、状态栏用例。

2026-12-09 表格基础功能定向验证：新增 `@tiptap/extension-table`（MIT），写作格式条加入「表格」按钮与 8×8 网格选择器，点击插入带表头表格；光标在表格内时显示「+行 / −行 / +列 / −列 / 删表」。表格随正文 JSON 保存，并接入 GFM Markdown 导入导出，移除“Markdown 表格暂不支持导入”的警告。新增 `writer-table-picker` 测试，扩展 adapter、format-bar、toolbar 与 markdown 用例覆盖插入、行列编辑、选择器边界与导出。

2026-12-09 图片节点定向验证：图片扩展新增 `align`（左 / 中 / 右）属性与原生 DOM 可拖拽缩放节点视图（不依赖 Vue 上下文，`new Editor` 与 Markdown 转换均可安全使用），主编辑器以 `resizable` 配置启用；图片左上角拖动抓手使用指针事件移动：拖动时按顶层块边界显示落点横线，松手后删除原节点并插入目标位置，靠近窗口上下边缘自动滚动，Esc / pointercancel 取消；右下角拖拽时只预览宽度，松手才写入一次文档，范围 10%–100%，居中图片按两侧同步扩展计算。选中图片后格式条提供对齐与宽度选项，旧文档无宽度属性时仍按 100% 显示。`writer-editor-adapter` 新增节点视图渲染、宽度 / 对齐写入、拖拽夹取与移动取消用例。

2026-12-09 富文本工具与图片 / 链接定向验证：格式条新增下划线、行内代码、正文段落、清除格式；链接改为独立弹窗输入，去掉 WebView 不支持的 `window.prompt`，空选区直接插入带链接的地址文本，并支持编辑 / 移除链接；图片节点新增 `width` 属性（按正文宽度百分比），插入默认 50%，选中图片后格式条出现 25% / 50% / 75% / 100% / 原图选项，正文图片样式改为块级居中。新增 `WriterLinkDialog`，扩展 `writer-format-bar`、`writer-editor-adapter` 用例覆盖新命令、链接弹窗协议校验与图片宽度。

2026-12-09 写作页布局定向验证：顶部工具栏改为横跨整个窗口的通栏，目录与正文从工具栏下方开始分栏；作品名从工具栏移到自绘窗口标题栏中央，由 `useAppTitle` 写入并在离开页面时清空，居中标题不拦截拖动。`window-title-bar` 新增居中标题用例，`writer-page-p0` 改为断言标题栏数据源。

2026-12-09 每日码字计划定向验证：底部状态栏新增「今日已写 / 每日目标」进度入口，点击在状态栏上方浮出「码字记录」卡片，含进度环、完成百分比、超额 / 剩余提示、本次码字、码字速率、专注时间、空闲时间与连续天数；卡片可拖动标题栏移动、限制在主窗口内、双击复位，卡片内可打开设置弹窗修改目标。目标写入 `ui.writer.dailyGoal`（默认 4000，范围 100–100000），今日已写按 `writing_sessions` 汇总当天跨作品新增字数，页面可见时每分钟刷新，卡片打开时每秒刷新会话快照。Rust 设置白名单同步加入该键。新增 `writer-daily-goal`、`writer-daily-goal-card`、`writer-daily-goal-dialog` 三个测试文件，并扩展 `writer-status-bar`、`writer-session-stats` 与 Rust `settings` 用例。

每次修改后以实际命令输出为准，不沿用本文件的旧结果。

## 6. 文档漂移提醒

- 2026-12-15 许可证切换校正：项目自身代码由 MIT OR Apache-2.0 双许可改为 **GPL-3.0-only**（详见 [ADR 0016](ADR/0016-license-policy-gpl.md)，ADR 0013 标记为已被取代）；根目录只保留 `LICENSE` 与 `src-tauri/LICENSE`（GPLv3 全文），下列 2026-12-12 许可证决策记录为历史演进，仅作溯源。
- 2026-12-13 外观大类收敛校正：`READER.md` / `WRITER.md` / `UI_GUIDELINES.md` 5.6–5.9 / `FRONTEND.md` 主题段此前写「浮层配色 `chromeTone` 跟随本页 / 跟随应用外观」「背景图另有 `inheritAppearanceBackground` / `followAppearanceBackground` 开关」「阅读器配色模式为跟随 / 浅色 / 深色」，已改为「一个大类二选一统管主题色、浮层、侧边栏与背景图四项；跟随为纯镜像、不可逐项覆盖；独立才逐项自定义，浮层与侧栏分颜色 + 不透明度」；删除 `--ripple-app-*` 与 `appChromeVars()` 描述，补上 `appPalette.ts` 与旧字段迁移。历史阶段 2c / 2d 记录保留原语义，仅作演进记录。
- 2026-12-13 浮层透明度文档校正：`UI_GUIDELINES.md` 5.4 / 5.6 / 5.7 / 5.8 / 5.9 与 `FRONTEND.md`、`READER.md`、`WRITER.md` 原写「`chromeOpacity` 只调 `--ripple-surface` / `--ripple-muted` 次级表面」「跟随应用外观时移除 `data-*-theme`」，已改为「`.chrome-scope` 重映射全部浮层 token + 0%–100% 同时作用于侧栏 + 正文 token 留在根节点」；补上 `--ripple-chrome*`、模态对话框不随滑杆变化与码字台背景层不再遮挡侧栏。
- 2026-12-13 码字台背景图契约校正：`IPC_API.md` 新增「码字台背景图」命令表与约定（含 `ui.writer.background` 会被 `settings_get_all` 返回但不在白名单）、`WRITER.md` / `UI_GUIDELINES.md` / `FRONTEND.md` 补上独立背景图入口、三处背景图作用域与 `backgroundLayer.ts` 共用绘制规则；此前多轮文档写的「写作台独立背景图仍属阶段 2b，未实施」已由本轮验证基线取代。新增 [验证计划](validation/writer-background/README.md)。
- 2026-12-13 浮层配色文档校正：`UI_GUIDELINES.md` 5.4 / 5.6 / 5.7 / 5.8 / 5.9 与 `FRONTEND.md`、`READER.md` 第 10 节、`WRITER.md` 写作设置段原写「码字台在 `<main>` 局部覆盖 token」「浮层统一随阅读配色切换」，已改为「写作页根节点注入 + `data-writer-theme` 重放 + 浮层 `chromeTone` / `chromeOpacity` 单独控制」，并补上 `chromeVars.ts`、应用外壳侧栏作为第三套作用域、跟随应用外观时正文仍用具体色值；`SettingsPage` 的「跟随与独立」说明同步。
- 2026-12-13 独立配色文档校正：`UI_GUIDELINES.md` 5.4 / 5.6 / 5.7 / 5.9 与 `FRONTEND.md` 1.0 / 主题段、`READER.md` 第 10 节、`WRITER.md` 写作设置段原写「码字台始终跟随外观主题与配色」，已改为三处作用域各自可跟随或独立，并补上 `writerPalettes.ts`、稿纸预设、自定义正文色、局部 token 覆盖与浓度例外；本文件页行数校正为 `ReaderPage` 1450、`WriterPage` 1499。
- 2026-12-13 外观文档校正：`UI_GUIDELINES.md` 5.4 的「主题偏好写入 localStorage 的 `ripple.appearance`」已改为 `settings_set` → `app_settings.ui.appearance`（旧键只用于一次性迁移）；5.6 / 5.7 与 `FRONTEND.md`、`READER.md` 补上 `--appearance-scrim`、背景浓度、三处作用域、`data-reader-theme` 局部重放与术语色取色路径；本文件页行数校正为 `ReaderPage` 1450、`WriterPage` 1497。
- 2026-12-13 页面清单校正：以路由表与 `src/**/pages/` 为准，确认 14 个页面与 14 条路由一一对应，无孤儿页面、无缺失组件；`docs/FRONTEND.md` 结构树已同步为 `WindowTitleBar` + `Sidebar` + `MainView` + `NoticeHost`，补齐 `WriterDeskPage` / `WriterMemosPage` / `WriterSortPage` / `StatsPage` / `NotFoundPage`，删除不存在的 `KnowledgePage` 与旧 `Topbar / Breadcrumb / WindowControls` 画法；`AGENTS.md` 中「M4 / M5 尚未实现」的过时描述改为按 CURRENT_STATE 的已实现范围与剩余项表述；本文件页行数校正为 `ReaderPage` 1445、`WriterPage` 1495。
- 2026-12-12 提示消息统一：新增 `src/composables/useNotice.ts` 与 `src/components/ui/NoticeHost.vue`，主窗标题栏下方、阅读页顶栏下方显示成功 / 信息 / 错误三类瞬时提示（成功 2.5s、信息 3s、错误 6s；悬停暂停、手动关闭、最多 3 条、同 key 复用，`duration: 0` 常驻）；书库详情、写作、摘录、设置与多个写作弹窗的页面内成功提示迁入统一队列，书籍导入完成后由页面内进度转为一次提示（`useBookImport`，书库首页同步生效），页面级错误仍用 `ErrorBanner`，任务进度留在页面或状态栏；`useReaderNotice` 改为复用全局队列，窗口打开失败、复制失败、快读异常等阅读器错误改用 error 样式（6s）；提示达到上限时优先移除自动消失的条目，全部常驻时才移除最早一条；悬停期间同 key 更新不会重启倒计时。同步 `UI_GUIDELINES.md` / `FRONTEND.md` 的提示分类与层级（全局提示层 80），并标注复制路径、查找替换计数等控件级就地反馈不走全局提示。全量验证：`pnpm test`（131 文件 / 714 用例）、`pnpm typecheck`、`pnpm lint`、`pnpm build`、`check:theme`、`check:structure`、`check:layers`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（355 用例通过，1 个手工冒烟用例默认忽略；首轮 `applies_pending_restore_and_keeps_safety_copy` 复现既有 Windows `os error 5` 文件占用抖动，单独重跑通过）。真机 `pnpm tauri dev` 尚未冒烟。
- 2026-12-12 许可证决策：项目自身代码采用 **MIT OR Apache-2.0** 双许可，新增 `LICENSE-MIT` / `LICENSE-APACHE`，撤销 PolyForm Noncommercial 方案；详见 [ADR 0013](ADR/0013-license-policy.md)。
- 2026-12-12 已校正：基线更新为 `bfd83d9`，发布准备版本 `0.1.0`；同步 `CURRENT_STATE.md`、`ROADMAP.md`、`ACCEPTANCE.md`、`TESTING.md`（118 文件 / 640 用例）与 `DEPENDENCIES.md`（移除未安装依赖、更新 vitest / eslint / jsdom 等版本）；知识卡片与通用关系按 ADR 0012 移出 V1 范围；新增 `RELEASE.md`；`THIRD_PARTY_NOTICES.md` 已改为 0.1.0 直接依赖清单，传递依赖仍需在正式发版前用 `license-checker` / `cargo-about` 生成。
- 2026-12-11 已校正：基线提交更新为 `dc29ce1`，工作区标注为干净，W1-F 伏笔标注为已提交；同步 `README.md` 的 V1 范围与「当前进度」、`ROADMAP.md` 的 M4 基线与 W1-F 阶段行、`ACCEPTANCE.md` 的验收状态日期、`IPC_API.md` 的 `tags_list` 实体类型（补充 `character`）。`THIRD_PARTY_NOTICES.md` 仍是占位模板，发布前需用 `license-checker` / `cargo-about` 生成真实清单。
- 2026-12-10 已校正：基线提交更新为 `8ab5ba9`，工作区标注为干净；W1-D / W1-E / W3 分类大纲均已提交，M4 状态改为待真机冒烟；角色条目统一按 ROADMAP 的 W1-E 编号表述。`ROADMAP.md` 同步更新基线与 migration 范围，`ACCEPTANCE.md` 补充复选框语义与当前验收状态。
- 此前已修正：基线提交、工作区状态、M4 / W1 状态、写作技术债、定向测试结果；并同步 `WRITER.md`、`FRONTEND.md`、`ROADMAP.md`、`ADR/0008-writer-works-and-memos.md` 与 `DATABASE.md` 的写作现状。
- 2026-12-09 已校正：基线提交 `8a68d1a`、M4 W2 与 M5 状态、`search_history` / `backup_records` 表述；并同步 `ARCHITECTURE.md`、`FRONTEND.md`、`BACKUP.md`、`DATABASE.md`、`IPC_API.md` 与 `ROADMAP.md` 的搜索 / 备份现状。
- `docs/FRONTEND.md` 中的 `useWriterStore` 已标注为未引入全局 Store；M4 使用 `WriterPage` + feature composable 管理页面状态，不提前引入全局 Store。
- 写作前端模块清单已按实际代码更新为 `useWriterWorkspace` / `useWriterAutoSave` / `useWriterTypography` / `useWriterFonts` / `useWriterViewSettings` / `useWriterSidebarFolds`，组件清单同步为 `WriterSettingsPanel.vue` 等现有文件，不再保留 `WriterTypographyPanel.vue`、`WriterMorePanel.vue`。
- `WRITER.md` 已修正作品彻底删除、首次快照与图片导出提示三处与代码不一致的表述；章节排序、隐藏作品进入、删除前保存、右键菜单、单章导出、通用拖拽、长目录、整书导入（TXT / MD / EPUB / DOCX）与追加续写已按 P0–P4b 及导入增强修复并同步。剩余限制为活动目录 10000 章上限、回收站 500 条、单文件导出 5 MB、版本全文预览，以及写作导入暂不支持 PDF。
- `ROADMAP.md` 已修正 W1 仍写「待提交」以及「V1 不新增 migration」的旧说法：W1 已提交，作品层、分组、字数口径、字体与章节排序分别对应 `0010`–`0014` migration。
- 发现文档与代码不一致时，先指出，再更新文档；不要按过时文档改代码。

## 7. 维护规则

- 每个里程碑完成、重大重构完成或平台策略变化后更新本文件。
- 不写按日期的排障日记；历史细节交给 Git 和 `docs/validation/`。
- “规划中 / 后续 / 待接入”不等于已实现。
- 新增功能后同步更新对应专题文档、`ROADMAP.md` 与本文件。
