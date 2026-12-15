# 前端模块设计

> 状态：V1.0 基线
> 读者：前端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)、[IPC_API.md](IPC_API.md)
> 下游：[UI_GUIDELINES.md](UI_GUIDELINES.md)

## 1. 页面结构

```text
AppShell
├─ WindowTitleBar（32px 自绘：品牌 / 当前页面标题 / 窗口控制）
├─ Sidebar（展开 224px / 收起 64px / 隐藏）
│  ├─ 一级：观澜 / 阅读 / 写作
│  ├─ 二级：搜索 / 统计 / 任务 / 设置
│  └─ 底部：知微
├─ MainView
│  ├─ HomePage            /
│  ├─ LibraryPage         /library
│  ├─ BookDetailPage      /books/:id
│  ├─ ReaderPage          /read/:id
│  ├─ WriterDeskPage      /writer
│  ├─ WriterMemosPage     /writer/memos
│  ├─ WriterSortPage      /writer/sort
│  ├─ WriterPage          /writer/works/:workId
│  ├─ ZhiweiPage          /zhiwei
│  ├─ SearchPage          /search
│  ├─ StatsPage           /stats
│  ├─ TasksPage           /tasks
│  ├─ SettingsPage        /settings
│  └─ NotFoundPage        *
└─ NoticeHost（全局提示层）
```

共 14 个页面，与 14 条路由一一对应；`WriterPage` 与 `WriterSortPage` 为隐藏侧栏与自绘标题栏的全屏页，`/writer/memos` 仍保留侧栏。

当前一级导航收敛为「观澜 / 阅读 / 写作」，「搜索 / 统计 / 任务 / 设置」作为二级入口。**知微 · 精读**作为阅读器内的标注、摘录工具层，不单独占一级入口；`/zhiwei` 作为最近摘录的二级页面，从左侧栏底部和阅读侧栏进入，支持按书名 / 标签筛选与关键词搜索。运行环境与资料库路径移到设置页，不再占用首页。知微页与主内容同宽，摘录 / 笔记在宽屏下按 2–3 列排列，笔记编辑区限制在可读宽度内。

主侧栏支持三种状态：展开（完整文字与图标）、收起（64px 图标栏）、隐藏（内容全宽，左侧浮动按钮恢复）。状态写入 `localStorage` 的 `ripple.shell.sidebar`，刷新后保留；图标使用 `AppNavIcon`，颜色跟随当前主题与皮肤。

主窗口使用 32px 自绘标题栏 `WindowTitleBar`（品牌 + 居中的当前页面标题 + 最小化 / 最大化 / 关闭），标题由 `src/app/composables/useAppTitle.ts` 提供，页面挂载时写入、卸载时清空；居中标题为 `pointer-events-none`，不阻断拖动。颜色只取语义 token；拖动与双击最大化走 `data-tauri-drag-region="deep"`，窗口操作走 `src/platform/window` 的 Tauri API，浏览器开发模式不渲染。独立阅读窗与伴读窗保留 Rust 侧原生标题栏。

统计页 `/stats` 与主内容同宽，提供「阅读统计 / 码字统计」两个视图：阅读统计保留原有时长、目标、热力图、书籍排行；码字统计按周 / 月 / 年展示字数、时长、速度、连续天数、活动热力图、日历、时段与作品字数排行。宽屏下周期图表与概览并排，热力图与日历居中，作品排行按 2–3 列排列。码字数据由写作页 `useWriterSessionStats` 在输入时累计，每 60 秒或离开写作页时写入。

书库页支持：

