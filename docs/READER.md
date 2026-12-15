# 阅读器设计

> 状态：V1.0 基线
> 读者：前端、后端开发
> 上游：[ARCHITECTURE.md](ARCHITECTURE.md)
> 下游：[IPC_API.md](IPC_API.md)、[READER_SCOPE.md](READER_SCOPE.md)
>
> 参考项目与阅读器对照见 [REFERENCES.md](REFERENCES.md)，范围与优先级见 [READER_SCOPE.md](READER_SCOPE.md)。当前优先做阅读侧栏、选中文字浮条与标注卡片，再补 TXT / Markdown 排版和章节规则。

## 1. EPUB

- 通过 epub.js 加载 EPUB，统一封装在 `ReaderAdapter` 后面，页面与业务层不直接调用引擎 API。
- 引擎选型与回退条件见 [ADR 0006](ADR/0006-epub-engine.md)；S1-1 验证结果见 [验证记录](validation/s1-1-epub-engines/README.md)。
- 保存 CFI 或等价稳定定位信息。
- 记录章节 href、阅读进度和视图偏好。
- 处理目录、分页、字体大小、行距、主题和高亮。
- EPUB 文件可能存在异常结构，需要错误隔离和导入校验。

M2.2 已实现最小闭环：书库进入 `/read/:id`，`EpubReaderAdapter` 打开 `asset` URL，渲染正文、目录与翻页，阅读进度写入 `reading_progress` 并在再次打开时按 CFI 恢复。字号、行距、阅读配色已通过 `setReaderStyle` 注入 iframe，见第 10 节；高亮与批注见第 8 节。

## 2. PDF

- 使用 PDF.js。
- 阅读进度以页码为基础。
- 选区批注需要保存页面索引与页面坐标/文本定位信息。
- PDF 页面缩放和滚动位置应与阅读进度分开管理。
- 批注定位需要考虑页面缩放和旋转。

已落地（M2.4）：

- 导入只校验 `%PDF-` 文件头并托管原文件，标题取文件名。
- `PdfReaderAdapter` 使用 pdfjs-dist，按容器宽度缩放，canvas 渲染当前页。
- 进度定位 `{ type: 'pdf', page }`，页码百分比为 `(page - 1) / (pageCount - 1)`。
- 翻页先渲染目标页再上报位置；页脚显示可编辑页码与总页数。
- 页码输入支持 Enter / 失焦跳转，越界自动夹到 `1..pageCount`。
- 缩放以「适应宽度」为 100%，底栏提供 `−` / `+`，More 菜单提供「PDF 适应宽度」；缩放偏好持久化到 `ui.reader.preferences` 的 `pdfZoom`。
- 旋转以 90° 为步进循环，More 菜单提供「旋转 PDF 90°」；偏好持久化到 `ui.reader.preferences` 的 `pdfRotation`，渲染、文本层与高亮覆盖层共用同一 viewport。
- More 菜单「PDF 信息」展示书名、文件名、页数、文件大小与 PDF 内嵌标题、作者、主题、关键词、创建者、生成器、创建 / 修改时间；元数据缺失时显示「未提供」。
- 大纲通过 `getOutline()` 读取，解析目标页并复用阅读侧栏目录页签；无大纲时显示空状态。
- 文本层使用 PDF.js `TextLayer` 渲染，透明文字与 canvas 对齐，支持选中、复制与定位。
- `getDocument` 传入 CMap、标准字体、wasm 与 ICC 资源地址（资源由 `scripts/copy-pdfjs-assets.mjs` 在 dev / build 前复制到 `public/pdfjs/`）；缺少 CMap 时中文等 CJK PDF 只能解出零星字符、页面近似空白。
- 单页模式下自动衔接：页底继续向下滚（整页已完整显示时直接向下滚）翻到下一页，页顶继续向上滚翻到上一页；阈值 120px、停止 400ms 清零、翻页冷却 450ms，`Ctrl + 滚轮` 与阅读尺接管时不触发。阅读尺开启并已到页底 / 页顶时，按行推进也会交回真实翻页。
- PDF 选区写入 `{ type: 'pdf', page, start, length }`，高亮通过页面矩形覆盖层绘制，不修改文本层 DOM。
- 从阅读器直接切换到另一本书时会重新打开文档并清理上本文状态。

验证记录见 [PDF 页码、缩放与大纲验证](validation/reader-pdf/README.md) 和 [PDF 文本层与选区验证](validation/reader-pdf-text/README.md)。

## 3. TXT / Markdown 与 Word 导入

- 支持基础文本读取。
- 大文件避免一次性执行昂贵的全文渲染。
- 对编码进行检测或提供编码错误提示。

已落地（M2.3）：

- 导入时统一转换为 UTF-8；支持 UTF-8 / BOM / UTF-16 / GB18030 回退。
- TXT 按 `第N章` / `Chapter N` 与用户章节规则切分章节；Markdown 按标题层级切分，阅读器只渲染当前章节，避免 6 MB 级文本一次性进入 DOM。
- 进度保存为 `{ type: 'text', chapter, offset }`，`offset` 是当前章节内的滚动位置。
- Markdown 渲染为阅读面（2026-12-15）：
  - 支持一至六级标题、粗体 / 斜体 / 删除线、行内代码、围栏代码块、有序 / 无序 / 嵌套 / 任务列表、GFM 表格、引用、分割线、链接与转义字符；图片只显示「图片：alt」占位，不加载外部资源。
  - 分章按标题层级自适应：取出现次数 ≥ 2 的最浅层级作为章节层级；文档开头单独的一级标题视为书名；首个章节标题之前的内容保留为「前言」。
  - 解析器输出带原文字符偏移的可见片段，选区、高亮、摘录与搜索仍按原文字符偏移存储，不受 `**`、`` ` ``、表格管道符等标记影响。
  - 代码块支持横向滚动；Markdown 正文不使用首行缩进，章节规则面板只对 TXT 生效。
  - 表格使用固定布局并按阅读宽度等分列宽，单元格允许在长路径、URL 等无空格文本处断行，不会撑出阅读区。
  - 解析在 `features/reader/services/markdownReader.ts`，偏移切分在 `markdownSegments.ts`，渲染组件为 `ReaderMarkdownBody.vue` / `ReaderMarkdownInline.vue`。

Word（`.docx`）导入（M2.4）：

- 复用写作侧的 OOXML 解析器（`infrastructure/parsers/docx/`），只读取正文、编号、关系与核心属性，不执行宏或外部关系。
- 章节正文经 `docx::render` 映射为导出中间模型，再由现有 EPUB 导出器生成 EPUB，托管为 `books/<bookId>/<原名>.epub`；`books.source_format` 记为 `docx`，`book_files.file_format` 记为 `epub`。
- 阅读、标注、高亮、目录、进度与搜索全部复用第 1 节的 EPUB 链路；`book_chapters` 同时写入章节标题，供详情页与统计使用。
- 保留标题层级、加粗 / 斜体 / 删除线、链接、列表、表格与图片；字体、字号、颜色、对齐、分页、页眉页脚、批注、公式、脚注不保留。
- 书库导入使用专用的阅读样式（标题 1.5em、段落 0.25em 间距），与写作区导出 EPUB 的样式分开，不改动写作区观感。
- 表格保留为 `<table>`，不再拍平；单页翻页与单章滚动下不会出现表格被推到另一列。
- 章节标题来自 Word 标题样式；生成 EPUB 时使用同一套章节切片，与写作区导入的分章结果一致。
- 旧版二进制 `.doc` 不支持，需另存为 `.docx`。

## 4. 阅读定位抽象

不同格式使用不同定位结构，通过统一 `ReaderLocator` 类型封装：

- EPUB：CFI、章节 href。
- PDF：页码、坐标、选区文本。
- TXT/Markdown：字符偏移或段落锚点。

不要把 EPUB CFI、PDF 页码和文本偏移压缩为一个含义不清的 `position` 数值。

```ts
export type ReaderLocator =
  | { type: 'epub'; cfi: string; href?: string }
  | { type: 'pdf'; page: number; x?: number; y?: number }
  | { type: 'text'; chapter: number; offset: number }