- 网格 / 列表视图切换，分别写入 `ripple.library.view`。
- 自定义分组：全部 / 未分组 / 分组标签、创建 / 重命名 / 删除分组，书籍通过卡片菜单移动分组。
- 搜索书名 / 作者，按最近更新、最早更新、最新创建、书名、文件大小排序。
- 卡片按每批 80 条滚动追加：首屏只挂载一批，滚动接近底部时自动加载下一批，也可点「加载更多」；切换搜索、分组、排序或视图时回到第一批。卡片使用 `content-visibility: auto` 跳过屏幕外布局，封面图片懒加载，书库有几百上千本时不会一次渲染全部卡片。
- 后端 `books_list` 返回全部书籍摘要，不再截断 500 本；搜索 / 分组 / 排序仍在本地完成。
- 卡片点击打开书籍详情浮层，浮层内可继续阅读、跳转编辑页或删除；不再强制跳转详情路由。
- 「导入书籍」按钮与网格加号入口打开文件选择；支持把 EPUB / PDF / TXT / Markdown / Word（`.docx`）直接拖进窗口导入，拖入时显示虚线遮罩。
- 「回收站」入口位于书库页头，列出已删除书籍，可恢复、彻底删除或清空；删除确认文案改为「移入回收站」。
- 书库卡片使用 `BookCover`，有实际封面时显示封面，否则使用标题占位。
- 书籍详情页与详情浮层支持选择 / 更换 / 移除封面，也可把图片直接拖到封面区域；封面复制到 `library/covers/`，支持 PNG / JPG / WebP，最大 10 MB。拖入局部封面区域时不会触发书库整页拖放导入。

### 1.0 码字台与 WriterPage（M4 已接入）

**码字台**是 `/writer` 默认页，按作品展示卡片墙：

- 顶部「码字台 / 备忘录」标签共用 `WriterDeskTabs`；备忘录为独立路由 `/writer/memos`，以瀑布流卡片墙浏览、每页 20 条页码分页，点击卡片打开大尺寸编辑弹窗，弹窗内提供不含图片的富文本工具栏、单条 Markdown / TXT 导出与回收站；列表顶部「导入」可从单个 Markdown / TXT 文件新建备忘录。
- 卡片显示封面（无封面时竖排书名占位）、作品名、作者、卷数 / 章数 / 总字数。
- 「＋」卡片打开新建作品弹窗；作品卡片菜单支持修改信息、隐藏、移动到分组、导出作品、移入作品回收站。作品编辑弹窗的封面区域支持点击选择或直接拖入 PNG / JPG / WebP 图片。
- 分组卡片支持进入筛选、隐藏、改名、解散；作品与分组都支持隐藏，更多菜单「显示隐藏」控制是否展示。
- 顶部排序支持默认顺序、最近更新、创建时间、名称；批量模式支持隐藏、删除、移动到分组。
- 作品与分组卡片按每批 80 条滚动追加：首屏只挂载一批，滚动接近底部时自动加载下一批，也可点「加载更多」；切换视图、分组、排序或隐藏项时回到第一批。卡片使用 `content-visibility: auto` 跳过屏幕外布局，封面图片懒加载，作品上千时不会一次渲染全部卡片。
- 「作品排序」是独立页 `/writer/sort`，作品与分组混合拖拽；排序只保存 `order_index`，不改变最近更新时间。
- 导出作品支持单文件或分章文件夹；分章导出写入 `0000-目录.md` 与 `0001-章节.md`。
- 作品与分组回收站分开；作品支持恢复与彻底删除，彻底删除会清理封面与章节图片文件。
- 更多菜单「导入书籍」以及拖拽支持 `.md` / `.markdown` / `.txt` / `.epub` / `.docx`：由 Rust 解析并按章节拆分，创建作品与多个章节；没有标题时整本作为一章。EPUB 图片与复杂样式降级为 warning；DOCX 按 Heading 1 拆章并保留基础格式；PDF 暂不支持。

**WriterPage** 位于 `/writer/works/:workId`，是隐藏全局导航的全屏写作台：

- 左侧：目录面板顶部为「章节 / 大纲 / 角色 / 伏笔」标签，四个页签均已接入。大纲页签由 `WriterOutlinePanel` 承担：按「全部 / 作品大纲 / 分卷大纲 / 章节大纲 / 灵感记录 / 角色设定 / 其他大纲」筛选并显示各类计数，条目展示标题、分类、字数与更新时间，单击按普通文档打开并复用写作编辑器，右键菜单提供「删除大纲」（确认后软删除，可从大纲面板右上角的「回收站」打开统一回收站并切到「大纲」恢复或彻底删除）；侧栏「＋」打开 `WriterOutlineDialog`，选择标题与分类后创建并直接进入编辑；「角色设定」由角色档案绑定的大纲文档自动汇总，不能手动新建；角色档案的绑定选择器只列大纲文档，绑定只改变大纲内分类，不影响章节目录。大纲文档不进入章节目录，也不计入全书字数。角色页签用独立 `WriterCharacterPanel` 替换章节列表：按分组成员展示、未分组置顶、名称 / 一句话简介 / 别名 / 简介本地搜索、组内拖拽排序、分组增删改；「更多 → 回收站」打开统一回收站浮层并切到「角色」。角色卡片展示高亮色点、标签胶囊（最多两个，其余折叠为 `+N`）、一句话简介（缺省回退别名或简介预览）与「出场 N 次 · 涉及 N 章」，统计来自 `characters_appearances_overview`，进入面板即加载、重新扫描后刷新；单击角色卡片任意位置只打开只读详情 `WriterCharacterDetailDialog`（头像 / 名称 / 出场概况、一句话简介、分组、别名识别状态、标签、自定义属性、设定大纲标题与跳转、正文高亮色，以及「出场记录」「角色关系」联动入口）；出场记录不在列表单击路径上，只能从右键菜单或详情进入。详情内「编辑角色」进入 `WriterCharacterDialog` 表单（名称、分组、一句话简介、别名识别开关、标签、自定义属性、设定大纲绑定、高亮色与富文本简介），分组改为独立选择弹窗，可在弹窗内新建分组并自动选中；保存后回到详情；正文高亮色支持 8 色预设、默认色与 `WriterColorPicker` 任意 `#RRGGBB` 自定义颜色。右键「编辑角色」或 `＋` 新建仍直接打开表单。角色卡片悬停提供「出场」「关系」入口：`WriterCharacterAppearancesDialog` 展示出场次数 / 章节明细并支持重新扫描；`WriterCharacterRelationsDialog` 以 SVG 2D 画布展示关系图，支持拖拽、缩放、聚焦、搜索、未连接角色、分批浏览与关系增删改；关系称谓分双向（A 对 B、B 对 A），新增时预选当前聚焦角色与另一角色，未填写称谓时不可保存，图上称谓贴近被称呼的一方标注。写作编辑器通过 `useWriterCharacterHighlights` 按角色名称与识别别名标注正文。伏笔页签用独立 `WriterForeshadowPanel`：按「全部 / 待埋下 / 待回收 / 已回收」筛选并显示计数，支持标题 / 说明本地搜索；条目展示状态、更新时间与埋下 / 回收原文片段，点击片段可跨章节定位；单击条目打开 `WriterForeshadowDialog` 编辑标题、说明、状态与两个位置锚点，「使用当前选区」读取编辑器当前选区，记录回收位置时状态自动切到「已回收」；「更多 → 回收站」打开统一回收站并切到「伏笔」。正文右键菜单由 `WriterPage` 通过 `ContextMenu` 自绘，提供剪切 / 复制 / 粘贴 / 全选 / 伏笔；选择「伏笔」会切到伏笔页签，有选区时以当前选区预填埋下位置，无选区时打开空白弹窗。`＋` 新建章节，`⋯` 提供新建文件夹与回收站入口。章节目录按 `sortOrder` 稳定排序，可拖拽调整顺序；拖拽先乐观更新，后端失败时恢复原顺序并提示。
- 通过作品 ID 进入时同时加载隐藏作品，避免从码字台「显示隐藏」进入后被退回。
- 章节目录行支持右键菜单：打开、导出章节、重命名、删除章节；单章导出支持 TXT / MD，当前章节会先提交标题并落盘正文再导出。
- 工具栏「导入」支持把 TXT / MD / EPUB / DOCX 解析后追加到当前作品末尾，排序从当前末尾继续；失败整体回滚。
- 活动章节目录通过轻量 `documents_tree` 加载全部元数据，侧栏虚拟滚动，只渲染视口附近的行；搜索在本地过滤，搜索时禁用拖拽。`⋯` 的「回收站」打开写作页统一回收站浮层 `WriterTrashDialog`，浮层按「章节 / 大纲 / 角色 / 伏笔」分区，章节与大纲分别传 `scope=chapter` / `scope=outline` 加载 `documents_list`，角色走 `characters_list`，伏笔走 `foreshadows_list_deleted`。
- 右键菜单统一使用 `src/components/ui/ContextMenu.vue`，作品卡片与分组卡片也复用该组件。
- 章节侧栏与作品排序页的拖拽统一使用 `src/composables/useDragSort.ts`；每个列表用 `scope` 隔离，通用层只产生新顺序，持久化与失败回滚由调用方处理。实现使用 pointerdown / pointermove / pointerup（5px 阈值、`document.elementFromPoint` 命中 `[data-drag-sort-id]`），不使用 HTML5 拖拽事件：Tauri 在 Windows 启用原生文件拖放时会拦截 WebView2 的 HTML5 拖拽。每个可排序项需标注 `data-drag-sort-id` 并绑定 `onPointerDown`。
- 目录面板可折叠，顶部工具栏提供「目录」开关；回收站作为浮层打开，关闭后回到原模块，不切换目录视图。
- 顶部通栏工具栏横跨整个窗口（左侧「码字台 / 目录」；中间「格式 / 撤销 / 重做」；右端「移到…」分组选择、搜索、查找、章节历史、字体、排版、更多、删除），目录与 TipTap 正文在其下方另行分栏，底部状态栏随正文；作品名显示在自绘窗口标题栏中央。富文本格式收进「格式」入口，点击后在工具栏下方浮出，覆盖而非挤压正文，点击外部或 Esc 收起；格式条包含基础表格入口（8×8 网格选择尺寸，表格内提供增删行列 / 删表），导航与文档动作统一用「线性图标 + 10px 文字」按钮，格式条用 18px 图标，章节标题嵌在正文版心上方。
- 没有选中章节时，显示淡化的文档图标和「请新建或选择目录中的章节进行编辑」，不显示大块空状态卡片。
- 底部状态栏右侧显示「今日已写 / 每日目标」进度入口，点击在状态栏上方浮出「码字记录」卡片：进度环、今日已写与完成百分比、超额 / 剩余提示、本次码字、码字速率、专注时间、空闲时间与连续天数，卡片内可修改每日目标；卡片可拖动标题栏移动并限制在主窗口内，双击复位，打开时每秒刷新本次会话数据，点击外部、Esc 或再次点击入口收起。
- 底部状态栏另设「敏感词 N 个」入口，点击打开本地敏感词库：两栏布局，左侧为实时检测开关、词库来源与标记颜色调色板，右侧为自定义词与内置词面板；支持单条添加、txt 批量导入、逐词停用；开启后正文命中词显示可自定义颜色的半透明底色高亮，检测不离开本机。
- 右侧：统一的「写作设置」抽屉（字体 / 光标 / 排版 / 稿纸 / 更多分页），按需显示；排版页签包含字号、行高、行宽、段间距、首行缩进、稿纸线条，更多页签包含系统时间、底部信息栏、码字速度、目录自动定位、码字音效与码字特效、打字机 / 专注，以及外观分类（跟随设置 · 外观 / 独立配色）与独立模式下的稿纸配色、自定义纸色、纸色浓度、自定义正文色、浮层与侧边栏颜色 / 不透明度。跟随时四项纯镜像应用外观，不显示本页颜色控件。码字音效支持内置合成音色与本地导入短音效，码字特效通过独立覆盖层渲染，不修改正文。
- 版本历史使用浮层对话框：左侧版本列表，右侧全文预览，底部「与当前正文对比」；新增、删除用语义色高亮，恢复前强制章节快照。顶部「设置」再开历史设置浮层，可查看占用、配置间隔与保留数量、按范围清理自动版本。浮层顶部另有「写作回放」标签，基于版本帧提供时间分组列表、播放/暂停、上一/下一、速度与拖动刻度，预览只读可复制。
- 顶部「搜索」打开右侧全文搜索面板，按当前作品过滤章节；结果显示每章命中次数，片段高亮命中词；点击后打开对应章节并定位首个匹配，不离开写作页。
- 行宽可在 520–4000px 之间调整，默认 1400px；设置值超过窗口可用宽度时自动铺满，左右保留 24px 最小边距。旧 760px 默认值会自动升级。