```

## 5. 资源加载与 Tauri 安全

EPUB 与 PDF 的资源和文件访问必须经 Tauri 安全机制：

- 使用自定义 `asset` 协议读取托管文件，处理器限定在资料库 `library/`。
- 协议 scope 限定在资料库目录，前端只拿到相对路径拼出的 URL。
- 不开放任意本地文件访问，不向前端暴露绝对路径。
- 支持 `Range`，供 PDF.js 分块读取；EPUB 子资源（图片 / CSS / 字体）走同一协议。

> 方案见 [ADR 0007](ADR/0007-asset-protocol.md)，真实窗口验证见 [S1-3 记录](validation/s1-3-asset-protocol/README.md)。当协议不可用时，引擎仍可用 `ArrayBuffer` / `File` 打开作为兜底（S1-1 已验证）。

## 6. 阅读进度

- 进度按书籍唯一存储（`reading_progress.book_id` 唯一）。
- `locator_json` 保存格式相关定位。
- `progress_percent` 用于列表展示。
- 定时或翻页后 debounce 保存，避免频繁写库。

已落地：

- `ReaderService` 校验书籍存在、`locator_json` 为合法 JSON 且不超过 8 KB，百分比裁剪到 0–1。
- `ReadingProgressRepository` 使用 `ON CONFLICT(book_id)` upsert，重复保存只有一行。
- 前端 `EpubReaderAdapter` 在 `relocated` 后 800 ms 防抖保存，离开阅读页时补一次最终保存。
- epub.js `locations` 生成完成前不上报位置，避免把已有进度覆盖成 0%；完成后按 CFI 换算全书百分比。
- 恢复时用保存的 CFI 调用 `rendition.display(cfi)`；定位失效则从当前页继续。

### 6.1 书签与最近阅读（M2.5）

- 书签保存在 `bookmarks`，使用与阅读进度相同的 `locator_json`；按创建时间倒序，软删除。
- 标签按模式生成：EPUB 用目录标题，PDF 用「第 X / Y 页」，文本用章节标题。
- 阅读页「书签」面板支持添加当前位置、跳转与删除；与目录面板互斥。
- 最近阅读从 `reading_progress.last_read_at` 与 `books` 联查，只返回未删除书籍，按最后阅读时间倒序。
- 书库页展示最近 5 本及百分比。

## 7. 已落地文件（M2.2）

| 位置                                                                                | 内容                                                                |
| ----------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `src/features/reader/services/readerTypes.ts`                                       | `ReaderAdapter`、`ReaderLocator`、`ReaderLocation`、`ReaderTocItem` |
| `src/features/reader/services/readerAdapter.ts`                                     | `EpubReaderAdapter`：epub.js 唯一接入点                             |
| `src/features/reader/services/readerUtils.ts`                                       | 目录扁平化、百分比裁剪、location 映射                               |
| `src/features/reader/services/readingProgress.ts`                                   | 进度 IPC 封装                                                       |
| `src/features/reader/pages/ReaderPage.vue`                                          | 阅读页、目录面板、翻页、进度显示                                    |
| `src-tauri/src/application/reader.rs`                                               | `ReaderService`                                                     |
| `src-tauri/src/infrastructure/database/repositories/reading_progress_repository.rs` | 进度 upsert / 查询                                                  |

## 8. 高亮与批注

- 高亮保存 `locator_json` 与 `selected_text`。
- 批注关联 `highlight_id`。
- 定位失败时降级到「章节 + 选中文本」匹配。
- 缩放、旋转变化不得破坏既有定位。

已落地（M3.1，仅 EPUB）：

- 高亮用 epub.js `selected` 事件取得 CFI range 与选中文本。
- 颜色白名单 `yellow` / `green` / `blue` / `pink`，以 SVG `fill` 渲染。
- 高亮与批注都软删除；删除高亮时在同一事务内软删除其批注。
- 阅读页「高亮」面板支持定位、改色、写批注、删除。
- PDF 文本层与 TXT 字符偏移定位尚未接入高亮。

## 9. 性能

- 大文件解析放后台任务。
- 避免在 Vue 响应式系统中长期保存超大 PDF 页面对象或完整 EPUB 资源树。
- 缩略图与缓存异步生成。

## 10. 阅读设置与阅读配色

已落地（P1）：

- 阅读页右上角 `Aa` 面板提供字号、行距、页宽、段间距、字体、对齐、外观分类与独立时的阅读配色；面板按「排版 / 字体 / 阅读 / 配色 / 背景」分页，页签使用线性图标，滑杆、开关与分段选项共用统一的小控件样式。
- 字号 14–30 px，行距 1.4–2.2，页宽 520–920 px，段间距 0–1.6 em；越界值在写入前收敛。
- 排版补充：首行缩进 0–4 字（默认 2 字）、词间距 0–8 px、上下边距 0–160 px。首行缩进只作用于正文段落、引用与描述列表；上下边距在顶栏、底栏与正文之间增加留白。
- 选区工具栏可自定义：复制、搜索、引用、高亮、摘录、批注、笔记、上色可分别显示或隐藏；隐藏项不渲染，分隔线按可见分组出现。
- 阅读行为开关：隐藏滚动条、自动隐藏光标（静止 1.5 秒后隐藏）、反转鼠标滚轮、滚动到章末续章、复制时附带引用来源。自动隐藏光标通过根节点 `cursor-none` 与 EPUB iframe 的 `setCursorHidden` 同步。
- 阅读流：EPUB 支持翻页 / 滚动阅读。翻页可切换单页 / 双页，双页在窗口宽度不足时自动退回单页；滚动阅读使用 epub.js `continuous` 跨章连续滚动，到章首继续向上时加载上一章。
- 滚动到章末续章：TXT / Markdown 在章末继续向下滚动时自动进入下一章，可在阅读行为中关闭。
- 字体只使用系统字体：系统黑体、宋体、等宽，不打包商业字体；字重支持 400 / 500 / 600。
- 「覆盖书籍字体」默认开启；关闭后 EPUB 保留出版方字体，TXT / Markdown 仍使用所选字体。
- 阅读配色为项目原创：宣纸、青禾、墨色、雪白；每套有亮色与暗色两侧。
- 外观分类：阅读设置「配色」页只有一个二选一大类，统管主题色、浮层、侧边栏与背景图四项。**跟随设置 · 外观** 是纯镜像：四项完全取应用外观（主题、皮肤、背景浓度与自定义图片），本页不注入任何颜色，正文与浮层都继承应用 token，跟随模式下不提供逐项覆盖。**独立** 则四项都归阅读页自己，需要再选浅色 / 深色，完全不受应用浅深色与背景影响；此时可逐项自定义颜色与透明度。想自定义就切到独立，跟随与独立不混用。
- 独立配色下：可选阅读配色；自定义背景色（不透明度 5%–100%，正文、强调色、边框、选区色按合成后的背景自动推导，正文对比度 ≥ 4.5、强调色 ≥ 3）；自定义正文色（次要文字、标题与边框按它推导）；浮层与侧边栏各有颜色选择器（留空表示从本页配色派生）和独立的不透明度（0%–100%，默认 100%，0% 等于无颜色）。选择任一预设配色会清掉自定义背景与正文色。
- 阅读器背景图：独立大类下使用，全局默认 + 按书覆盖；亮色 / 暗色各一张图，各自独立的透明度、铺满 / 完整 / 平铺与模糊。图片复制到 `library/backgrounds/`；本书无覆盖时跟随全局，可一键恢复跟随。EPUB iframe 背景设为透明，正文显示在图片上层。删除书籍时同步清理该书的背景设置与图片。
- 跟随外观的背景：直接用设置 · 外观的背景图（自定义图片或预设皮肤），铺在正文下面并叠加纸色遮罩；遮罩强度与 `--appearance-scrim`（背景浓度）同源，由设置页「背景浓度」直接决定，不再另设下限。切到独立后不再受应用背景图影响。
- 浮层与侧边栏：顶栏、底栏、目录侧栏、阅读设置面板、搜索面板、更多菜单、选区浮条、段落浮条与自动滚动浮条都带 `chrome-scope` 类，把 `--ripple-canvas` / `--ripple-surface` / `--ripple-muted` / `--ripple-text` / `--ripple-border` / `--ripple-accent` / `--ripple-sidebar` 重映射到 `--ripple-chrome*`。跟随外观时不注入浮层 token，直接继承应用外观；独立时由 `chromePaletteVars()` 从本页配色与 `chromeColor` / `sidebarColor` / `chromeOpacity` / `sidebarOpacity` 生成。浮层不透明度与侧边栏不透明度分开，0% 时只剩文字与边框；模态对话框、全屏快读与加载遮罩不接 `chrome-scope`，保持不透明表面。
- 阅读页根节点带 `data-reader-theme`（跟随外观时取应用当前浅 / 深侧，独立时由 `appearanceSide` 决定），`tokens.css` 用同一批变量在这一层重放语义 token、术语色、书册材质、阴影与 `color-scheme`。独立时再由 `readerPaletteCssVars()` 局部覆盖阅读配色与 `chromePaletteVars()` 派生的浮层值；跟随时不注入任何 token，只保留正文底色。内容上色的术语色也从该根节点读取，避免跟全局主题混搭。
- EPUB：`EpubReaderAdapter.setReaderStyle()` 通过 epub.js `themes.registerCss()` + `select()` / `update()` 注入 iframe，并在新 section 渲染时重新应用。
- TXT / Markdown：同一套字号、行距、页宽、对齐、段间距作用在正文；章节按空行拆段。
- PDF：外围背景跟随阅读配色，页面 canvas 默认保持白底，不强制反色。
- 高亮色从当前阅读配色的 `highlight` 集合取色；切换配色后重新渲染已有高亮。
- 阅读页底部状态栏显示当前章节 / 页码、字数（文本）、百分比、格式。
- 顶栏与底栏是覆盖在正文上的浮层；`chromePinned` 控制固定显示或自动隐藏。取消固定后移入窗口顶部/底部边缘即唤出，不再在正文顶部常驻「工具栏」按钮。
- 主窗口书名显示在自绘窗口标题栏中央，与写作页作品名共用同一位置，阅读器顶栏不再重复；独立阅读窗、伴读窗与浏览器调试模式仍在阅读器顶栏显示书名。
- 全屏通过 Tauri `setFullscreen` / `isFullscreen`，需要 `core:window:allow-set-fullscreen` 与 `core:window:allow-is-fullscreen`；离开阅读页时退出全屏。
- 偏好保存在 SQLite `app_settings` 的 `ui.reader.preferences`；不再兼容旧字段，缺失或非法值按默认值规范化。

相关文件：

| 位置                                                     | 内容                               |
| -------------------------------------------------------- | ---------------------------------- |
| `src/theme/readerPalettes.ts`                            | 阅读配色预设与语义 token 映射      |
| `src/theme/colorMath.ts`                                 | 颜色解析、混色与对比度推导         |
| `src/features/reader/services/readerPreferences.ts`      | 偏好默认值、校验、持久化           |
| `src/features/reader/services/selectionToolbar.ts`       | 选区工具栏动作清单与归一化         |
| `src/features/reader/services/readerStyles.ts`           | EPUB 样式生成、字体栈              |
| `src/features/reader/components/ReaderSettingsPanel.vue` | `Aa` 阅读设置面板与图标分页        |
| `src/features/reader/components/ReaderSettingsSection.vue` | 阅读设置分组卡片               |
| `src/features/reader/components/ReaderSettingRange.vue` | 阅读设置统一滑杆                   |
| `src/features/reader/components/ReaderSettingSwitch.vue` | 阅读设置统一开关                 |
| `src/features/reader/components/ReaderBackgroundPanel.vue` | 阅读器背景图设置          |
| `src/features/reader/services/readerBackground.ts`       | 背景图 IPC 与共享状态               |
| `src/features/reader/services/readerAdapter.ts`          | iframe 主题注入                    |
| `src/features/reader/pages/ReaderPage.vue`               | 阅读页状态、TXT 排版、状态栏、全屏 |

验证记录见 [P1 阅读设置验证](validation/reader-p1/README.md)。

## 11. 阅读侧栏与选区浮条

已落地（P1 第一版）：

- 目录 / 书签 / 标注 / 摘录收进统一侧栏，替换原来的三个互斥浮层。
- 侧栏宽 320px，浮在正文上；页签单行横向滚动并显示数量，底部显示当前页签总数 / 筛出数 / 已显示数。
- 目录：当前章节高亮、自动居中、定位当前章节。
- 书签：添加当前位置、跳转、删除。
- 标注：按章节分组，列表展示颜色与三行摘要，详情态展示全文、批注；支持改色、编辑批注、删除。
- 摘录：列表展示来源章节 / 页码与三行摘要，详情态展示全文、备注、标签；支持编辑备注、删除、返回原文。
- 笔记：列表展示引用原文与三行摘要，详情态展示全文；支持编辑、删除、返回原文。
- EPUB 选中文字后出现浮条：复制、搜索、引用、四色、高亮、摘录、批注、笔记、上色、取消。
- 浮条贴着选区，空间不足自动向下；顶部留 44px 安全区，避免遮挡阅读器顶栏。
- 颜色先选择，再点高亮或批注，避免误触即写库。
- 新建高亮会把当前章节 href 写入 locator，便于侧栏按章节分组。
- 选区矩形由 `EpubReaderAdapter` 计算并转换为视口坐标。
- TXT / Markdown 选中文字后出现同一浮条：复制、搜索、引用、四色、高亮、摘录、批注、笔记、上色、取消。
- TXT / Markdown 高亮按字符偏移渲染，刷新后仍能恢复；侧栏点击标注会滚动到对应段落。
- PDF 选中文字后出现同一浮条：复制、搜索、引用、四色、高亮、摘录、批注、笔记、上色、取消。
- PDF 高亮按页内字符偏移绘制矩形覆盖层，刷新与缩放后重新计算。
- 「搜索」把选中文字填入当前书搜索；「引用」复制「原文 + 书名 + 章节 / 页码」。

### 11.0 长内容与大量条目

摘录正文上限 20,000 字、备注 4,000 字、笔记正文 100,000 字，因此侧栏不能按「全文卡片」建模：

- **列表卡片近似等高**：正文统一 `line-clamp-3` + `min-h-[72px]`，引用原文 `line-clamp-2` + `min-h-[40px]`，操作行固定；备注、标签、批注不在列表展示，移到详情态。唯一例外是用户主动触发的行内编辑框。
- **点击式详情态**：点「全文」在侧栏内切到单条全文视图（返回列表、来源、字数、不限行全文、备注 / 标签 / 批注、编辑、返回原文、删除），不新增浮层、不覆盖正文、键盘可达。详情数据每次从当前列表派生，不持有过期快照；切换页签自动关闭。
- **不做 hover 预览浮层**：鼠标移到浮层即触发 `mouseleave`，要能编辑就必须让浮层常驻，与「移开自动消失」冲突；且 fixed 浮层会盖住正文、键盘 / 触屏不可达、每个可见项都要绑事件，违反「动效只用于解释状态」。三行摘要已承担「看一眼」的职能。
- **分批渲染**：标注 / 摘录 / 笔记复用 `useScrollBatch`，首屏 30 条 + 哨兵自动追加 + 显式「继续显示」；行加 `[content-visibility:auto]` 与 `[contain-intrinsic-size:auto_134px / 160px / 124px]`，DOM 数量恒定、屏外行不参与布局。
- **页内筛选**：三个长内容页签各有一个「筛选当前页签」输入框，按正文 / 引用 / 备注 / 章节名过滤，筛选先于分批执行；无匹配时给独立空状态。切页签清空筛选词。

当前边界：

- 侧栏尚未支持固定、拖动宽度、导出和批量操作；筛选只覆盖当前页签，不是书库全局搜索。
- 扫描版 PDF 没有文本层，暂时无法选中文字。
- 摘录暂不支持标签、引用关系和全局搜索。

相关文件：

| 位置                                                        | 内容                          |
| ----------------------------------------------------------- | ----------------------------- |
| `src/features/reader/components/ReaderSidebar.vue`          | 目录 / 书签 / 标注 / 摘录侧栏 |
| `src/features/reader/components/ReaderSelectionToolbar.vue` | 选区浮条                      |
| `src/features/reader/components/readerSidebarTypes.ts`      | 侧栏页签与摘录条目类型        |
| `src/features/reader/services/readerAdapter.ts`             | 选区矩形与 iframe 坐标换算    |
| `src/features/reader/pages/ReaderPage.vue`                  | 侧栏状态、标注分组、选区动作  |

验证记录见 [阅读侧栏与选区浮条验证](validation/reader-sidebar/README.md)。

### 11.1 TXT / Markdown 选区与高亮

- 分段时保留原文偏移，`TextParagraphRange` 记录 `start` / `end`。
- 选中文字时把 DOM Range 换算为字符偏移，写入 `{ type: 'text', chapter, offset, length }`。
- 高亮渲染按偏移切分段落，只在命中区间套背景色，不改变原文。
- 滚动正文或切换章节会取消选区浮条，避免浮条留在错误位置。
- 点击侧栏标注时先切到对应章节，再滚动到包含该偏移的段落。
- 选区浮条与 EPUB 共用 `ReaderSelectionToolbar.vue`。

当前限制：

- 偏移基于浏览器文本节点长度，遇到非常规编辑字符时可能与 SQLite 侧统计略有差异。
- PDF 字符偏移仍未接入。

验证记录见 [TXT / Markdown 选区与高亮验证](validation/reader-text-selection/README.md)。

### 11.2 PDF 文本层、选区与高亮

- 每页在 canvas 之上叠加 PDF.js `TextLayer`，文字透明但与页面文字对齐。
- `--total-scale-factor` 跟随缩放比例，文本层宽度与页面 shell 一致。
- 选中文字时用 `textOffsetAtPoint` 把 Range 边界换算成页内字符偏移。
- locator 扩展为 `{ type: 'pdf', page, start, length }`；旧版仅页码的 locator 仍可读取。
- 高亮不包裹文本节点，而是用 `Range` 计算矩形，在 canvas 与文本层之间绘制覆盖层。
- 点击侧栏 PDF 标注时跳到对应页，并滚动到标注所在位置。
- 扫描版 PDF 没有文本层时保持 canvas 阅读，不报错。

相关文件：

| 位置                                        | 内容                        |
| ------------------------------------------- | --------------------------- |
| `src/features/reader/services/pdfText.ts`   | 文本偏移、Range 映射与计数  |
| `src/features/reader/services/pdfReader.ts` | 文本层、覆盖层、旋转与元数据 |
| `src/features/reader/pages/ReaderPage.vue`  | PDF 选区捕获与标注状态      |
| `src/features/reader/components/ReaderPdfInfoPanel.vue` | PDF 信息面板    |
| `src/styles/main.css`                       | `.textLayer` 与高亮覆盖样式 |

验证记录见 [PDF 文本层与选区验证](validation/reader-pdf-text/README.md) 和 [PDF 旋转与元数据验证](validation/reader-pdf-info/README.md)。

## 12. TXT / Markdown 排版与章节规则

已落地（P2 第一版）：

- 阅读设置新增字间距、左右边距、中文换行优化、粘性章节标题。
- 字间距、左右边距同时作用于 EPUB iframe 与 TXT / Markdown 正文。
- TXT / Markdown 的章节标题改为独立标题栏，正文滚动时标题常驻，避免浮层遮挡第一行。
- Markdown 按一、二级标题层级分章，章节规则面板只对 TXT 生效；前言与书名规则见第 3 节。
- 新增章节规则：
  - 内置中文章节、序章/番外、Chapter N、数字序号；
  - 自定义正则、启用/停用、上移/下移、示例预览、恢复默认；
  - 保存后按新规则重新分章，滚动回章节顶部。
- 底部状态栏增加文件大小；TXT / Markdown 显示 `UTF-8`。
- 章节规则保存在 SQLite `app_settings` 的 `ui.reader.chapterRules`；旧 `localStorage` 的 `ripple.reader.chapterRules` 在启动时一次性迁移。

当前边界：

- 章节规则暂支持上移/下移，不支持拖动排序。
- 规则直接使用捕获组作为标题；需要保留 “Chapter One” 时使用 `^(Chapter\\s+.+)$`。

相关文件：

| 位置                                                         | 内容                                   |
| ------------------------------------------------------------ | -------------------------------------- |
| `src/features/reader/services/chapterRules.ts`               | 规则类型、默认规则、匹配、预览、持久化、Markdown 分章 |
| `src/features/reader/services/markdownReader.ts`             | Markdown 块与行内解析、原文偏移        |
| `src/features/reader/services/markdownSegments.ts`           | 高亮 / 搜索片段切分                    |
| `src/features/reader/services/textReader.ts`                 | 通用章节拆分 `splitTextChaptersBy`     |
| `src/features/reader/components/ReaderChapterRulesPanel.vue` | 章节规则编辑面板                       |
| `src/features/reader/components/ReaderSettingsPanel.vue`     | 字间距、左右边距、换行、章节规则入口   |
| `src/features/reader/services/readerStyles.ts`               | EPUB 字间距、边距、换行注入            |

验证记录见 [TXT / Markdown 排版与章节规则验证](validation/reader-p2/README.md)。

### 12.1 阅读器命令层

- 快捷键统一注册在 `readerCommands.ts`，不在页面里散写 `keydown`。
- 当前默认绑定：
  - `→` / `PageDown`：下一页
  - `←` / `PageUp`：上一页
  - `Mod+B`：侧栏
  - `Mod+,`：阅读设置
  - `F11`：全屏
  - `Esc`：关闭浮层
- `Mod` 在 Windows 显示为 `Ctrl`，macOS 显示为 `⌘`。
- 输入框、textarea、select、contenteditable 内不触发阅读命令；`Esc` 例外。
- EPUB iframe 的 `keydown` 转发到主窗口，阅读 EPUB 时同一套命令仍然生效。
- `ReaderMoreMenu` 读取同一份命令，但只投影没有常驻入口的阅读工具与窗口操作，按「阅读 / 工具 / 窗口」分组并显示快捷键、当前状态和禁用条件。
- 侧栏、阅读设置、搜索、阅读尺、章节规则、PDF 加减缩放与固定工具栏只保留顶栏 / 底栏 / 阅读设置面板入口，不再重复出现在「更多」；伴读窗因顶栏精简，额外显示「浏览」分组（侧栏、搜索）。
- 快捷键自定义、冲突检测和速查表后置。

验证记录见 [命令层验证](validation/reader-commands/README.md)。

## 13. 阅读器内搜索

当前范围是**搜索当前这本书**，不是书库全局搜索。书库级 FTS 与笔记搜索留到 M5；摘录关键词过滤已接入知微。

入口：

- 顶栏「搜索」
- `Ctrl/Cmd+F`
- More 菜单「搜索本书」

行为：

- 输入后 250ms 防抖；少于 2 个字符不搜索。
- 最多返回 200 条，避免大书一次性生成过多 DOM。
- `Enter` 下一个，`Shift+Enter` 上一个；`Esc` 关闭并清除临时高亮。
- 结果按章节或页码显示标签与上下文摘要，点击直接跳转。

格式差异：

| 格式         | 检索来源                 | 跳转与高亮                                   |
| ------------ | ------------------------ | -------------------------------------------- |
| TXT/Markdown | 章节原文逐章查找         | 写入章节内字符偏移，正文临时标记并滚动       |
| PDF          | 每页文本层内容，按页缓存 | `{ page, start, length }` + 页面搜索框覆盖层 |
| EPUB         | spine 内各章节文本节点   | 每个命中生成 CFI，用 SVG 标注并显示          |

边界：

- 阅读器内搜索只覆盖当前书正文；书库标题、作者、笔记与摘录不在此处参与。
- 不支持正则、全词匹配和结果分页。
- EPUB 首次搜索需要加载各章节，长篇 EPUB 会有等待。
- 扫描版 PDF 没有文本层，无法搜索。
- 切换书籍或关闭搜索会清理临时高亮，不写入数据库。

相关文件：

| 位置                                                   | 内容                         |
| ------------------------------------------------------ | ---------------------------- |
| `src/features/reader/components/ReaderSearchPanel.vue` | 搜索面板与结果列表           |
| `src/features/reader/services/textSearch.ts`           | 文本匹配与摘要生成           |
| `src/features/reader/services/pdfReader.ts`            | PDF 逐页文本检索与搜索覆盖层 |
| `src/features/reader/services/readerAdapter.ts`        | EPUB 章节搜索与 CFI 标注     |
| `src/features/reader/pages/ReaderPage.vue`             | 搜索状态、跳转与面板集成     |

验证记录见 [阅读器内搜索验证](validation/reader-search/README.md)。

## 14. 阅读尺

阅读尺用“聚焦带 + 淡化其余区域”减少串行。默认关闭，按需开启。

- 开启入口：
  - More 菜单「开启阅读尺 / 关闭阅读尺」
  - 阅读设置「阅读尺」开关
- 开启后聚焦带固定在阅读区域中央，不再跟随鼠标移动，也不拦截正文点击与文本选择。
- 聚焦带高度 = 字号 × 行高 × 聚焦行数；调整字号、行高或聚焦行数后自动重新夹紧到可视区域。
- 滚轮按内容行推进：
  - 每累计 `120px` 滚动量移动 1 行，正文平滑滚动，聚焦带保持在中央。
  - 触控板小位移会累计；大位移按整行步进。
  - 反向滚轮设置同样生效。
  - TXT 到章末 / 章首继续滚动会累计并切换上一章 / 下一章（受「自动下一章」控制）。
- 方向键与 `PageUp` / `PageDown` 在阅读尺开启时按聚焦行数步进，不再翻整页。
- 各格式：
  - TXT / Markdown 由正文滚动容器的 `wheel` 处理。
  - EPUB 滚动流在 iframe 内拦截 `wheel` 并驱动 section 滚动；分页流不接管滚轮。
  - PDF 使用相同的整行步进，但行高按阅读字号近似。
- 淡化方式：
  - TXT / Markdown：对正文容器应用文本遮罩，背景与背景图保持不变。
  - 聚焦行会吸附到中心附近的真实文本行盒，避免遮罩切在半行上。
  - 滚动停止后自动把最近行盒吸附到聚焦带中心：滚轮、方向键、PageUp/PageDown 和拖动滚动条都会生效。
  - 带外文字按「非聚焦行透明度」淡化，默认 `20%`。
  - EPUB / PDF 仍使用画布色遮罩，背景图会一并压暗。
- 可选项：
  - 淡化章节标题：关闭后粘性章节标题保持不透明。
  - 切换过渡：控制章节标题与画布遮罩的 180ms 过渡；文本遮罩即时切换。
- 切换章节时聚焦带重新居中；切换书籍时复位。
- 状态保存到 `ui.reader.preferences`：
  - `readingRuler`
  - `rulerFocusLines`（1–10）
  - `rulerDimOpacity`（0–1）
  - `rulerDimStickyTitle`
  - `rulerTransitionEnabled`
- 只使用语义 token（`canvas`、`line`），不写死颜色；EPUB iframe 上方直接叠加聚焦带，不需要坐标转发。

边界：

- 只能横向聚焦，不做竖向阅读尺或聚光灯模式。
- 不记忆每本书的开关状态，使用全局偏好。
- 聚焦带位置固定居中，不支持点击或拖动到任意行。
- 滚轮按固定行高步进，段落间距较大时可能跳过或重复一小段；遮罩会吸附到中心附近的真实行盒。
- TXT 的文本遮罩只淡化文字，不影响背景；EPUB / PDF 的画布遮罩会同时压暗背景图。
- TXT 遮罩依赖 `mask-image`，WebView2 支持；极旧浏览器不支持时退回仅隐藏边框。

相关文件：

| 位置                                                     | 内容                                      |
| -------------------------------------------------------- | ----------------------------------------- |
| `src/features/reader/pages/ReaderPage.vue`               | 聚焦带位置、遮罩、滚轮整行步进与跨章累计  |
| `src/features/reader/components/ReaderSettingsPanel.vue` | 阅读尺开关、聚焦行数、淡化程度            |
| `src/features/reader/services/readerPreferences.ts`      | 阅读尺偏好字段、范围与持久化              |
| `src/features/reader/services/readerAdapter.ts`          | EPUB iframe 滚轮拦截                     |

验证记录见 [阅读尺验证](validation/reader-ruler/README.md)。

## 15. 摘录、笔记与知微

摘录把选中文字从“临时操作”变成可回溯的内容资产；笔记把阅读时的想法沉淀为可检索的独立内容。

### 15.1 数据

使用现有 `excerpts`、`notes`、`tags`、`entity_tags` 表，不新增 migration：

- `book_id` 关联书籍；
- `source_locator_json` 保存 EPUB / TXT / PDF 定位；
- `content` 保存原文；
- `note` 保存可选备注；
- 标签通过 `entity_tags` 关联摘录或笔记，`entity_type` 分别为 `'excerpt'` 与 `'note'`；
- 笔记引用摘录通过 `citations` 记录，`source_type = 'note'`、`target_type = 'excerpt'`；引用随笔记保存整体替换，删除笔记或摘录时清理；
- 笔记正文以 Markdown 文本写入 `content_text`，`content_json` 保存 `{ type: 'markdown', text }`，为后续富文本保留结构；
- 软删除使用 `deleted_at`。

IPC：

- `excerpts_list`：按书、标签、关键词或全部最近摘录；
- `excerpts_create`；
- `excerpts_update_note`；
- `excerpts_set_tags`；
- `excerpts_delete`；
- `notes_list` / `notes_create` / `notes_update` / `notes_delete`；
- `tags_list`：按 `entityType` 返回标签与使用数，默认 `excerpt`。

限制：摘录内容 ≤ 20,000 字，备注 ≤ 4,000 字，locator ≤ 8 KB 且必须是合法 JSON；笔记标题 ≤ 200 字，正文 ≤ 100,000 字；每条摘录或笔记最多 8 个标签，每个标签最长 24 字；单篇笔记最多引用 50 条摘录。

### 15.2 阅读器

- 选区浮条增加「摘录」。
- 摘录后自动打开侧栏「摘录」页签，并进入备注编辑。
- 侧栏显示来源章节 / 页码、摘录正文、备注与标签。
- 标签在阅读侧栏只读，编辑入口在知微。
- 点击摘录回到原文位置，并打开备注编辑。
- 删除为软删除。

### 15.3 知微

- `/zhiwei` 页面提供「摘录 / 笔记」两个页签，不占一级导航；页签状态写入 `?tab=notes`。
- 页面入口：
  - 左侧栏底部「知微 · 精读与笔记」
  - 阅读侧栏「查看全部摘录」
- 摘录页签：
  - 每条显示书名、格式、时间、正文、备注与标签。
  - 支持按书名、标签筛选，支持正文 / 备注关键词搜索。
  - 标签支持添加、移除，并显示每个标签的摘录数量。
  - 支持多选、全选、批量加标签与批量删除，一次最多 200 条。
  - 支持按当前筛选结果导出 Markdown 或 JSON，最多 5,000 条；导出路径由保存对话框选择。
  - 被笔记引用时显示「被引用于」笔记标题，点击跳到笔记页签并按标题搜索。
  - 「回到原文」通过 `?locator=...` 返回阅读器并定位，不覆盖原有阅读进度逻辑。
- 笔记页签：
  - 新建、编辑、删除笔记；编辑器支持标题、Markdown 正文与逗号分隔标签。
  - 编辑器可搜索并勾选要引用的摘录，单篇最多 50 条；保存时整体替换引用。
  - 列表显示标题、正文预览、标签、引用摘录与更新时间。
  - 每条引用显示来源书名、格式与摘录预览，可「回到原文」。
  - 支持按标签筛选与标题 / 正文关键词搜索。
  - `Ctrl/Cmd + Enter` 保存，`Esc` 取消。
- 两个页签都提供筛选空状态与「清除筛选」。

### 15.4 笔记边界

- 笔记当前是 Markdown 文本编辑器，不是 M4 的富文本写作系统。
- 引用关系当前只支持「笔记 → 摘录」，暂不支持文档、摘录与笔记之间的多类型引用。
- 暂不支持笔记导出、版本历史与批量操作。
- 笔记排序为更新时间倒序，不做手动排序和置顶。
- 知微每个页签最多展示 200 条。
- 标签只有名称，不提供颜色、重命名和标签管理页。
- 摘录的备注编辑入口仍在阅读侧栏，知微只读展示；独立笔记在知微编辑。
- 摘录批量操作一次最多 200 条；导出为当前筛选快照，最多 5,000 条。
- 书籍被删除后，摘录仍保留但无法跳转；笔记不依赖书籍，可继续使用。

相关文件：

| 位置                                                                    | 内容                   |
| ----------------------------------------------------------------------- | ---------------------- |
| `src-tauri/src/domain/excerpt.rs`                                       | 摘录领域类型           |
| `src-tauri/src/domain/note.rs`                                          | 笔记领域类型           |
| `src-tauri/src/domain/citation.rs`                                      | 引用领域类型           |
| `src-tauri/src/domain/tag.rs`                                           | 标签领域类型           |
| `src-tauri/src/application/excerpts.rs`                                 | 摘录业务校验与编排     |
| `src-tauri/src/application/notes.rs`                                    | 笔记业务校验与编排     |
| `src-tauri/src/application/tags.rs`                                     | 标签查询与名称规范化   |
| `src-tauri/src/commands/excerpts.rs`                                    | 摘录 IPC 命令          |
| `src-tauri/src/commands/notes.rs`                                       | 笔记 IPC 命令          |
| `src-tauri/src/commands/tags.rs`                                        | 标签 IPC 命令          |
| `src-tauri/src/infrastructure/database/repositories/tag_repository.rs`  | 标签关联、计数与清理   |
| `src-tauri/src/infrastructure/database/repositories/citation_repository.rs` | 笔记与摘录引用关系 |
| `src-tauri/src/infrastructure/database/repositories/note_repository.rs` | 笔记持久化             |
| `src/features/reader/services/excerpts.ts`                              | 前端摘录 service       |
| `src/features/zhiwei/services/notes.ts`                                 | 前端笔记 service       |
| `src/features/zhiwei/services/tags.ts`                                  | 前端标签 service       |
| `src/features/zhiwei/pages/ZhiweiPage.vue`                              | 知微页签外壳           |
| `src/features/zhiwei/components/ExcerptsPanel.vue`                      | 摘录页签与筛选         |
| `src/features/zhiwei/components/NotesPanel.vue`                         | 笔记页签与编辑器       |
| `src/features/reader/components/ReaderSidebar.vue`                      | 侧栏摘录页签与备注编辑 |

验证记录见 [摘录与知微验证](validation/reader-excerpts/README.md)、[摘录标签与筛选验证](validation/reader-tags/README.md)、[笔记验证](validation/reader-notes/README.md) 和 [引用验证](validation/reader-citations/README.md)。

## 16. 阅读统计

- 阅读器按可见窗口累计时长，每 2 分钟或离开阅读器时写入 `reading_sessions`。
- 隐藏窗口不计时；`durationSeconds` 只统计可见时间，不修改阅读进度。
- TXT / Markdown 按可见段落偏移估算 `charactersRead`；PDF 按翻页数与当前页文本层长度估算 `pagesRead` / `charactersRead`；EPUB 暂不参与速度估算。
- `/stats` 统计页展示：
  - 周 / 月 / 年时间范围切换与上一 / 下一时间段；
  - 本期阅读、日均、单日最多；
  - 周 / 月按天、年按月的时长柱状图；
  - 阅读目标：日 / 周 / 月目标分钟数、完成进度、保存目标；
  - 阅读时段：近 30 天 24 小时分布与最常阅读时段；
  - 最近一年的 53 周活动热力图（5 档强度）；
  - 读书日历（月视图、每日分钟、本月合计）；
  - 今天、今日阅读速度、当前连续、最长连续；
  - 全部时间：阅读时长、阅读速度、总字数、总页数、会话数、活跃天数；
  - 书籍、开始阅读、已读完、摘录、笔记、标签、高亮、书签数量；
  - 分格式统计（格式时长、速度、页数）与按书籍统计（时长、会话数、字数、页数、进度）、最近阅读。
- 统计按本地日期聚合；每日数据保留最近 365 天，更早数据只进入累计值。
- 阅读速度为估算值，单位「字/分钟」，只统计 `charactersRead > 0` 的会话。
- 阅读目标保存在 `reading_goals`，只影响统计页进度，不阻断阅读；0 表示未设置。
- 顶部导航新增「统计」，与任务、设置并列。

相关文件：

| 位置                                                                   | 内容             |
| ---------------------------------------------------------------------- | ---------------- |
| `src-tauri/src/application/stats.rs`                                   | 时长校验与统计聚合 |
| `src-tauri/src/infrastructure/database/repositories/reading_stats_repository.rs` | 会话与统计查询 |
| `src/features/stats/pages/StatsPage.vue`                               | 统计页           |
| `src/features/stats/services/stats.ts`                                 | 前端统计 service |
| `src/features/stats/services/statsFormat.ts`                           | 时长与日期格式化 |

验证记录见 [阅读统计验证](validation/reader-stats/README.md)。

## 17. 内容上色

- 用户定义术语组，每组选择一个颜色与作用域：
  - 本书：只作用于当前书籍；
  - 全局：作用于所有书籍。
- 本书分组优先于全局分组；同一术语出现在多处时，以本书颜色为准。
- 8 个原创颜色键：朱砂、琥珀、橄榄、青玉、青碧、天青、靛蓝、紫梅；只作为阅读器语义 token，不写死到页面。
- 语义分类上色：
  - 引号内文字：`“”`、`‘’`、`「」`、`『』`、`""`；
  - 括号内文字：`（）`、`()`、`【】`、`[]`、`《》`、`〈〉`、`{}`；
  - 标点、数字、拉丁字母、特殊标记。
- 渲染优先级：自定义术语 > 标点 / 数字 / 字母 / 特殊标记 > 引号 / 括号内文字；引号和括号只填充剩余文字。
- 阅读器顶栏新增「上色」按钮，一键开关；More 菜单「内容上色」打开完整面板。
- 阅读侧栏新增「高亮词」页签：总开关、搜索、新建、分组列表、编辑与删除；点击分组定位正文首个匹配词，编辑按钮打开改色对话框。
- 共享 10 色调色板组件用于编辑分组与分类颜色；颜色键扩展为朱砂、琥珀、橄榄、青玉、青碧、天青、靛蓝、紫梅、秋金、玫红。
- 支持收藏到全局、合并同色同作用域分组、按词拆分、导入 / 导出 JSON。
- 引号 / 括号支持跨文本节点匹配（同一阅读面，范围 ≤ 500 字符），能处理样式拆分后的引号。
- 总开关与分类开关保存在 `content_color_settings`，刷新后保留。
- 渲染使用 CSS Custom Highlight API：
  - TXT / Markdown 直接作用于正文容器；
  - EPUB 注入 iframe 文档，并在每次 `rendered` 后重新应用；
  - PDF 作用于当前页文本层，翻页后重新应用。
- 上色只改变文字颜色，不修改原文、DOM 结构、CFI 或选区偏移；不支持时静默降级为不上色。

相关文件：

| 位置                                                                    | 内容                 |
| ----------------------------------------------------------------------- | -------------------- |
| `src-tauri/src/application/term_highlights.rs`                          | 上色分组校验与编排   |
| `src-tauri/src/infrastructure/database/repositories/term_highlight_repository.rs` | 上色分组持久化 |
| `src/features/reader/services/termHighlights.ts`                        | 术语 / 语义匹配、Range 与高亮应用 |
| `src/features/reader/components/ReaderTermHighlightPanel.vue`           | 内容上色管理面板     |
| `src/features/reader/components/TermHighlightEditDialog.vue`            | 高亮词编辑对话框     |
| `src/features/reader/components/ColorPalette.vue`                       | 共享 10 色调色板     |
| `src/theme/termColors.ts`                                               | 颜色键与中文名       |
| `src/styles/tokens.css`                                                 | 上色 token 与 `::highlight` 规则 |

验证记录见 [内容上色验证](validation/term-highlights/README.md)。

## 18. 阅读笔记（锚定原文）

- 与知微独立笔记分开，阅读笔记必须关联书籍与原文定位。
- 数据使用 `reader_notes`：`book_id`、`locator_json`、`quote`、`content`。
- 选区浮条新增「笔记」：
  - 打开浮动笔记框，显示引用文字与正文输入；
  - `Ctrl / Cmd + Enter` 保存，`Esc` 取消。
- 侧栏新增「笔记」页签：
  - 按章节 / 页码分组，显示引用与笔记正文；
  - 点击笔记回到原文定位；
  - 支持编辑与删除。
- 新建笔记后自动打开侧栏笔记页签。
- 支持 TXT / Markdown、EPUB、PDF，定位复用现有 `ReaderLocator`。

相关文件：

| 位置                                                                    | 内容               |
| ----------------------------------------------------------------------- | ------------------ |
| `src-tauri/src/application/reader_notes.rs`                             | 阅读笔记校验与编排 |
| `src-tauri/src/infrastructure/database/repositories/reader_note_repository.rs` | 阅读笔记持久化 |
| `src/features/reader/services/readerNotes.ts`                           | 前端阅读笔记 service |
| `src/features/reader/components/ReaderNoteComposer.vue`                 | 选区浮动笔记框     |

验证记录见 [阅读笔记验证](validation/reader-notes-anchored/README.md)。

## 19. 独立阅读窗（P1）

- 阅读页「更多 → 独立阅读窗」把当前书打开为一个独立窗口。
- 同一本书只允许一个独立窗，重复打开时聚焦已有窗口；全局最多 3 个独立窗。
- 独立窗隐藏应用主侧栏，保留阅读器工具栏；路由为 `#/read/<bookId>?detached=1&locator=...`。
- 「收回主窗」：向主窗口发送 `reader-window-docked`，主窗口恢复并对齐同一 locator，独立窗关闭。
- 窗口位置与尺寸保存在 `localStorage` 的 `ripple.reader.windowBounds`，按 bookId 记忆。
- 窗口由 Rust `reader_window_open` 创建，复用主窗口的 `additionalBrowserArgs`，避免 WebView2 数据目录参数不一致导致创建失败。
- 权限：`capabilities/reader-window.json` 只授权 `reader-*` 窗口必要的窗口与对话框能力。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src-tauri/src/commands/reader_window.rs` | 独立窗 / 伴读窗创建、单例与上限 |
| `src/features/reader/services/readerWindows.ts` | 打开、收回、位置记忆 |
| `src/App.vue` | 独立窗隐藏主侧栏、主窗收回事件 |
| `src/features/reader/pages/ReaderPage.vue` | 独立窗入口、locator 同步 |
| `src-tauri/capabilities/reader-window.json` | 独立窗能力 |

验证记录见 [独立阅读窗验证](validation/reader-window/README.md)。

## 20. 伴读窗（P2）

- 阅读页「更多 → 伴读窗」打开一个置顶小窗，替代原「摸鱼模式」。
- 全局只允许一个伴读窗，label 固定 `reader-float`；再次打开会切换目标书与 locator，不新建窗口。
- 无系统边框、置顶、跳过任务栏；默认 480×360，最小 320×240。
- 紧凑顶栏：书名 + `Aa` + `更多` + `收回`；顶栏空白区域可拖动窗口。
- 紧凑底栏：上一页 / 章节 / 进度 / 下一页。
- 伴读窗与独立阅读窗共享同一套 `reader_window_open`；独立窗数量上限排除 `reader-float`。
- 位置与尺寸按 `companion` 键记忆。
- P2.1 增强：
  - 全局快捷键 `Ctrl+Alt+R` 打开 / 关闭伴读窗；关闭时先保存阅读进度再销毁窗口，不保留隐藏的 WebView2；没有伴读窗时打开当前或最近阅读书籍。
  - 伴读窗「更多」新增窗口置顶、任务栏图标、离开弱化开关。
  - 置顶与任务栏状态保存在 `localStorage`，重开伴读窗恢复。
  - 鼠标离开伴读窗时用画布色遮罩弱化，移入立即恢复。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src-tauri/src/commands/reader_window.rs` | 独立窗 / 伴读窗创建、单例与上限 |