页面只做布局与组合；作品 / 文档 / 文件夹 / 版本 / 资源调用 feature service，编辑器统一走 `EditorAdapter`。文件夹重命名/删除等仍使用原生确认框，后续可替换为共享弹窗组件。

**SearchPage** 位于 `/search`，侧栏「搜索」入口：输入 250ms 防抖调用 `search_all`，结果按写作章节、备忘录、角色、书籍、书库章节、摘录与笔记分组；写作结果通过 `?document=` 打开当前作品内的对应章节，备忘录结果通过 `?memo=` 打开编辑弹窗，角色结果通过 `?character=` 打开当前作品的角色标签与编辑弹窗。分组在宽屏下按 2–3 列流式排列，单个分组默认只预览前 6 条，可展开其余结果；每组结果区域固定最大高度并在卡片内部滚动，长列表不会把其他板块挤出视野。

### 1.1 设计 Token 与基础组件

- 颜色只从 `src/styles/tokens.css` 的语义变量取，`src/styles/main.css` 用 `@theme inline` 映射为 Tailwind 工具类。
- 页面使用 `bg-canvas`、`bg-surface`、`text-ink`、`text-accent`、`border-line`、`text-danger` 等语义类。
- 按钮、卡片、输入框、错误提示、空状态、页头统一使用 `src/components/ui/` 下的组件。
- 操作反馈统一走 `src/components/ui/NoticeHost.vue` + `src/composables/useNotice.ts`：主窗标题栏下方居中显示，成功 / 信息 / 错误自动消失，长任务结果可设常驻；页面级错误仍用 `ErrorBanner`，保存状态与任务进度留在状态栏或页面内，不在页面里各自维护 `ref` + `setTimeout`。
- 高亮名称与兜底色在 `src/theme/highlightColors.ts`；阅读器实际高亮色由当前阅读配色的 `highlight` 集合提供。
- 主题与预设皮肤在 `src/theme/useAppearance.ts`、`src/theme/skins.ts`，设置页「外观」切换；偏好经 `settings_set` 写入 `app_settings` 的 `ui.appearance`。外观同时支持一张自定义整体背景图：前端通过 `appearance_background_set_image` / `appearance_background_clear_image` 导入或移除，图片托管在 `library/backgrounds/`，相对路径由后端写入只读键 `ui.appearance.background`，随 `settings_get_all` 一起加载。
- 「外观」还提供自定义背景图的「背景浓度」（10%–90%，默认 50%），与主题、皮肤同写在 `ui.appearance`；遮罩强度落到语义变量 `--appearance-scrim`，预设皮肤沿用固定纸纹浓度。设置页同时说明三处作用域：设置·外观只管应用外壳；码字台与阅读器各有一个二选一的「外观分类」，统管主题色、浮层、侧边栏与背景图四项。`ui.writer.view.appearanceMode` 与 `ui.reader.preferences.appearanceMode` 取 `follow` 时四项纯镜像应用外观，本页不注入颜色、不显示逐项覆盖；取 `independent` 时四项都归本页：码字台用 `src/theme/writerPalettes.ts` 的稿纸配色、自定义底色 / 浓度 / 正文色与自己的 `ui.writer.background`，阅读器用 `appearanceSide` 选浅 / 深侧、4 套阅读配色、自定义背景色 / 正文色与阅读器背景图。两侧独立时各有 `chromeColor` / `sidebarColor`（空值从本页纸色派生）与 `chromeOpacity` / `sidebarOpacity`（0%–100%，默认 100%）控制浮层与侧栏颜色和浓度；浮层容器统一带 `chrome-scope`，把语义 token 重映射到 `--ripple-chrome*`，正文 token 留在页面根节点。跟随时不注入本页 token，浮层与正文直接继承应用外观；独立时由 `chromePaletteVars()` 从本页纸色派生。0% 时浮层只剩文字与边框，背景图可完全透出。浮层派生值统一由 `src/theme/chromeVars.ts` 生成。码字台背景图另由 `src/features/writer/services/writerBackground.ts` 通过 `writer_background_*` 命令读写 `ui.writer.background`，与 `ui.writer.view` 分开；`useWriterAppearance` 按明暗侧选出 slot，`backgroundSlotStyle()`（`src/theme/backgroundLayer.ts`）生成写作页根节点的背景层，阅读器背景服务复用同一函数。
- 设置页按「外观 / 备份与恢复 / 数据与存储 / 关于本机」四个 tab 分类；切换 tab 只切换视图，页内数据在加载时一次读取。
- 「数据与存储」展示数据根目录、数据库、资料库各子目录（书籍 / 附件 / 封面 / 背景 / 字体 / 音效 / 导出）、缓存、备份、日志与导入临时目录；每项显示递归大小，并可打开系统文件管理器或复制路径。
- 「数据与存储」提供「更改位置」：选择空目录后复制当前资料库，校验通过后写入 `library-root.json` 并重启；数据库、缓存、备份、日志不迁移。迁移前可选择是否删除旧资料库：选择删除时写入 `library-cleanup.json`，重启后后台校验并清理，失败下次启动重试；选择保留则旧资料库作为安全副本。
- 「系统与临时」提供「更改位置」：数据库使用 `VACUUM INTO` 快照，备份目录整体复制，缓存、日志与导入临时文件在新位置重建；写入 `system-root.json` 并重启。可选择删除旧系统数据（写入 `system-cleanup.json`，重启后清理），资料库不随系统数据迁移。
- 「数据与存储」同时显示系统数据盘与资料库盘剩余空间，低于 2 GB 时给出迁移或清理提示。
- 阅读排版与阅读配色在 `src/theme/readerPalettes.ts`、`src/features/reader/services/readerPreferences.ts`，偏好经 `settings_set` 写入 `app_settings` 的 `ui.reader.preferences`；阅读页局部覆盖语义 token，不影响应用皮肤。`chromePinned` 控制阅读页顶栏/底栏固定或自动隐藏。
- 启动时由 `src/services/settings.ts` 调用 `settings_get_all` 一次性加载 `ui.` 前缀设置，并把旧 `localStorage` 键迁移到数据库；旧键仅在写入成功后删除。
- 保留在 `localStorage` 的只有 UI 状态：侧栏 `ripple.shell.sidebar`、书库视图/排序/分组、窗口位置、RSVP 面板开关等。
- 设置页「备份与恢复」支持创建完整 ZIP（SQLite 快照 + `library/` + SHA-256 清单，跳过 `library/fonts/`）和从备份恢复；恢复先校验并暂存，重启后应用，当前数据自动保留安全副本。
- 自动备份可配置开关、目录、频率与保留份数；应用打开时定期检查，成功后轮转 `ripple-auto-*.zip`，手动备份不会被清理。
- 章节快照可配置开关、频率与保留份数；自动保存成功后节流写入 `backups/chapters/` 的 `.txt + .json`，关闭、离开和删除前强制快照。
- `pnpm check:theme` 阻断裸 hex、Tailwind 默认调色板与旧品牌别名。
- 新增页面必须同时适配浅色、深色和至少一套皮肤；阅读器新表面要单独处理 iframe/canvas 主题。

最终导航名称与视觉层级在 UI 设计阶段调整，以上是功能结构基线。品牌模式命名见 [BRAND.md](BRAND.md)。

## 2. Pinia Store 划分

> 现状：`main.ts` 已注册 Pinia；`useReaderStore` 已落地，仅发布阅读器跨组件只读上下文（书籍、模式、进度快照），业务逻辑仍在页面与 composable。其余 Store 仍为目标规划。
>
> M4 首版不新增全局 `useWriterStore`：写作状态由 `WriterPage` + feature composable（文档工作区、自动保存、版本、Markdown）管理，避免过早全局化。若后续出现跨页面共享写作状态，再引入 Store。

- `useAppStore`：应用初始化、全局状态。
- `useLibraryStore`：书库列表、筛选与选择状态。
- `useReaderStore`：当前书籍、阅读进度、阅读偏好。
- `useWriterStore`：当前文档、保存状态、编辑器状态（M4 未引入全局 Store；当前由 `WriterPage` + feature composable 承担）。
- `useKnowledgeStore`：摘录、笔记、标签。
- `useSearchStore`：搜索条件、结果和历史。
- `useSettingsStore`：设置数据。

Store 只负责状态和状态动作，不成为业务逻辑的大杂烩。复杂业务调用对应 service。