| `src/features/reader/services/readerWindows.ts` | 伴读窗打开、收回、位置记忆 |
| `src/App.vue` | 全局热键、伴读窗导航事件、主侧栏隐藏 |
| `src/features/reader/pages/ReaderPage.vue` | 伴读窗紧凑外壳、置顶 / 任务栏 / 弱化 |
| `src-tauri/capabilities/default.json` | 热键与窗口控制权限 |

验证记录：

- [伴读窗验证](validation/reader-companion/README.md)
- [伴读窗增强验证](validation/reader-companion-2/README.md)

## 21. 连续阅读（P3）

- EPUB 支持翻页 / 滚动阅读，通过「更多 → 滚动阅读 / 翻页阅读」切换。
- 滚动阅读使用 epub.js `continuous` manager + `scrolled` flow，整本跨章连续滚动；向章首回滚时由 epub.js `prepend` 自动加载上一章。
- 滚动容器显式设置 `overflow-anchor: none`：epub.js 在 `prepend` 后已通过 `counter()` 手动补偿插入高度，若保留 WebView2 / Chromium 的自动滚动锚定会二次补偿，导致向上跨章时位置被双倍偏移、回弹到后面的章节。
- 切换阅读流时重建 rendition，并重新应用主题、内容上色与高亮；从滚动切回翻页时按滚动比例换算 CFI，保持相近位置。
- TXT / Markdown 支持滚动到章末续章：在章末继续向下滚动，累计足够滚动量后进入下一章；章首向上滚动对称回到上一章。
- 阅读行为设置新增「滚动到章末续章」开关。
- 适配层新增 `setFlow`、`atEnd`、`currentSectionIndex`、`nextSection`、`prevSection`，供自动滚动、段落模式、RSVP 复用。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src/features/reader/services/readerAdapter.ts` | rendition 重建、连续滚动、章节边界 |
| `src/features/reader/services/readerPreferences.ts` | `readerFlow` / `autoNextChapter` |
| `src/features/reader/pages/ReaderPage.vue` | 阅读流切换、TXT 滚动续章 |

验证记录见 [连续阅读验证](validation/reader-flow/README.md)。

## 22. 自动滚动（P4）

- 阅读页「更多 → 自动滚动」启动按像素/秒推进的自动滚动。
- TXT / Markdown、PDF、EPUB 滚动阅读可用；EPUB 翻页模式不提供。
- 速度 0.5–3.0×，基准 20 px/s，子像素余数补偿；速度写入 `autoScrollSpeed`。
- 浮动控制条：暂停 / 继续、减速 / 加速、退出；`Esc` 也可退出。
- 手动滚轮或点击阅读区自动暂停；EPUB iframe 的 `pointerdown` / `wheel` 会转发到宿主页面。
- TXT 到章末自动进入下一章；EPUB 连续滚动等待相邻章节追加，书末停止；PDF 到末尾停止。
- 单帧最大 100ms，避免后台恢复时大跳；滚动停滞 800ms 才触发续章判断。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src/features/reader/services/autoScroll.ts` | 按像素/秒推进、暂停/调速、章末回调 |
| `src/features/reader/components/ReaderAutoScrollBar.vue` | 自动滚动控制条 |
| `src/features/reader/pages/ReaderPage.vue` | 启动、暂停交互、TXT 续章、Esc 退出 |