## 3. 前端 IPC 封装

```ts
// services/ipc/invoke.ts
import { invoke } from '@tauri-apps/api/core'

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(command, args)
}
```

```ts
// services/ipc/commands.ts
export const Commands = {
  booksImport: 'books_import',
  booksList: 'books_list',
  // M4 已接入
  documentsCreate: 'documents_create',
  documentsUpdate: 'documents_update',
  // M5 已注册
  searchAll: 'search_all',
} as const
```

各业务模块进一步封装自己的 service，页面不直接拼接命令字符串。

## 4. TypeScript 类型

```ts
export interface Book {
  id: string
  title: string
  authors: string[]
  format: 'epub' | 'pdf' | 'txt' | 'md'
  coverPath?: string
  createdAt: string
  updatedAt: string
}

export type ReaderLocator =
  | { type: 'epub'; cfi: string; href?: string }
  | { type: 'pdf'; page: number; x?: number; y?: number }
  | { type: 'text'; chapter: number; offset: number }

export interface DocumentFolder {
  id: string
  parentId: string | null
  name: string
  sortOrder: number
  documentCount: number
  createdAt: string
  updatedAt: string
}

export interface DocumentSummary {
  id: string
  folderId: string | null
  title: string
  wordCount: number
  revision: number
  preview: string
  createdAt: string
  updatedAt: string
  deletedAt: string | null
}

export interface DocumentDetail extends DocumentSummary {
  contentJson: Record<string, unknown>
  contentText: string
}

export interface DocumentVersionSummary {
  id: string
  documentId: string
  versionNumber: number
  isAuto: boolean
  changeSummary: string | null
  preview: string
  createdAt: string
}
```

前后端字段命名通过序列化规则统一：Rust snake_case、TypeScript camelCase，在 IPC 边界用 `#[serde(rename_all = "camelCase")]` 转换。

### 4.1 写作前端模块（M4 已接入）

```text
features/writer/
├─ pages/
│  ├─ WriterDeskPage.vue
│  ├─ WriterMemosPage.vue
│  ├─ WriterSortPage.vue
│  └─ WriterPage.vue
├─ components/
│  ├─ WriterSidebar.vue
│  ├─ WriterCharacterPanel.vue
│  ├─ WriterCharacterDialog.vue
│  ├─ WriterCharacterAppearancesDialog.vue
│  ├─ WriterCharacterRelationsDialog.vue
│  ├─ WriterDeskTabs.vue
│  ├─ WriterToolbar.vue
│  ├─ WriterEditor.vue
│  ├─ WriterStatusBar.vue
│  ├─ WriterSettingsPanel.vue
│  ├─ WriterColorPicker.vue
│  ├─ WriterWorkCard.vue
│  ├─ WriterWorkDialog.vue
│  ├─ WriterWorkExportDialog.vue
│  ├─ WriterWorkGroupCard.vue
│  ├─ WriterWorkGroupDialog.vue
│  ├─ WriterWorkGroupPicker.vue
│  ├─ WriterSortCard.vue
│  ├─ SaveStatus.vue
│  └─ VersionHistoryPanel.vue
├─ composables/
│  ├─ useWriterWorkspace.ts
│  ├─ useAutoSave.ts
│  ├─ useWriterAutoSave.ts
│  ├─ useMemoAutoSave.ts
│  ├─ useWriterMemos.ts
│  ├─ useWriterCharacters.ts
│  ├─ useWriterCharacterHighlights.ts
│  ├─ useWriterTypography.ts
│  ├─ useWriterFonts.ts
│  ├─ useWriterViewSettings.ts
│  ├─ useWriterSessionStats.ts
│  └─ useWriterSidebarFolds.ts
└─ services/
   ├─ writerWorks.ts
   ├─ writerWorkGroups.ts
   ├─ writerFonts.ts
   ├─ workExport.ts
   ├─ plainText.ts
   ├─ documents.ts
   ├─ memos.ts
   ├─ memoFiles.ts
   ├─ characters.ts
   ├─ documentFolders.ts
   ├─ documentVersions.ts
   ├─ documentAssets.ts
   ├─ documentMarkdown.ts
   ├─ wordCount.ts
   └─ editor/
      ├─ editorAdapter.ts
      ├─ tiptapAdapter.ts
      ├─ markdownConversion.ts
      └─ extensions/DocumentImage.ts
```