验证记录见 [自动滚动验证](validation/reader-autoscroll/README.md)。

## 23. 段落模式（P5）

- 阅读页「更多 → 段落模式」进入逐段阅读；PDF 暂不支持。
- 浮动段落卡显示当前段落全文，底部：上一段 / 下一段 / 退出。
- 当前段落自动滚动到可视区域中心。
- TXT / Markdown 段末自动进入下一章，章首上一段回到上一章。
- EPUB 读取当前 section 的段落与 CFI，通过 `display(cfi)` 定位，段末跨 section。
- 段落卡是独立浮层，不修改正文 DOM，不影响选区、标注与内容上色。
- 段落模式与自动滚动互斥；切换书籍或阅读流时自动退出。
- `Esc` 退出段落模式。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src/features/reader/services/readerAdapter.ts` | section 段落读取、CFI 生成与定位 |
| `src/features/reader/components/ReaderParagraphBar.vue` | 段落卡与控制 |
| `src/features/reader/pages/ReaderPage.vue` | 段落导航、跨章/跨节、互斥 |

验证记录见 [段落模式验证](validation/reader-paragraph/README.md)。

## 24. 快读 RSVP（P6）

阅读页「更多 → 快读」进入全屏逐词闪示；PDF 暂不支持。

### 24.1 布局

- 顶栏：
  - 左侧关闭。
  - 中间章节选择：TXT 列出全部章节；EPUB 列出 section 标题。
  - 右侧 WPM 胶囊，点开后提供加减、滑块与预设速度。
- 上下文：
  - 默认展开，展示当前词前后约 70 / 40 个词对应的原文。
  - 保留标点、空格和换行；当前词用强调色与浅底标记。
  - 可折叠，状态写入 `ripple.reader.rsvp.contextOpen`。
- 主区域：
  - 上下两条竖线引导，枢轴字符对齐中心。
  - 枢轴使用强调色，前后文使用弱化文字色。
  - 字号 2–6rem，步进 0.25，写入 `rsvpFontSize`。
- 底栏：
  - 「章节进度」、`当前 / 总词数`、剩余时间。
  - 可拖动进度条，点击或拖动立即跳词。
  - 控制：后退 15 词、减速、上一个词、播放 / 暂停、下一个词、加速、前进 15 词、设置。
  - 设置：字号、标点停顿 0–200ms、上下文开关。

### 24.2 行为

- 中文优先使用 `Intl.Segmenter` 分词，英文按单词；每个词保留字符偏移与 ORP 枢轴。
- WPM 100–1200，步进 25，写入 `rsvpWpm`；剩余时间按当前 WPM 估算，不含标点停顿。
- 标点停顿：句末使用完整停顿，逗号等使用一半；写入 `rsvpPunctuationPause`。
- 键盘：
  - `Space` 暂停 / 继续。
  - `←` / `→` 上一个 / 下一个词；`Shift+←` / `Shift+→` 后退 / 前进 15 词。
  - `↑` / `↓` 加速 / 减速 25 WPM。
  - `,` / `.` 上一个 / 下一个词。
  - `Esc` 优先关闭菜单与设置，再退出快读。
- TXT 词表结束自动进入下一章；EPUB 加载下一 section。
- 切换章节：
  - TXT 切换 `rsvpChapter` 并重新分词。
  - EPUB 切换 `rsvpSection`，异步读取 section 文本与标题。
- 退出时把阅读器定位到当前词：TXT 用 `{ chapter, offset }`，EPUB 用 `cfiAtTextOffset` 生成 CFI 后 `display(cfi)`。
- 与自动滚动、段落模式互斥；切换书籍 / 阅读流时退出。

边界：

- 每次只闪示 1 个词，未做多词分块。
- 未接入 TTS / 朗读时钟，因此没有音频同步状态。
- 剩余时间是按 WPM 的线性估算，标点停顿与长词补偿不计入。
- EPUB 章节下拉使用 spine 顺序与 TOC 标签，未单独重新导入 EPUB 做本轮回归。

相关文件：

| 位置 | 内容 |
| --- | --- |
| `src/features/reader/services/rsvp.ts` | 分词、ORP、WPM 时长、标点停顿 |
| `src/features/reader/components/ReaderRsvpOverlay.vue` | 全屏快读浮层、上下文、进度与控制 |
| `src/features/reader/components/ReaderIcon.vue` | 阅读器顶栏 / 底栏 / 浮条线性图标 |
| `src/features/reader/pages/ReaderPage.vue` | 快读调度、章节切换、退出定位 |
| `src/features/reader/services/readerAdapter.ts` | section 文本、标题、spine 列表与字符偏移转 CFI |
| `src/features/reader/services/readerPreferences.ts` | `rsvpWpm` / `rsvpFontSize` / `rsvpPunctuationPause` |

验证记录见 [快读验证](validation/reader-rsvp/README.md)。