约束：

- 页面与业务层不直接 import TipTap；只依赖 `EditorAdapter`。
- 写作页从路由读取 `workId`；文档列表、文件夹、字数统计都按作品隔离。当前在 setup 时读取一次参数，同一路由记录内直接切换作品不会重新初始化；现有 UI 只经码字台进入，深链接与前进 / 后退场景待补。
- `WriterEditor` 通过 `header` 插槽承载章节标题，正文与标题共用 `.writer-page` 版心；排版变量由页面注入，横线样式只消费语义 token。
- 图片节点只存 `attachments/` 相对路径，渲染时用 `libraryAssetUrl` 转换。
- Markdown 转换在 feature service / adapter 内完成，页面不拼 IPC。
- 所有 IPC 返回先经过 Zod 校验。

## 5. 自动保存 Composable

`useWriterAutoSave` 提供：

- `isDirty`：是否存在未保存修改。
- `isSaving`：是否正在保存。
- `lastSavedAt`：最近一次成功保存时间。
- `saveError`：最近一次保存错误。
- `conflictRevision`：乐观锁冲突时的当前 `revision`。
- `status` / `statusLabel`：保存状态与界面文案。
- `markDirty()`：标记内容有修改。
- `saveNow()`：立即保存。
- `flush()`：离开页面 / 关闭窗口 / 切换文档前强制保存；已有保存在途时等待其结束。
- `resetForDocument()`：切换文档时递增 generation，丢弃旧文档的在途结果。
- `retry()`：失败后重试。
- `markClean()`：确认当前内容已保存。
- `dispose()`：页面卸载时清理定时器。

实现规则：

- 内容变化后 1000ms 防抖；连续输入时最长 5000ms 强制保存。
- 保存队列串行执行，同一时间只允许一个请求；保存期间的新修改保持 dirty，完成后再保存。
- 失焦、切换文档、离开路由、窗口关闭前触发 flush。
- 保存失败不得清空编辑器内容；保留 dirty 状态并给出重试入口。
- 冲突时停止自动保存，提示“重新加载最新版本”或“复制本地内容为新文档”，不静默覆盖。

### 乱序保护

- 保存队列串行执行，避免并发覆盖。
- 使用 `revision` 乐观锁；每次成功保存后更新 `baseRevision`。
- 切换文档时递增 `generation`；旧文档的在途请求返回后不写入 `onSaved`、`baseRevision` 或保存状态。
- 后端拒绝旧 revision 写入；前端只接受最新一次保存结果。
- 不依赖时间戳判断顺序。

## 6. 目录约定

- `features/` 按业务模块组织前端代码。
- `components/ui/` 只放通用基础组件，不放业务逻辑。
- `services/ipc/` 统一管理 IPC 调用。
- 避免无明确职责的 `common.ts`、`helpers.ts` 或巨型 `utils` 文件。

## 7. 状态边界

- 视图状态留在组件内。
- 跨页面共享状态进 Pinia。
- 服务端数据以 store 缓存 + service 刷新，不在组件里各调各的。

## 8. 编辑器与 Markdown 前端边界

- `EditorAdapter` 是页面唯一可见的编辑器接口；`tiptapAdapter.ts` 是唯一直接依赖 TipTap 的文件。
- 工具栏只调用适配层命令，不读取 TipTap 内部状态。
- 图片上传流程：平台对话框选文件 → `documents_upload_asset` → 适配层插入图片节点（相对路径）。
- Markdown 导入：`documents_read_markdown` 取原文 → 适配层转换为 TipTap JSON → 显示损失警告 → `documents_create` 一次入库。
- Markdown 导出：适配层从当前 TipTap JSON 生成 Markdown → 显示损失 / 图片未打包警告 → `documents_export_markdown` 写出。
- 不抓取远程 Markdown 图片；本地相对图片 V1 不自动复制，需重新插入。
- 源码模式与 CodeMirror 不进 V1 首版。
